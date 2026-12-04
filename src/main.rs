use std::collections::HashMap;
use std::io::Write;
use std::path::Path;
use std::time::{Duration, Instant};
use std::{io, thread};
use windows::Win32::Foundation::CloseHandle;
use windows::Win32::System::Threading::{
    OpenProcess, PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION, QueryFullProcessImageNameW,
};
use windows::Win32::UI::WindowsAndMessaging::{GetForegroundWindow, GetWindowThreadProcessId};
use windows::core::PWSTR;
use terminal_size::{terminal_size, Width};

struct AppSession {
    app_name: String,
    started_at: Instant,
}

fn main() {
    let mut totals: HashMap<String, f64> = HashMap::new();
    let mut current: Option<AppSession> = None;

    loop {
        let seen = focused_app();

        if let Some(name) = seen {
            // Step 1: decide. This borrow ends as soon as `changed` is computed.
            let changed = match &current {
                Some(session) => session.app_name != name,
                None => true,
            };

            // Step 2: act.
            if changed {
                if let Some(old) = current.take() {
                    *totals.entry(old.app_name).or_insert(0.0) +=
                        old.started_at.elapsed().as_secs_f64();
                }
                current = Some(AppSession {
                    app_name: name,
                    started_at: Instant::now(),
                });
            }
        }
        // Copy the totals just for display, then add the running time of the current app.
        let mut display: HashMap<&String, f64> = totals.iter().map(|(k, v)| (k, *v)).collect();
        if let Some(session) = &current {
            *display.entry(&session.app_name).or_insert(0.0) +=
                session.started_at.elapsed().as_secs_f64();
        }
        
        let mut entries: Vec<(&String, f64)> = display.into_iter().collect();
        entries.sort_by(|a, b| b.1.total_cmp(&a.1));

        let width = terminal_size()
            .map(|(Width(w), _)| w as usize)
            .unwrap_or(80)
            .saturating_sub(1);
        
        let line: String = entries
            .iter()
            .map(|(app, time)| format!("{} {:.1}s", app, time))
            .collect::<Vec<_>>()
            .join(" | ")
            .chars()
            .take(width)
            .collect();
        
        print!("\r{:<80}", line);
        io::stdout().flush().unwrap();

        thread::sleep(Duration::from_secs(1));
    }
}

fn focused_app() -> Option<String> {
    let window = unsafe { GetForegroundWindow() };

    let mut process_id = 0;

    unsafe {
        GetWindowThreadProcessId(window, Some(&mut process_id));
    }
    let handle = match unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, process_id) }
    {
        Ok(handle) => handle,
        Err(_) => {
            return None;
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

    unsafe {
        let _ = CloseHandle(handle);
    }

    if result.is_err() {
        return None;
    }

    let full_path = String::from_utf16_lossy(&name_buffer[..name_buffer_size as usize]);

    let app_name = Path::new(&full_path)
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or(&full_path)
        .to_string();

    Some(app_name)
}
