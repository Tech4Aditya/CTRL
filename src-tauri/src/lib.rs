use chrono::Datelike;
use rusqlite::{params, Connection, OptionalExtension};
use serde::{Deserialize, Serialize};
use std::{fs, path::PathBuf, process::Command};
use tauri::Manager;

#[derive(Debug, Serialize, Deserialize, Clone)]
struct Task { id:i64, title:String, category:String, priority:String, due_date:Option<String>, due_time:Option<String>, estimate:i64, completed:bool, recurrence:String, notes:String, created_at:String }
#[derive(Debug, Deserialize)]
struct NewTask { title:String, category:String, priority:String, due_date:Option<String>, due_time:Option<String>, estimate:i64, recurrence:String, notes:String }

fn find_sidecar(app:&tauri::AppHandle,name:&str)->Option<PathBuf>{fn walk(dir:&PathBuf,name:&str,depth:u8)->Option<PathBuf>{if depth>5{return None}for entry in fs::read_dir(dir).ok()?{let path=entry.ok()?.path();if path.file_name().and_then(|x|x.to_str()).map(|x|x.starts_with(name.trim_end_matches(".exe"))&&x.ends_with(".exe")).unwrap_or(false){return Some(path)}if path.is_dir(){if let Some(found)=walk(&path,name,depth+1){return Some(found)}}}None}let root=app.path().resource_dir().ok()?;walk(&root,name,0).or_else(||{let p=std::env::current_exe().ok()?.parent()?.join(name);p.exists().then_some(p)})}
fn db_path(app:&tauri::AppHandle)->Result<PathBuf,String>{
 let dir=app.path().app_data_dir().map_err(|e|e.to_string())?;
 fs::create_dir_all(&dir).map_err(|e|e.to_string())?; Ok(dir.join("ctrl.sqlite"))
}
fn conn(app:&tauri::AppHandle)->Result<Connection,String>{
 let c=Connection::open(db_path(app)?).map_err(|e|e.to_string())?;
 c.execute_batch("PRAGMA journal_mode=WAL;
 CREATE TABLE IF NOT EXISTS tasks(id INTEGER PRIMARY KEY AUTOINCREMENT,title TEXT NOT NULL,category TEXT NOT NULL DEFAULT 'Study',priority TEXT NOT NULL DEFAULT 'Medium',due_date TEXT,due_time TEXT,estimate INTEGER NOT NULL DEFAULT 30,completed INTEGER NOT NULL DEFAULT 0,recurrence TEXT NOT NULL DEFAULT 'Never',notes TEXT NOT NULL DEFAULT '',created_at TEXT NOT NULL DEFAULT '');
 CREATE TABLE IF NOT EXISTS settings(key TEXT PRIMARY KEY,value TEXT NOT NULL);
 CREATE TABLE IF NOT EXISTS sessions(id INTEGER PRIMARY KEY AUTOINCREMENT,started_at TEXT NOT NULL,seconds INTEGER NOT NULL,task_id INTEGER);
 CREATE TABLE IF NOT EXISTS launches(id INTEGER PRIMARY KEY AUTOINCREMENT,label TEXT NOT NULL,path TEXT NOT NULL,category TEXT NOT NULL DEFAULT 'General');
 CREATE TABLE IF NOT EXISTS schedule_blocks(id INTEGER PRIMARY KEY AUTOINCREMENT,task_id INTEGER NOT NULL,plan_date TEXT NOT NULL,start_time TEXT NOT NULL,end_time TEXT NOT NULL,planned_minutes INTEGER NOT NULL,status TEXT NOT NULL DEFAULT 'planned',created_at TEXT NOT NULL DEFAULT '');
 ").map_err(|e|e.to_string())?;
 // Forward-only schema migration: CREATE TABLE IF NOT EXISTS does not add columns
 // to databases created by earlier CTRL releases.
 // Migrate every table independently. Older releases created `sessions` with
 // different columns, so CREATE TABLE IF NOT EXISTS alone is not sufficient.
 fn ensure_columns(c:&Connection, table:&str, defs:&[(&str,&str)]) -> Result<(),String> {
  let mut stmt=c.prepare(&format!("PRAGMA table_info({table})")).map_err(|e|e.to_string())?;
  let cols=stmt.query_map([],|r|r.get::<_,String>(1)).map_err(|e|e.to_string())?
   .collect::<Result<std::collections::HashSet<_>,_>>().map_err(|e|e.to_string())?;
  drop(stmt);
  for (name,definition) in defs {
   if !cols.contains(*name) {
    c.execute(&format!("ALTER TABLE {table} ADD COLUMN {name} {definition}"),[])
     .map_err(|e|format!("Database migration adding {table}.{name} failed: {e}"))?;
   }
  }
  Ok(())
 }
 ensure_columns(&c,"tasks",&[("due_time","TEXT"),("estimate","INTEGER NOT NULL DEFAULT 30"),("completed","INTEGER NOT NULL DEFAULT 0"),("recurrence","TEXT NOT NULL DEFAULT 'Never'"),("notes","TEXT NOT NULL DEFAULT ''"),("created_at","TEXT NOT NULL DEFAULT ''"),("due_date","TEXT"),("category","TEXT NOT NULL DEFAULT 'Study'"),("priority","TEXT NOT NULL DEFAULT 'Medium'")])?;
 ensure_columns(&c,"sessions",&[("started_at","TEXT NOT NULL DEFAULT ''"),("seconds","INTEGER NOT NULL DEFAULT 0"),("task_id","INTEGER")])?;
 ensure_columns(&c,"launches",&[("label","TEXT NOT NULL DEFAULT 'Application'"),("path","TEXT NOT NULL DEFAULT ''"),("category","TEXT NOT NULL DEFAULT 'General'")])?;
 ensure_columns(&c,"schedule_blocks",&[("task_id","INTEGER NOT NULL DEFAULT 0"),("plan_date","TEXT NOT NULL DEFAULT ''"),("start_time","TEXT NOT NULL DEFAULT '09:00'"),("end_time","TEXT NOT NULL DEFAULT '10:00'"),("planned_minutes","INTEGER NOT NULL DEFAULT 60"),("status","TEXT NOT NULL DEFAULT 'planned'"),("created_at","TEXT NOT NULL DEFAULT ''")])?;
 c.execute_batch("CREATE INDEX IF NOT EXISTS idx_tasks_due ON tasks(due_date,due_time); CREATE INDEX IF NOT EXISTS idx_sessions_task ON sessions(task_id);").map_err(|e|e.to_string())?;
 Ok(c)
}
fn normalise_domain(value:&str)->Result<String,String>{
 let trimmed=value.trim().to_ascii_lowercase();
 let host0=trimmed.strip_prefix("https://").or_else(||trimmed.strip_prefix("http://")).unwrap_or(&trimmed);
 let host=host0.strip_prefix("www.").unwrap_or(host0);
 let host=host.split('/').next().unwrap_or("").split(':').next().unwrap_or("");
 if host.len()>253 || host.split('.').count()<2 || !host.split('.').all(|label| !label.is_empty() && label.len()<=63 && label.as_bytes()[0].is_ascii_alphanumeric() && label.as_bytes()[label.len()-1].is_ascii_alphanumeric() && label.bytes().all(|b| b.is_ascii_alphanumeric() || b==b'-')) {
  return Err(format!("Invalid domain: {value}"));
 }
 Ok(host.to_string())
}
fn validate_domains(input:Vec<String>)->Result<Vec<String>,String>{
 let mut output=Vec::new();
 for value in input { let domain=normalise_domain(&value)?; if !output.contains(&domain){output.push(domain)} }
 if output.len()>400{return Err("A focus policy can contain at most 400 domains".into())}
 Ok(output)
}
#[tauri::command] fn get_blocked_domains(app:tauri::AppHandle)->Result<Vec<String>,String>{
 let c=conn(&app)?;let value:Option<String>=c.query_row("SELECT value FROM settings WHERE key='blocked_domains'",[],|r|r.get(0)).optional().map_err(|e|e.to_string())?;
 match value {Some(raw)=>{let parsed:Vec<String>=serde_json::from_str(&raw).map_err(|e|format!("Saved focus policy is invalid: {e}"))?;validate_domains(parsed)},None=>Ok(vec!["youtube.com".into(),"instagram.com".into(),"reddit.com".into()])}
}
#[tauri::command] fn set_blocked_domains(app:tauri::AppHandle,domains:Vec<String>)->Result<Vec<String>,String>{
 let domains=validate_domains(domains)?;let value=serde_json::to_string(&domains).map_err(|e|e.to_string())?;
 conn(&app)?.execute("INSERT INTO settings(key,value) VALUES('blocked_domains',?1) ON CONFLICT(key) DO UPDATE SET value=excluded.value",[value]).map_err(|e|e.to_string())?;
 Ok(domains)
}
#[tauri::command] fn configure_chrome_bridge(app:tauri::AppHandle,extension_id:String)->Result<String,String>{
 let id=extension_id.trim().to_ascii_lowercase();
 if id.len()!=32||!id.bytes().all(|b|(b'a'..=b'p').contains(&b)){return Err("Chrome extension ID must contain 32 letters from a to p".into())}
 #[cfg(not(windows))] {let _=(app,id);return Err("Chrome Native Messaging registration is only supported on Windows".into())}
 #[cfg(windows)] {
  let exe=std::env::current_exe().map_err(|e|e.to_string())?;
  let app_dir=app.path().app_data_dir().map_err(|e|e.to_string())?;
  fs::create_dir_all(&app_dir).map_err(|e|e.to_string())?;
  let host=app_dir.join("ctrl-native-host.exe");
  let bundled=find_sidecar(&app,"ctrl-native-host.exe");
  let source=bundled.unwrap_or_else(||exe.with_file_name("ctrl-native-host.exe"));
  fs::copy(source,&host).map_err(|e|format!("Could not install Native Messaging host binary: {e}"))?;
  let manifest=host.with_extension("json");
  let data=serde_json::json!({"name":"com.caldrith.ctrl","description":"CTRL Focus policy bridge","path":host,"type":"stdio","allowed_origins":[format!("chrome-extension://{id}/")]});
  fs::write(&manifest,serde_json::to_vec_pretty(&data).map_err(|e|e.to_string())?).map_err(|e|e.to_string())?;
  use std::process::Command;
  let key=r"HKCU\Software\Google\Chrome\NativeMessagingHosts\com.caldrith.ctrl";
  let status=Command::new("reg.exe").args(["add",key,"/ve","/t","REG_SZ","/d",&manifest.to_string_lossy(),"/f"]).status().map_err(|e|e.to_string())?;
  if !status.success(){return Err("Windows could not register the Chrome Native Messaging host".into())}
  Ok("Chrome Native Messaging host installed for this extension ID".into())
 }
}
#[tauri::command] fn write_guard_config(app:tauri::AppHandle,process_names:Vec<String>)->Result<String,String>{
 let mut names=Vec::new();for name in process_names{let value=name.trim().to_ascii_lowercase();if value.is_empty(){continue}if value.len()>128||!value.ends_with(".exe")||!value.bytes().all(|b|b.is_ascii_alphanumeric()||b==b'.'||b==b'-'||b==b'_'){return Err(format!("Invalid executable name: {name}"))}if ["ctrl.exe","ctrl-app-guard.exe","system","system.exe","csrss.exe","wininit.exe","services.exe","lsass.exe","winlogon.exe","smss.exe","registry.exe","svchost.exe"].contains(&value.as_str()){return Err(format!("Protected Windows process cannot be guarded: {value}"))}if !names.contains(&value){names.push(value)}}
 if names.len()>100{return Err("App guard supports up to 100 executable names".into())}
 let config=app.path().app_data_dir().map_err(|e|e.to_string())?.join("app-guard.json");fs::create_dir_all(config.parent().ok_or("Invalid config path")?).map_err(|e|e.to_string())?;
 fs::write(&config,serde_json::to_vec_pretty(&serde_json::json!({"blocked_processes":names})).map_err(|e|e.to_string())?).map_err(|e|e.to_string())?;
 Ok(config.to_string_lossy().into_owned())
}
#[cfg(windows)]
fn command_output_error(output:&std::process::Output)->String{
 let stderr=String::from_utf8_lossy(&output.stderr);
 let detail=if stderr.trim().is_empty(){String::from_utf8_lossy(&output.stdout).trim().to_string()}else{stderr.trim().to_string()};
 if detail.is_empty(){format!("exit status {}",output.status)}else{detail}
}
#[cfg(windows)]
fn app_guard_process_running()->Result<bool,String>{
 let output=Command::new("tasklist.exe").args(["/FI","IMAGENAME eq ctrl-app-guard.exe","/FO","CSV","/NH"]).output().map_err(|e|e.to_string())?;
 if !output.status.success(){return Err(String::from_utf8_lossy(&output.stderr).trim().to_string())}
 Ok(String::from_utf8_lossy(&output.stdout).to_ascii_lowercase().contains("ctrl-app-guard.exe"))
}
#[cfg(windows)]
fn wait_for_app_guard()->Result<bool,String>{
 for _ in 0..15 { if app_guard_process_running()? { return Ok(true) } std::thread::sleep(std::time::Duration::from_millis(200)); }
 Ok(false)
}
#[tauri::command] fn install_app_guard(app:tauri::AppHandle,enabled:bool)->Result<String,String>{
 #[cfg(not(windows))] {let _=(app,enabled);return Err("The Windows app guard is only available on Windows".into())}
 #[cfg(windows)] {
  use std::{os::windows::process::CommandExt, process::Command};
  let config=app.path().app_data_dir().map_err(|e|e.to_string())?.join("app-guard.json");
  if !config.exists(){return Err("Save at least one blocked executable before enabling the guard".into())}
  let agent=app.path().app_data_dir().map_err(|e|e.to_string())?.join("ctrl-app-guard.exe");
  if enabled {
   let exe=std::env::current_exe().map_err(|e|e.to_string())?;
   let bundled=find_sidecar(&app,"ctrl-app-guard.exe");
   let source=bundled.unwrap_or_else(||exe.with_file_name("ctrl-app-guard.exe"));
   fs::copy(source,&agent).map_err(|e|format!("Could not install App Guard agent: {e}"))?;
   if !agent.exists(){return Err("ctrl-app-guard.exe is missing beside CTRL. Reinstall the complete bundle.".into())}
  }
  let task="CTRL-App-Guard";
  let run_value="CTRL-App-Guard";
  let run_key=r"HKCU\Software\Microsoft\Windows\CurrentVersion\Run";
  let action=format!("\"{}\" --config \"{}\"",agent.display(),config.display());
  if enabled {
   let created=Command::new("schtasks.exe").args(["/Create","/SC","ONLOGON","/TN",task,"/TR",&action,"/F"]).output().map_err(|e|e.to_string())?;
   let task_result=if created.status.success(){
    let started=Command::new("schtasks.exe").args(["/Run","/TN",task]).output().map_err(|e|e.to_string())?;
    if started.status.success()&&wait_for_app_guard()?{return Ok("App Guard is running and scheduled for sign-in.".into())}
    format!("Task created, but starting it failed: {}",command_output_error(&started))
   }else{format!("Task Scheduler rejected the task: {}",command_output_error(&created))};

   // Some managed Windows installations deny user task creation. Fall back to
   // this user's Run key and start the same helper directly, without elevation.
   let _=Command::new("schtasks.exe").args(["/End","/TN",task]).output();
   let _=Command::new("schtasks.exe").args(["/Delete","/TN",task,"/F"]).output();
   let registered=Command::new("reg.exe").args(["add",run_key,"/v",run_value,"/t","REG_SZ","/d",&action,"/f"]).output().map_err(|e|e.to_string())?;
   if !registered.status.success(){let detail=command_output_error(&registered);return Err(format!("{task_result}. Startup fallback also failed: {detail}"))}
   if let Err(error)=Command::new(&agent).args(["--config",&config.to_string_lossy()]).creation_flags(0x08000000).spawn(){
    let _=Command::new("reg.exe").args(["delete",run_key,"/v",run_value,"/f"]).output();
    return Err(format!("{task_result}. Startup entry was created, but App Guard could not start: {error}"));
   }
   if !wait_for_app_guard()?{let _=Command::new("reg.exe").args(["delete",run_key,"/v",run_value,"/f"]).output();return Err(format!("{task_result}. Windows saved the startup entry, but the guard process did not start."))}
   Ok("App Guard is running. Windows task creation was unavailable, so CTRL used your per-user startup entry instead.".into())
  } else {
   let _=Command::new("reg.exe").args(["delete",run_key,"/v",run_value,"/f"]).output();
   let query=Command::new("schtasks.exe").args(["/Query","/TN",task]).output().map_err(|e|e.to_string())?;
   if query.status.success(){
    let _=Command::new("schtasks.exe").args(["/End","/TN",task]).output();
    let deleted=Command::new("schtasks.exe").args(["/Delete","/TN",task,"/F"]).output().map_err(|e|e.to_string())?;
    if !deleted.status.success(){return Err(format!("App Guard is stopping, but its sign-in task could not be removed: {}",String::from_utf8_lossy(&deleted.stderr).trim()))}
   }
   let killed=Command::new("taskkill.exe").args(["/IM","ctrl-app-guard.exe","/T","/F"]).output().map_err(|e|e.to_string())?;
   if !killed.status.success()&&!String::from_utf8_lossy(&killed.stderr).to_ascii_lowercase().contains("not found"){
    return Err(format!("Could not stop App Guard: {}",String::from_utf8_lossy(&killed.stderr).trim()))
   }
   Ok("App Guard stopped and its sign-in entry was removed.".into())
  }
 }
}
#[tauri::command] fn app_guard_status()->Result<bool,String>{
 #[cfg(not(windows))] { return Ok(false) }
 #[cfg(windows)] { app_guard_process_running() }
}
#[tauri::command] fn list_tasks(app:tauri::AppHandle)->Result<Vec<Task>,String>{
 let c=conn(&app)?; let mut s=c.prepare("SELECT id,title,category,priority,due_date,due_time,estimate,completed,recurrence,notes,created_at FROM tasks ORDER BY completed,due_date IS NULL,due_date,due_time").map_err(|e|e.to_string())?;
 let rows=s.query_map([],|r|Ok(Task{id:r.get(0)?,title:r.get(1)?,category:r.get(2)?,priority:r.get(3)?,due_date:r.get(4)?,due_time:r.get(5)?,estimate:r.get(6)?,completed:r.get::<_,i64>(7)?!=0,recurrence:r.get(8)?,notes:r.get(9)?,created_at:r.get(10)?})).map_err(|e|e.to_string())?;
 rows.collect::<Result<Vec<_>,_>>().map_err(|e|e.to_string())
}
#[tauri::command] fn add_task(app:tauri::AppHandle,t:NewTask)->Result<i64,String>{
 if t.title.trim().is_empty(){return Err("Task title cannot be empty".into())}
 let c=conn(&app)?; c.execute("INSERT INTO tasks(title,category,priority,due_date,due_time,estimate,recurrence,notes,created_at) VALUES(?1,?2,?3,?4,?5,?6,?7,?8,?9)",params![t.title.trim(),t.category,t.priority,t.due_date,t.due_time,t.estimate,t.recurrence,t.notes,chrono::Utc::now().to_rfc3339()]).map_err(|e|e.to_string())?; Ok(c.last_insert_rowid())
}
#[tauri::command] fn update_task(app:tauri::AppHandle,id:i64,t:NewTask)->Result<(),String>{
 let c=conn(&app)?; c.execute("UPDATE tasks SET title=?1,category=?2,priority=?3,due_date=?4,due_time=?5,estimate=?6,recurrence=?7,notes=?8 WHERE id=?9",params![t.title.trim(),t.category,t.priority,t.due_date,t.due_time,t.estimate,t.recurrence,t.notes,id]).map_err(|e|e.to_string())?; Ok(())
}
#[tauri::command] fn toggle_task(app:tauri::AppHandle,id:i64)->Result<(),String>{
 let c=conn(&app)?; let done:i64=c.query_row("SELECT completed FROM tasks WHERE id=?1",[id],|r|r.get(0)).optional().map_err(|e|e.to_string())?.ok_or("Task not found")?;
 c.execute("UPDATE tasks SET completed=?1 WHERE id=?2",params![1-done,id]).map_err(|e|e.to_string())?;
 if done==0 {
  let row:Option<(String,String,String,String,i64,String)>=c.query_row("SELECT title,category,priority,COALESCE(due_date,''),estimate,recurrence FROM tasks WHERE id=?1",[id],|r|Ok((r.get(0)?,r.get(1)?,r.get(2)?,r.get(3)?,r.get(4)?,r.get(5)?))).optional().map_err(|e|e.to_string())?;
  if let Some((title,cat,pri,date,est,rec))=row {let next=match rec.as_str(){"Daily"=>Some(chrono::NaiveDate::parse_from_str(&date,"%Y-%m-%d").unwrap_or(chrono::Local::now().date_naive()).succ_opt().unwrap()),"Weekdays"=>Some(chrono::NaiveDate::parse_from_str(&date,"%Y-%m-%d").unwrap_or(chrono::Local::now().date_naive()).succ_opt().unwrap()),"Weekly"=>Some(chrono::NaiveDate::parse_from_str(&date,"%Y-%m-%d").unwrap_or(chrono::Local::now().date_naive()).checked_add_days(chrono::Days::new(7)).unwrap()),"Monthly"=>Some(chrono::NaiveDate::parse_from_str(&date,"%Y-%m-%d").unwrap_or(chrono::Local::now().date_naive()).checked_add_days(chrono::Days::new(30)).unwrap()),_=>None};
   if let Some(d)=next {let d=if rec=="Weekdays" && d.weekday()==chrono::Weekday::Sat {d.checked_add_days(chrono::Days::new(2)).unwrap()} else if rec=="Weekdays" && d.weekday()==chrono::Weekday::Sun {d.succ_opt().unwrap()} else {d}; c.execute("INSERT INTO tasks(title,category,priority,due_date,estimate,recurrence,created_at) VALUES(?1,?2,?3,?4,?5,?6,?7)",params![title,cat,pri,d.to_string(),est,rec,chrono::Utc::now().to_rfc3339()]).map_err(|e|e.to_string())?;}
  }
 }
 Ok(())
}
#[tauri::command] fn delete_task(app:tauri::AppHandle,id:i64)->Result<(),String>{conn(&app)?.execute("DELETE FROM tasks WHERE id=?1",[id]).map_err(|e|e.to_string())?;Ok(())}
#[tauri::command] fn get_setting(app:tauri::AppHandle,key:String,default:String)->Result<String,String>{let c=conn(&app)?;Ok(c.query_row("SELECT value FROM settings WHERE key=?1",[key],|r|r.get(0)).optional().map_err(|e|e.to_string())?.unwrap_or(default))}
#[tauri::command] fn set_setting(app:tauri::AppHandle,key:String,value:String)->Result<(),String>{conn(&app)?.execute("INSERT INTO settings(key,value) VALUES(?1,?2) ON CONFLICT(key) DO UPDATE SET value=excluded.value",params![key,value]).map_err(|e|e.to_string())?;Ok(())}
#[tauri::command] fn save_session(app:tauri::AppHandle,seconds:i64,task_id:Option<i64>)->Result<(),String>{conn(&app)?.execute("INSERT INTO sessions(started_at,seconds,task_id) VALUES(?1,?2,?3)",params![chrono::Utc::now().to_rfc3339(),seconds,task_id]).map_err(|e|e.to_string())?;Ok(())}
#[tauri::command] fn get_stats(app:tauri::AppHandle)->Result<serde_json::Value,String>{let c=conn(&app)?;let completed:i64=c.query_row("SELECT COUNT(*) FROM tasks WHERE completed=1",[],|r|r.get(0)).map_err(|e|e.to_string())?;let total:i64=c.query_row("SELECT COUNT(*) FROM tasks",[],|r|r.get(0)).map_err(|e|e.to_string())?;let focus:i64=c.query_row("SELECT COALESCE(SUM(seconds),0) FROM sessions",[],|r|r.get(0)).map_err(|e|e.to_string())?;Ok(serde_json::json!({"completed":completed,"total":total,"focusSeconds":focus}))}
#[derive(Debug, Serialize)]
struct LaunchItem { id:i64, label:String, path:String, category:String }
#[tauri::command] fn list_launches(app:tauri::AppHandle)->Result<Vec<LaunchItem>,String>{
 let c=conn(&app)?; let mut q=c.prepare("SELECT id,label,path,category FROM launches ORDER BY label COLLATE NOCASE").map_err(|e|e.to_string())?;
 let rows=q.query_map([],|r|Ok(LaunchItem{id:r.get(0)?,label:r.get(1)?,path:r.get(2)?,category:r.get(3)?})).map_err(|e|e.to_string())?;
 rows.collect::<Result<Vec<_>,_>>().map_err(|e|e.to_string())
}
#[tauri::command] fn add_launch(app:tauri::AppHandle,label:String,path:String,category:Option<String>)->Result<i64,String>{
 if label.trim().is_empty()||path.trim().is_empty(){return Err("Application name and path are required".into())}
 let c=conn(&app)?; c.execute("INSERT INTO launches(label,path,category) VALUES(?1,?2,?3)",params![label.trim(),path.trim(),category.unwrap_or_else(||"General".into())]).map_err(|e|e.to_string())?; Ok(c.last_insert_rowid())
}
#[tauri::command] fn delete_launch(app:tauri::AppHandle,id:i64)->Result<(),String>{conn(&app)?.execute("DELETE FROM launches WHERE id=?1",[id]).map_err(|e|e.to_string())?;Ok(())}
#[tauri::command] fn launch_app(path:String)->Result<(),String>{if path.trim().is_empty(){return Err("Select an application path first".into())} Command::new(path).spawn().map_err(|e|format!("Could not launch application: {e}"))?;Ok(())}
#[tauri::command] fn export_backup(app:tauri::AppHandle)->Result<String,String>{let p=db_path(&app)?;let dest=p.with_file_name(format!("ctrl-backup-{}.sqlite",chrono::Local::now().format("%Y%m%d-%H%M%S")));fs::copy(p,dest.clone()).map_err(|e|e.to_string())?;Ok(dest.to_string_lossy().to_string())}


