#[cfg(windows)]
mod windows_guard {
    use serde::Deserialize;
    use std::{ffi::OsString, fs, os::windows::ffi::OsStringExt, path::PathBuf, thread, time::Duration};

    #[derive(Deserialize)]
    struct Config { blocked_processes: Vec<String> }

    #[repr(C)]
    struct ProcessEntry32W {
        size: u32, usage: u32, pid: u32, default_heap_id: usize, module_id: u32,
        threads: u32, parent_pid: u32, priority: i32, flags: u32, exe_file: [u16; 260],
    }

    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn CreateToolhelp32Snapshot(flags: u32, pid: u32) -> *mut core::ffi::c_void;
        fn Process32FirstW(snapshot: *mut core::ffi::c_void, entry: *mut ProcessEntry32W) -> i32;
        fn Process32NextW(snapshot: *mut core::ffi::c_void, entry: *mut ProcessEntry32W) -> i32;
        fn OpenProcess(access: u32, inherit: i32, pid: u32) -> *mut core::ffi::c_void;
        fn TerminateProcess(process: *mut core::ffi::c_void, exit_code: u32) -> i32;
        fn CloseHandle(handle: *mut core::ffi::c_void) -> i32;
    }

    const SNAP_PROCESS: u32 = 0x0000_0002;
    const PROCESS_TERMINATE: u32 = 0x0001;

    fn terminate_matches(names: &[String]) {
        unsafe {
            let snapshot = CreateToolhelp32Snapshot(SNAP_PROCESS, 0);
            if snapshot as isize == -1 { return; }
            let mut entry: ProcessEntry32W = std::mem::zeroed();
            entry.size = std::mem::size_of::<ProcessEntry32W>() as u32;
            if Process32FirstW(snapshot, &mut entry) != 0 {
                loop {
                    let length = entry.exe_file.iter().position(|c| *c == 0).unwrap_or(entry.exe_file.len());
                    let exe = OsString::from_wide(&entry.exe_file[..length]).to_string_lossy().to_ascii_lowercase();
                    let protected = ["ctrl.exe", "ctrl-app-guard.exe", "system", "system.exe", "csrss.exe", "wininit.exe", "services.exe", "lsass.exe", "winlogon.exe", "smss.exe", "registry.exe", "svchost.exe"];
                    let matches = names.iter().any(|name| {
                        let configured = name.trim().to_ascii_lowercase();
                        configured == exe || (configured == "settings.exe" && exe == "systemsettings.exe")
                    });
                    if !protected.contains(&exe.as_str()) && matches {
                        let process = OpenProcess(PROCESS_TERMINATE, 0, entry.pid);
                        if !process.is_null() {
                            let _ = TerminateProcess(process, 1);
                            let _ = CloseHandle(process);
                        }
                    }
                    if Process32NextW(snapshot, &mut entry) == 0 { break; }
                }
            }
            let _ = CloseHandle(snapshot);
        }
    }

    pub fn run() {
        let mut args = std::env::args().skip(1);
        if args.next().as_deref() != Some("--config") { return; }
        let Some(path) = args.next() else { return; };
        let config_path = PathBuf::from(path);
        loop {
            let names = fs::read_to_string(&config_path)
                .ok()
                .and_then(|json| serde_json::from_str::<Config>(&json).ok())
                .map(|config| config.blocked_processes)
                .unwrap_or_default();
            if !names.is_empty() { terminate_matches(&names); }
            thread::sleep(Duration::from_millis(100));
        }
    }
}

#[cfg(windows)]
fn main() { windows_guard::run(); }

#[cfg(not(windows))]
fn main() {}
