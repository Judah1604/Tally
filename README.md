# Tally

A small Windows tool that tracks which app you're using and for how long, right from your terminal. Written in Rust.

```
Zed.exe 1204.3s | firefox.exe 311.0s | WindowsTerminal.exe 98.7s
```

The line updates live every second, and your totals are saved to a local database so they're still there the next time you open it.

## What it does

- **Tracks the focused app.** Once a second it checks which window is in front and credits the time to that app's `.exe`.
- **Live one-line display.** Apps are sorted by time, biggest first, and the line adapts to your terminal width.
- **Pauses when you walk away.** If you haven't touched the keyboard or mouse for a set time, the current session is closed and the idle time is subtracted, so lunch breaks don't count.
- **Remembers your day.** Sessions are stored in a local SQLite database, and today's totals are loaded again on startup.
- **Saves on exit.** Pressing Ctrl+C closes and saves the session you were in, so the last app isn't lost.
- **Ignores tiny sessions.** Anything under a second (alt-tabbing through windows) isn't recorded.

## Privacy

- Only the app's executable name is recorded (for example `Code.exe`). **Window titles are never read**, so nothing like email subjects or page names is stored.
- Everything stays on your machine in `tally.db`. Nothing uses the network.
- `tally.db` is your personal activity data, so keep it out of version control (it's in `.gitignore`).

## Requirements

- Windows 10 or 11
- [Rust](https://rustup.rs) (stable, MSVC toolchain) and the Microsoft C++ Build Tools

## Run it

```
git clone https://github.com/Judah1604/tally
cd tally
cargo run
```

The first build downloads and compiles the dependencies, which takes a few minutes. Later builds are fast. For the best display, use Windows Terminal or PowerShell. Some embedded editor terminals don't handle the single-line redraw.

Press **Ctrl+C** to quit and save.

## How it works

Each second the program asks Windows which window is in front, finds the process that owns it, and reads the process's executable name. When the focused app changes, the old session is closed: its length is added to the in-memory totals and a row is written to the database. Idle time comes from the Windows `GetLastInputInfo` call.

```
src/
├── main.rs      the main loop
├── winapi.rs    Windows calls: focused app, idle time
├── db.rs        SQLite: create table, today's summary
├── session.rs   the session type and closing logic
└── display.rs   the one-line terminal output
```

Sessions are stored as app name, start time and end time (Unix seconds), so any totals can be worked out from the raw rows later.

## Built with

[`windows`](https://crates.io/crates/windows) for the Win32 API, [`rusqlite`](https://crates.io/crates/rusqlite) for storage, [`chrono`](https://crates.io/crates/chrono) for working out "today", [`terminal_size`](https://crates.io/crates/terminal_size) for the display width, and [`ctrlc`](https://crates.io/crates/ctrlc) for saving on exit.

## Known limits

- Windows only.
- Apps running as administrator may refuse to be read, so their time is skipped.
- The idle threshold is a constant in `main.rs`. Change it there.
- The session you're currently in is only saved when you leave the app or quit cleanly. A crash, power loss or forced shutdown loses that one session.
- Totals are for today only. Older data stays in the database but isn't shown yet.

## What's next

A popup window opened with a global hotkey, showing today's breakdown, built with Tauri. This console version stays as the simple, working base.

You can track the desktop app's progress in [here](https://github.com/Judah1604/tally-app)

## License

Add one before sharing publicly (MIT is a common choice for small tools).