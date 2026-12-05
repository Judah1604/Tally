use rusqlite::Connection;
use std::collections::HashMap;
use std::io::Write;
use std::path::Path;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
use std::{io, thread};
use terminal_size::{Width, terminal_size};
use windows::Win32::Foundation::CloseHandle;
use windows::Win32::System::SystemInformation::GetTickCount;
use windows::Win32::System::Threading::{
    OpenProcess, PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION, QueryFullProcessImageNameW,
};
use windows::Win32::UI::Input::KeyboardAndMouse::{GetLastInputInfo, LASTINPUTINFO};
use windows::Win32::UI::WindowsAndMessaging::{GetForegroundWindow, GetWindowThreadProcessId};
use windows::core::PWSTR;
use chrono::Local;

struct AppSession {
    app_name: String,
    started_at: Instant,
    started_unix: i64,
}

fn main() {
    let mut totals: HashMap<String, f64> = HashMap::new();
    let mut current: Option<AppSession> = None;
    let midnight = Local::now()
        .date_naive()
        .and_hms_opt(0, 0, 0)
        .unwrap()
        .and_local_timezone(Local)
        .single()
        .unwrap()
        .timestamp();

    let conn = rusqlite::Connection::open("tally.db").unwrap();
    conn.execute(
        "CREATE TABLE IF NOT EXISTS sessions (
            id INTEGER PRIMARY KEY,
            app_name TEXT NOT NULL,
            started_at INTEGER NOT NULL,
            ended_at INTEGER NOT NULL
        )",
        [],
    )
    .unwrap();

    let mut statement = conn
        .prepare(
            "SELECT app_name, COALESCE(SUM(ended_at - started_at), 0)
            FROM sessions
            WHERE started_at >= ?1
            GROUP BY app_name",
        )
        .unwrap();

    let rows = statement
        .query_map([midnight], |row| {
            let app: String = row.get(0)?;
            let secs: i64 = row.get(1)?;
            Ok((app, secs))
        })
        .unwrap();

    for row in rows {
        let (app, secs) = row.unwrap();
        totals.insert(app, (secs as f64).max(0.0));
    }

    loop {
        let seen = focused_app();
        let idle = idle_seconds();
        let mut is_idle = false;
        let mut idle_time = 0.0;

        if let Some(seconds) = idle {
            idle_time = seconds;
            if seconds >= 10.0 {
                is_idle = true;
            }
        }

        if is_idle {
            if let Some(old) = current.take() {
                let trimmed = old.started_at.elapsed().as_secs_f64() - idle_time;
                close_session(&old, &mut totals, trimmed.max(0.0), &conn);
            }
        } else if let Some(name) = seen {
            let changed = match &current {
                Some(session) => session.app_name != name,
                None => true,
            };

            if changed {
                if let Some(old) = current.take() {
                    close_session(
                        &old,
                        &mut totals,
                        old.started_at.elapsed().as_secs_f64(),
                        &conn,
                    );
                }
                current = Some(AppSession {
                    app_name: name,
                    started_at: Instant::now(),
                    started_unix: SystemTime::now()
                        .duration_since(UNIX_EPOCH)
                        .unwrap()
                        .as_secs() as i64,
                });
            }
        }

        print_one_line_terminal(&totals, &current);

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

fn print_one_line_terminal(totals: &HashMap<String, f64>, current: &Option<AppSession>) {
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

    print!("\r{:<w$}", line, w = width);
    io::stdout().flush().unwrap();
}

fn idle_seconds() -> Option<f64> {
    let now = unsafe { GetTickCount() };

    let mut last_input_info = LASTINPUTINFO {
        cbSize: std::mem::size_of::<LASTINPUTINFO>() as u32,
        dwTime: 0,
    };

    let ok = unsafe { GetLastInputInfo(&mut last_input_info) };

    if !ok.as_bool() {
        return None;
    }

    let idle = now.wrapping_sub(last_input_info.dwTime) as f64 / 1000.0;

    Some(idle)
}

fn close_session(
    old: &AppSession,
    totals: &mut HashMap<String, f64>,
    adder: f64,
    conn: &Connection,
) {
    if adder > 1.0 {
        *totals.entry(old.app_name.clone()).or_insert(0.0) += adder;
        conn.execute(
            "INSERT INTO sessions (app_name, started_at, ended_at) VALUES (?1, ?2, ?3)",
            rusqlite::params![
                old.app_name,
                old.started_unix,
                old.started_unix + adder as i64
            ],
        )
        .unwrap();
    }
}
