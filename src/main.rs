#![allow(unused)]
use std::collections::HashMap;
use windows::Win32::UI::WindowsAndMessaging::{
    GetForegroundWindow,
    GetWindowTextW,
    GetWindowThreadProcessId,
};
use windows::Win32::Foundation::CloseHandle;
use windows::Win32::System::Threading::{
    OpenProcess,
    QueryFullProcessImageNameW,
    PROCESS_QUERY_LIMITED_INFORMATION,
    PROCESS_NAME_WIN32,
};
use std::thread;
use std::time::{ Duration, Instant };
use std::path::Path;
use windows::core::{ Result, PWSTR };
use std::io::{ self, Write };

fn main() {
    let mut apps: HashMap<String, f64> = HashMap::new();

    let mut last_sample = Instant::now();
    loop {
        let window = unsafe { GetForegroundWindow() };

        let mut process_id = 0;

        unsafe {
            GetWindowThreadProcessId(window, Some(&mut process_id));
        }
        let handle = match (
            unsafe {
                OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, process_id)
            }
        ) {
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
                &mut name_buffer_size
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

        print!("\x1B[2J\x1B[H");
        println!("TALLY — LIVE TRACKING\n");

        for (app, time) in &apps {
            println!("{:<20} {:.2} seconds", app, time);
        }

        io::stdout().flush().unwrap();

        thread::sleep(Duration::from_secs(1));
    }
}
// let mut title_buffer = [0u16; 512];

// let length = unsafe { GetWindowTextW(window, &mut title_buffer) };

// let title = String::from_utf16_lossy(&title_buffer[..length as usize]);

// println!("Window text: {}", title);
