mod display;
mod session;
mod winapi;
mod db;

use display::print_one_line_terminal;
use session::{AppSession, close_session};
use winapi::{focused_app, idle_seconds};
use db::{open_db, load_totals};

use std::collections::HashMap;
use std::thread;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

fn main() {
    let mut totals: HashMap<String, f64> = HashMap::new();
    let mut current: Option<AppSession> = None;
    
    let conn = open_db();
    load_totals(&mut totals, &conn);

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

