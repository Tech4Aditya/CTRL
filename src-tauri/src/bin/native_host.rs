use rusqlite::OptionalExtension;
use serde::Deserialize;
use std::{
    env, fs,
    io::{self, Read, Write},
    path::PathBuf,
    sync::{Arc, Mutex},
    thread,
    time::Duration,
};

#[derive(Deserialize)]
struct Message {
    #[serde(rename = "type")]
    kind: String,
    blocked_domains: Option<Vec<String>>,
}

fn db_path() -> Result<PathBuf, String> {
    let root = env::var_os("APPDATA").ok_or("APPDATA is unavailable")?;
    let dir = PathBuf::from(root).join("com.caldrith.ctrl");
    fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    Ok(dir.join("ctrl.sqlite"))
}

fn read_policy() -> Result<Vec<String>, String> {
    let conn = rusqlite::Connection::open(db_path()?).map_err(|e| e.to_string())?;
    conn.execute("CREATE TABLE IF NOT EXISTS settings(key TEXT PRIMARY KEY,value TEXT NOT NULL)", [])
        .map_err(|e| e.to_string())?;
    let raw: Option<String> = conn
        .query_row("SELECT value FROM settings WHERE key='blocked_domains'", [], |r| r.get(0))
        .optional()
        .map_err(|e| e.to_string())?;
    match raw {
        Some(json) => serde_json::from_str::<Vec<String>>(&json).map_err(|e| e.to_string()),
        None => Ok(vec!["youtube.com".into(), "instagram.com".into(), "reddit.com".into()]),
    }
}

fn clean_domains(domains: Vec<String>) -> Result<Vec<String>, String> {
    let mut clean = Vec::new();
    for value in domains {
        let value = value.trim().to_ascii_lowercase();
        let value = value.strip_prefix("https://").or_else(|| value.strip_prefix("http://")).unwrap_or(&value);
        let host = value.strip_prefix("www.").unwrap_or(value).split('/').next().unwrap_or("");
        if host.len() > 253 || host.split('.').count() < 2 || !host.split('.').all(|part| {
            !part.is_empty() && part.len() <= 63 && part.as_bytes()[0].is_ascii_alphanumeric()
                && part.as_bytes()[part.len() - 1].is_ascii_alphanumeric()
                && part.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-')
        }) {
            return Err(format!("Invalid domain: {host}"));
        }
        if !clean.iter().any(|existing| existing == host) { clean.push(host.to_string()); }
    }
    if clean.len() > 400 { return Err("Policy exceeds 400 domains".into()); }
    Ok(clean)
}

fn write_policy(domains: Vec<String>) -> Result<Vec<String>, String> {
    let clean = clean_domains(domains)?;
    let conn = rusqlite::Connection::open(db_path()?).map_err(|e| e.to_string())?;
    conn.execute("CREATE TABLE IF NOT EXISTS settings(key TEXT PRIMARY KEY,value TEXT NOT NULL)", [])
        .map_err(|e| e.to_string())?;
    let raw = serde_json::to_string(&clean).map_err(|e| e.to_string())?;
    conn.execute("INSERT INTO settings(key,value) VALUES('blocked_domains',?1) ON CONFLICT(key) DO UPDATE SET value=excluded.value", [raw])
        .map_err(|e| e.to_string())?;
    Ok(clean)
}

fn respond(output: &Arc<Mutex<io::Stdout>>, value: serde_json::Value) -> io::Result<()> {
    let bytes = serde_json::to_vec(&value)?;
    let mut out = output.lock().map_err(|_| io::Error::other("stdout lock poisoned"))?;
    out.write_all(&(bytes.len() as u32).to_le_bytes())?;
    out.write_all(&bytes)?;
    out.flush()
}

fn main() {
    let output = Arc::new(Mutex::new(io::stdout()));
    let poll_output = output.clone();
    thread::spawn(move || {
        let mut previous: Option<Vec<String>> = None;
        loop {
            if let Ok(domains) = read_policy() {
                if previous.as_ref() != Some(&domains) {
                    let _ = respond(&poll_output, serde_json::json!({"type":"policy","blocked_domains":domains}));
                    previous = Some(domains);
                }
            }
            thread::sleep(Duration::from_secs(1));
        }
    });
    let stdin = io::stdin();
    let mut input = stdin.lock();
    loop {
        let mut header = [0; 4];
        if input.read_exact(&mut header).is_err() { break; }
        let size = u32::from_le_bytes(header) as usize;
        if size == 0 || size > 1024 * 1024 { break; }
        let mut data = vec![0; size];
        if input.read_exact(&mut data).is_err() { break; }
        let response = match serde_json::from_slice::<Message>(&data) {
            Err(error) => serde_json::json!({"type":"error","message":error.to_string()}),
            Ok(message) => match message.kind.as_str() {
                "get_policy" => match read_policy() {
                    Ok(blocked_domains) => serde_json::json!({"type":"policy","blocked_domains":blocked_domains}),
                    Err(error) => serde_json::json!({"type":"error","message":error}),
                },
                "set_policy" => match write_policy(message.blocked_domains.unwrap_or_default()) {
                    Ok(blocked_domains) => serde_json::json!({"type":"policy","blocked_domains":blocked_domains}),
                    Err(error) => serde_json::json!({"type":"error","message":error}),
                },
                _ => serde_json::json!({"type":"error","message":"Unsupported message type"}),
            },
        };
        let _ = respond(&output, response);
    }
}
