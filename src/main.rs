#![allow(unused)]
use windows::Win32::UI::WindowsAndMessaging::{
    GetForegroundWindow,
    GetWindowTextW,
    GetWindowThreadProcessId,
};
use windows::Win32::System::Threading::{ OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION };
use std::thread;
use std::time::Duration;

fn main() {
    loop {
        let window = unsafe { GetForegroundWindow() };

        let mut process_id = 0;

        unsafe {
            GetWindowThreadProcessId(window, Some(&mut process_id));
        }

        println!("Process ID: {}", process_id);

        let mut buffer = [0u16; 512];

        let length = unsafe { GetWindowTextW(window, &mut buffer) };

        let title = String::from_utf16_lossy(&buffer[..length as usize]);

        println!("Window text: {}", title);
        thread::sleep(Duration::from_secs(1));
    }
}