#[tauri::command]
async fn ollama_analyse_task(app:tauri::AppHandle,title:String,description:String,category:String,priority:String,estimate:i64)->Result<serde_json::Value,String>{
 let model=get_setting(app.clone(),"ollama_model".into(),"llama3.2:3b".into())?;
 let endpoint=get_setting(app.clone(),"ollama_endpoint".into(),"http://127.0.0.1:11434".into())?;
 let c=conn(&app)?;
 let (samples,avg_est,avg_actual):(i64,f64,f64)=c.query_row(
  "SELECT COUNT(*),COALESCE(AVG(t.estimate),0),COALESCE(AVG(x.actual),0) FROM tasks t JOIN (SELECT task_id,SUM(seconds)/60.0 AS actual FROM sessions WHERE task_id IS NOT NULL GROUP BY task_id) x ON x.task_id=t.id WHERE t.category=?1 AND t.completed=1",
  [&category],|r|Ok((r.get(0)?,r.get(1)?,r.get(2)?))).map_err(|e|e.to_string())?;
 let learning=if samples>0{format!("For this category, CTRL has {samples} completed tasks with linked focus sessions. Average user estimate: {:.0} minutes; average focused time: {:.0} minutes. Use this as a calibration signal, not a certainty.",avg_est,avg_actual)}else{"There is not enough personal history for this category yet. Use a conservative first estimate and explain uncertainty.".into()};
 let prompt=format!("You are CTRL, a practical productivity coach. Analyse this task. Be candid, specific, and supportive: tell the user when to push, when to slow down, and the first action. Never shame them. Return ONLY valid JSON with keys: estimate_minutes (integer), difficulty (Easy|Moderate|Hard|Very hard), pace (short string), rationale (short string), steps (array of 3-6 short strings), risk (short string), coaching (one direct sentence).
Task: {title}
Description: {description}
Category: {category}
Priority: {priority}
User's current estimate: {estimate} minutes
Personal history: {learning}
Keep estimates realistic; include breaks only for long work.");
 let client=reqwest::Client::builder().timeout(std::time::Duration::from_secs(90)).build().map_err(|e|e.to_string())?;
 let url=format!("{}/api/generate",endpoint.trim_end_matches('/'));
 let response=client.post(url).json(&serde_json::json!({"model":model,"prompt":prompt,"stream":false,"format":"json","options":{"temperature":0.25}})).send().await.map_err(|e|format!("Cannot reach Ollama. Start Ollama and pull a model first. Details: {e}"))?;
 if !response.status().is_success(){return Err(format!("Ollama returned HTTP {}. Check that the selected model is installed.",response.status()))}
 let body:serde_json::Value=response.json().await.map_err(|e|format!("Invalid Ollama response: {e}"))?;
 let raw=body.get("response").and_then(|v|v.as_str()).ok_or("Ollama returned no analysis")?;
 let mut result:serde_json::Value=serde_json::from_str(raw).map_err(|e|format!("Ollama response was not valid JSON: {e}. Try again or use a smaller model."))?;
 if let Some(obj)=result.as_object_mut(){obj.insert("model".into(),serde_json::Value::String(model));obj.insert("history_samples".into(),serde_json::Value::from(samples));obj.insert("source".into(),serde_json::Value::String("Ollama + local completion history".into()));}
 Ok(result)
}
#[tauri::command]
async fn ollama_list_models(app:tauri::AppHandle)->Result<Vec<String>,String>{
 let endpoint=get_setting(app,"ollama_endpoint".into(),"http://127.0.0.1:11434".into())?;
 let client=reqwest::Client::builder().timeout(std::time::Duration::from_secs(8)).build().map_err(|e|e.to_string())?;
 let response=client.get(format!("{}/api/tags",endpoint.trim_end_matches('/'))).send().await.map_err(|e|format!("Cannot reach Ollama at {endpoint}: {e}"))?;
 if !response.status().is_success(){return Err(format!("Ollama returned HTTP {}",response.status()))}
 let body:serde_json::Value=response.json().await.map_err(|e|e.to_string())?;
 Ok(body.get("models").and_then(|v|v.as_array()).map(|a|a.iter().filter_map(|m|m.get("name").and_then(|n|n.as_str()).map(str::to_owned)).collect()).unwrap_or_default())
}

#[tauri::command]
fn get_adaptive_insights(app:tauri::AppHandle)->Result<Vec<serde_json::Value>,String>{
 let c=conn(&app)?;let mut q=c.prepare("SELECT t.category,COUNT(DISTINCT t.id),ROUND(AVG(t.estimate),1),ROUND(AVG(x.actual),1),ROUND(AVG(x.actual-t.estimate),1) FROM tasks t JOIN (SELECT task_id,SUM(seconds)/60.0 AS actual FROM sessions WHERE task_id IS NOT NULL GROUP BY task_id) x ON x.task_id=t.id WHERE t.completed=1 GROUP BY t.category ORDER BY COUNT(DISTINCT t.id) DESC").map_err(|e|e.to_string())?;
 let rows=q.query_map([],|r|Ok(serde_json::json!({"category":r.get::<_,String>(0)?,"samples":r.get::<_,i64>(1)?,"avgEstimate":r.get::<_,f64>(2)?,"avgActual":r.get::<_,f64>(3)?,"variance":r.get::<_,f64>(4)?}))).map_err(|e|e.to_string())?;
 rows.collect::<Result<Vec<_>,_>>().map_err(|e|e.to_string())
}

#[derive(Debug,Serialize)]
struct ScheduleBlock { id:i64, task_id:i64, title:String, category:String, priority:String, plan_date:String, start_time:String, end_time:String, planned_minutes:i64, status:String, estimate:i64, due_date:Option<String> }
fn minutes_of(t:&str)->Result<i64,String>{let p:Vec<&str>=t.split(':').collect();if p.len()!=2{return Err("Time must use HH:MM".into())}let h:i64=p[0].parse().map_err(|_|"Invalid hour")?;let m:i64=p[1].parse().map_err(|_|"Invalid minute")?;if h>23||m>59{return Err("Invalid time".into())}Ok(h*60+m)}
fn hhmm(m:i64)->String{format!("{:02}:{:02}",(m/60)%24,m%60)}
#[tauri::command]
fn generate_daily_plan(app:tauri::AppHandle,plan_date:String,start_time:String,end_time:String,break_minutes:i64)->Result<Vec<ScheduleBlock>,String>{
 let _date=chrono::NaiveDate::parse_from_str(&plan_date,"%Y-%m-%d").map_err(|_|"Invalid plan date")?;
 let mut cursor=minutes_of(&start_time)?;let finish=minutes_of(&end_time)?;if finish<=cursor{return Err("End time must be later than start time".into())}
 let c=conn(&app)?;
 let mut q=c.prepare("SELECT id,title,category,priority,estimate,due_date,due_time FROM tasks WHERE completed=0 ORDER BY CASE WHEN due_date IS NULL THEN 1 ELSE 0 END,due_date,CASE WHEN due_time IS NULL THEN 1 ELSE 0 END,due_time,CASE priority WHEN 'High' THEN 0 WHEN 'Medium' THEN 1 ELSE 2 END,estimate DESC").map_err(|e|e.to_string())?;
 let rows=q.query_map([],|r|Ok((r.get::<_,i64>(0)?,r.get::<_,String>(1)?,r.get::<_,String>(2)?,r.get::<_,String>(3)?,r.get::<_,i64>(4)?,r.get::<_,Option<String>>(5)?,r.get::<_,Option<String>>(6)?))).map_err(|e|e.to_string())?;
 let tasks=rows.collect::<Result<Vec<_>,_>>().map_err(|e|e.to_string())?;drop(q);
 c.execute("DELETE FROM schedule_blocks WHERE plan_date=?1 AND status='planned'",[&plan_date]).map_err(|e|e.to_string())?;
 let completed_until:Option<String>=c.query_row("SELECT MAX(end_time) FROM schedule_blocks WHERE plan_date=?1 AND status='done'",[&plan_date],|r|r.get(0)).optional().map_err(|e|e.to_string())?.flatten();
 if let Some(t)=completed_until { if let Ok(m)=minutes_of(&t) { cursor=cursor.max(m); } }
 for (task_id,_title,category,_priority,estimate,due_date,due_time) in tasks {
  let task_finish=if due_date.as_deref()==Some(plan_date.as_str()){due_time.as_deref().and_then(|t|minutes_of(t).ok()).unwrap_or(finish).min(finish)}else{finish};
  if cursor>=task_finish{continue}
  let (samples,actual):(i64,f64)=c.query_row("SELECT COUNT(*),COALESCE(AVG(x.actual),0) FROM (SELECT SUM(seconds)/60.0 AS actual FROM sessions WHERE task_id IN (SELECT id FROM tasks WHERE category=?1 AND completed=1) GROUP BY task_id) x",[&category],|r|Ok((r.get(0)?,r.get(1)?))).unwrap_or((0,0.0));
  let calibrated=if samples>=2 {((estimate as f64*0.65)+(actual*0.35)).round() as i64}else{estimate};
  let mut remaining=calibrated.clamp(15,240);
  while remaining>0 && cursor<task_finish {
   let chunk=remaining.min(60).min(task_finish-cursor);if chunk<15{break}
   let end=cursor+chunk;
   c.execute("INSERT INTO schedule_blocks(task_id,plan_date,start_time,end_time,planned_minutes,status,created_at) VALUES(?1,?2,?3,?4,?5,'planned',?6)",params![task_id,plan_date,hhmm(cursor),hhmm(end),chunk,chrono::Utc::now().to_rfc3339()]).map_err(|e|e.to_string())?;
   cursor=end;remaining-=chunk;
   if remaining>0 {cursor=(cursor+break_minutes.max(0)).min(task_finish);}
  }
  if cursor<finish {cursor=(cursor+break_minutes.max(0)).min(finish);}
  if cursor>=finish{break}
 }
 list_schedule_blocks_inner(&c,&plan_date)
}
fn list_schedule_blocks_inner(c:&Connection,date:&str)->Result<Vec<ScheduleBlock>,String>{
 let mut q=c.prepare("SELECT b.id,b.task_id,t.title,t.category,t.priority,b.plan_date,b.start_time,b.end_time,b.planned_minutes,b.status,t.estimate,t.due_date FROM schedule_blocks b JOIN tasks t ON t.id=b.task_id WHERE b.plan_date=?1 ORDER BY b.start_time").map_err(|e|e.to_string())?;
 let rows=q.query_map([date],|r|Ok(ScheduleBlock{id:r.get(0)?,task_id:r.get(1)?,title:r.get(2)?,category:r.get(3)?,priority:r.get(4)?,plan_date:r.get(5)?,start_time:r.get(6)?,end_time:r.get(7)?,planned_minutes:r.get(8)?,status:r.get(9)?,estimate:r.get(10)?,due_date:r.get(11)?})).map_err(|e|e.to_string())?;
 rows.collect::<Result<Vec<_>,_>>().map_err(|e|e.to_string())
}
#[tauri::command] fn list_schedule_blocks(app:tauri::AppHandle,plan_date:String)->Result<Vec<ScheduleBlock>,String>{let c=conn(&app)?;list_schedule_blocks_inner(&c,&plan_date)}
#[tauri::command] fn update_schedule_status(app:tauri::AppHandle,id:i64,status:String)->Result<(),String>{if !["planned","done","skipped"].contains(&status.as_str()){return Err("Invalid schedule status".into())}conn(&app)?.execute("UPDATE schedule_blocks SET status=?1 WHERE id=?2",params![status,id]).map_err(|e|e.to_string())?;Ok(())}
#[tauri::command] fn delete_schedule_block(app:tauri::AppHandle,id:i64)->Result<(),String>{conn(&app)?.execute("DELETE FROM schedule_blocks WHERE id=?1",[id]).map_err(|e|e.to_string())?;Ok(())}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run(){
 tauri::Builder::default().invoke_handler(tauri::generate_handler![list_tasks,add_task,update_task,toggle_task,delete_task,get_setting,set_setting,save_session,get_stats,list_launches,add_launch,delete_launch,launch_app,export_backup,ollama_analyse_task,ollama_list_models,get_adaptive_insights,generate_daily_plan,list_schedule_blocks,update_schedule_status,delete_schedule_block,get_blocked_domains,set_blocked_domains,configure_chrome_bridge,write_guard_config,install_app_guard,app_guard_status]).run(tauri::generate_context!()).expect("error while running CTRL");
}

#[cfg(test)]
mod planner_tests {
 use super::*;
 #[test] fn parses_valid_clock(){assert_eq!(minutes_of("09:30").unwrap(),570);}
 #[test] fn rejects_invalid_clock(){assert!(minutes_of("25:00").is_err());assert!(minutes_of("9:70").is_err());}
 #[test] fn formats_clock(){assert_eq!(hhmm(615),"10:15");}
}
