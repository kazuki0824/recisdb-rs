#![cfg(feature = "prioritized_card_reader")]

use std::process::Command;

fn assert_invalid_card_rejected(args: &[&str]) {
    let output = Command::new(env!("CARGO_BIN_EXE_recisdb"))
        .args(args)
        .arg("--card")
        .arg("a".repeat(1024))
        .arg("-")
        .env("RUST_LOG", "error")
        .output()
        .unwrap();

    assert_eq!(output.status.code(), Some(1));
    assert!(
        String::from_utf8_lossy(&output.stderr).contains("Failed to set card reader name:"),
        "stderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );
}

#[test]
fn decode_rejects_invalid_card_name_before_opening_input() {
    assert_invalid_card_rejected(&["decode", "--input", "-"]);
}

#[cfg(any(target_os = "linux", target_os = "windows"))]
#[test]
fn tune_rejects_invalid_card_name_before_opening_tuner() {
    assert_invalid_card_rejected(&["tune", "--device", "unused", "--channel", "T13"]);
}
