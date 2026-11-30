//! Checks that the `regia` binary prints back the file passed as argument.

#![allow(clippy::missing_panics_doc, reason = "a panic is how a test fails")]

use std::fs;
use std::path::Path;
use std::process::Command;

/// `regia` prints the contents of the file passed as argument.
#[test]
fn regia_prints_the_file_passed_to_it() {
    let file = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../../docs/showcase/playbooks/courtesy.regia");

    let output = Command::new(env!("CARGO_BIN_EXE_regia"))
        .arg(&file)
        .output()
        .expect("regia should run");
    let stdout = String::from_utf8(output.stdout).expect("output should be UTF-8");

    let contents = fs::read_to_string(file).expect("`courtesy.regia` should be readable");
    assert_eq!(stdout, contents);
}
