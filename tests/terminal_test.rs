//! Tests that run the program in a pseudo-terminal.
#![cfg(unix)]

use portable_pty::{CommandBuilder, PtySize, native_pty_system};
use std::io::{Read, Write};
use std::sync::mpsc;
use std::time::{Duration, Instant};

const TIMEOUT: Duration = Duration::from_secs(20);

struct Outcome {
    screen: String,
    exit_code: u32,
}

/// Run a shell command in a pseudo-terminal. Press `q` when the screen shows
/// `quit_at`. In the script, `$RSVP` is the program.
fn run_in_terminal(script: &str, quit_at: Option<&str>) -> Outcome {
    let pty = native_pty_system()
        .openpty(PtySize {
            rows: 24,
            cols: 80,
            pixel_width: 0,
            pixel_height: 0,
        })
        .unwrap();

    let mut command = CommandBuilder::new("sh");
    command.args(["-c", script]);
    command.env("RSVP", env!("CARGO_BIN_EXE_rsvp-term"));
    command.env("TERM", "xterm-256color");
    let mut child = pty.slave.spawn_command(command).unwrap();
    drop(pty.slave);

    let mut reader = pty.master.try_clone_reader().unwrap();
    let mut writer = pty.master.take_writer().unwrap();
    let (sender, receiver) = mpsc::channel();
    std::thread::spawn(move || {
        let mut buffer = [0; 4096];
        while let Ok(count @ 1..) = reader.read(&mut buffer) {
            if sender.send(buffer[..count].to_vec()).is_err() {
                break;
            }
        }
    });

    let start = Instant::now();
    let mut bytes = Vec::new();
    let mut quit_at = quit_at;
    loop {
        if let Ok(chunk) = receiver.recv_timeout(Duration::from_millis(20)) {
            bytes.extend(chunk);
        }
        let screen = String::from_utf8_lossy(&bytes).into_owned();
        if quit_at.is_some_and(|text| screen.contains(text)) {
            writer.write_all(b"q").unwrap();
            quit_at = None;
        }
        if let Some(status) = child.try_wait().unwrap() {
            bytes.extend(receiver.iter().flatten());
            return Outcome {
                screen: String::from_utf8_lossy(&bytes).into_owned(),
                exit_code: status.exit_code(),
            };
        }
        if start.elapsed() > TIMEOUT {
            child.kill().unwrap();
            panic!("The program did not stop. Screen: {screen:?}");
        }
    }
}

#[test]
fn test_dash_shows_piped_text_and_reads_keys() {
    let outcome = run_in_terminal(
        "printf '# Piped\\n\\nalpha bravo charlie' | \"$RSVP\" -",
        Some("Piped"),
    );
    assert_eq!(outcome.exit_code, 0, "{:?}", outcome.screen);
    assert!(outcome.screen.contains("WPM"), "{:?}", outcome.screen);
}

#[test]
fn test_no_file_shows_piped_text_and_reads_keys() {
    let outcome = run_in_terminal(
        "printf '# Piped\\n\\nalpha bravo charlie' | \"$RSVP\"",
        Some("Piped"),
    );
    assert_eq!(outcome.exit_code, 0, "{:?}", outcome.screen);
    assert!(outcome.screen.contains("WPM"), "{:?}", outcome.screen);
}

#[test]
fn test_no_file_in_terminal_shows_usage() {
    let outcome = run_in_terminal("\"$RSVP\"", None);
    assert_eq!(outcome.exit_code, 2, "{:?}", outcome.screen);
    assert!(outcome.screen.contains("Usage:"), "{:?}", outcome.screen);
    assert!(outcome.screen.contains("<FILE>"), "{:?}", outcome.screen);
}
