//! End-to-end tests driving the compiled binary.

use std::io::Write;
use std::process::{Command, Stdio};

fn run(args: &[&str], stdin: &str) -> (bool, String) {
    let mut child = Command::new(env!("CARGO_BIN_EXE_wordfreq"))
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .expect("spawn wordfreq");
    child
        .stdin
        .as_mut()
        .unwrap()
        .write_all(stdin.as_bytes())
        .unwrap();
    let out = child.wait_with_output().unwrap();
    (out.status.success(), String::from_utf8_lossy(&out.stdout).into_owned())
}

#[test]
fn counts_words_from_stdin() {
    let (ok, out) = run(&[], "the cat sat. The cat ran.");
    assert!(ok);
    assert!(out.contains("cat"));
    assert!(out.contains("words:            6"));
}

#[test]
fn stopwords_and_json() {
    let (ok, out) = run(&["--stopwords", "--format", "json"], "the the the rust");
    assert!(ok);
    assert!(out.contains("\"term\": \"rust\""));
    assert!(!out.contains("\"term\": \"the\""));
}

#[test]
fn missing_file_fails() {
    let (ok, _) = run(&["/nonexistent/file.txt"], "");
    assert!(!ok);
}
