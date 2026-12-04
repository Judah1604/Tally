use std::collections::HashMap;
use std::io::{self, Write};
use std::path::Path;
use std::thread;
use std::time::{Duration, Instant};
use windows::Win32::Foundation::CloseHandle;
use windows::Win32::System::Threading::{
    OpenProcess, PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION, QueryFullProcessImageNameW,
};
use windows::Win32::UI::WindowsAndMessaging::{
    GetForegroundWindow, GetWindowThreadProcessId,
};
use windows::core::{PWSTR};

struct AppSession {
    app_name: String,
    started_at: Instant
}

fn main() {
    let mut apps: HashMap<String, f64> = HashMap::new();

    let mut last_sample = Instant::now();
    let mut current_session: Option<AppSession> = None;
    loop {
        let window = unsafe { GetForegroundWindow() };

        let mut process_id = 0;

        unsafe {
            GetWindowThreadProcessId(window, Some(&mut process_id));
        }
        let handle =
            match (unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, process_id) }) {
                Ok(handle) => handle,
                Err(_) => {
                    thread::sleep(Duration::from_secs(1));
                    continue;
                }
            };

        let mut name_buffer = [0u16; 512];
        let mut name_buffer_size = name_buffer.len() as u32;

        let result = unsafe {
            QueryFullProcessImageNameW(
                handle,
                PROCESS_NAME_WIN32,
                PWSTR(name_buffer.as_mut_ptr()),
                &mut name_buffer_size,
            )
        };

        if result.is_err() {
            unsafe {
                CloseHandle(handle).unwrap();
            }

            continue;
        }

        unsafe {
            CloseHandle(handle).unwrap();
        }

        let full_path = String::from_utf16_lossy(&name_buffer[..name_buffer_size as usize]);

        let app_name = Path::new(&full_path)
            .file_name()
            .and_then(|name| name.to_str())
            .unwrap_or(&full_path)
            .to_string();

        let now = Instant::now();

        let elapsed = now.duration_since(last_sample).as_secs_f64();

        last_sample = now;

        *apps.entry(app_name).or_insert(0.0) += elapsed;

        let mut entries: Vec<(&String, &f64)> = apps.iter().collect();
        entries.sort_by(|a, b| b.1.partial_cmp(a.1).unwrap());

        let line = entries
            .iter()
            .map(|(app, time)| format!("{} {:.1}s", app, time))
            .collect::<Vec<_>>()
            .join(" | ");

        print!("\r\x1B[K{}", line);
        io::stdout().flush().unwrap();

        thread::sleep(Duration::from_secs(1));
    }
}
