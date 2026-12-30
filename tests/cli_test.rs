use std::io::Write;
use std::process::{Command, Stdio};

#[test]
fn test_no_hint_chars_flag_accepted() {
    let output = Command::new(env!("CARGO_BIN_EXE_rsvp-term"))
        .args(["--no-hint-chars", "--help"])
        .output()
        .expect("Failed to run");
    assert!(output.status.success());
}

#[test]
fn test_no_styling_flag_accepted() {
    let output = Command::new(env!("CARGO_BIN_EXE_rsvp-term"))
        .args(["--no-styling", "--help"])
        .output()
        .expect("Failed to run");
    assert!(output.status.success());
}

#[test]
fn test_env_var_args_parsed() {
    let output = Command::new(env!("CARGO_BIN_EXE_rsvp-term"))
        .env("RSVP_TERM_ARGS", "--no-hint-chars")
        .arg("--help")
        .output()
        .expect("Failed to run");
    assert!(output.status.success());
}

/// Bytes that are not UTF-8. The program reads them, then stops before it
/// opens the terminal UI, so these tests need no terminal.
const NOT_UTF8: &[u8] = &[0xff, 0xfe];

fn run_with_stdin(args: &[&str], input: &[u8]) -> (bool, String) {
    let mut child = Command::new(env!("CARGO_BIN_EXE_rsvp-term"))
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("Failed to run");
    // A child that does not read stdin can close the pipe first.
    let _ = child.stdin.take().unwrap().write_all(input);
    let output = child.wait_with_output().expect("Failed to wait");
    (
        output.status.success(),
        String::from_utf8_lossy(&output.stderr).into_owned(),
    )
}

#[test]
fn test_dash_reads_stdin() {
    let (success, stderr) = run_with_stdin(&["-"], NOT_UTF8);
    assert!(!success);
    assert!(stderr.contains("UTF-8"), "got: {stderr}");
}

#[test]
fn test_no_file_with_pipe_reads_stdin() {
    let (success, stderr) = run_with_stdin(&[], NOT_UTF8);
    assert!(!success);
    assert!(stderr.contains("UTF-8"), "got: {stderr}");
}

#[test]
fn test_export_md_rejects_stdin() {
    let (success, stderr) = run_with_stdin(&["--export-md", "-"], b"text");
    assert!(!success);
    assert!(
        stderr.contains("--export-md only works with EPUB files"),
        "got: {stderr}"
    );
}
