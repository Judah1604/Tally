use crate::AppSession;
use std::collections::HashMap;
use std::io;
use std::io::Write;
use terminal_size::{Width, terminal_size};

pub fn print_one_line_terminal(totals: &HashMap<String, f64>, current: &Option<AppSession>) {
    let mut entries = live_summary(totals, current);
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

fn live_summary(totals: &HashMap<String, f64>, current: &Option<AppSession>) -> Vec<(String, f64)> {
    let mut display: HashMap<&String, f64> = totals.iter().map(|(k, v)| (k, *v)).collect();
    if let Some(session) = &current {
        *display.entry(&session.app_name).or_insert(0.0) +=
            session.started_at.elapsed().as_secs_f64();
    }

    let mut entries: Vec<(String, f64)> =
        display.into_iter().map(|(k, v)| (k.clone(), v)).collect();

    // Sort highest duration first (descending)
    entries.sort_by(|a, b| b.1.total_cmp(&a.1));

    entries
}
