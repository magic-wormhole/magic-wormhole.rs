//! Integration tests for the wormhole cli

use snapbox::{Data, cmd::Command};

#[track_caller]
fn check_cli(case: &str, args: &[&str], code: i32) {
    let snapshot = std::path::Path::new("tests/cmd").join(case);
    Command::new(snapbox::cmd::cargo_bin!("wormhole-rs"))
        .args(args)
        .assert()
        .code(code)
        .stdout_eq(Data::read_from(&snapshot.with_extension("stdout"), None))
        .stderr_eq(Data::read_from(&snapshot.with_extension("stderr"), None));
}

#[test]
fn basic() {
    check_cli("basic", &[], 2);
}

#[test]
fn forward() {
    check_cli("forward", &["forward"], 2);
}

#[test]
fn help() {
    check_cli("help", &["--help"], 0);
}

#[test]
fn receive_help() {
    check_cli("receive-help", &["receive", "--help"], 0);
}

#[test]
fn send_help() {
    check_cli("send-help", &["send", "--help"], 0);
}

#[test]
fn send_invalid_file() {
    check_cli("send-invalid-file", &["send", "INVALID_FILE"], 1);
}

#[test]
fn send_many_help() {
    check_cli("send-many-help", &["send-many", "--help"], 0);
}

#[test]
fn send_many() {
    check_cli("send-many", &["send-many"], 2);
}

#[test]
fn send() {
    check_cli("send", &["send"], 2);
}
