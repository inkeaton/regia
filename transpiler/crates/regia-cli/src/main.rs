//! The Regia 1.5 binary.
//!
//! Given a path, the program prints back its contents.
//! This is temporary until the commands of chapter
//! 23 (`build`, `check`, ...) replace it.

use std::env;
use std::fs;
use std::process::ExitCode;

mod lexer;

/// Prints the contents of the file passed as input.
///
/// # Returns
///
/// Returns `ExitCode::FAILURE`, after a message on standard error,
/// when there's no argument or the file can't be read. Otherwise
/// `ExitCode::SUCCESS`.
fn main() -> ExitCode {
    let args: Vec<String> = env::args().collect();

    let path = match args.get(1) {
        Some(path) => path,
        None => {
            eprintln!("No file was supplied as argument. usage: `regia <path>`");
            return ExitCode::FAILURE;
        }
    };
    let contents = match fs::read_to_string(path) {
        Ok(contents) => contents,
        Err(error) => {
            eprintln!("File at {path} could not be read. Reason: {error}");
            return ExitCode::FAILURE;
        }
    };
    print!("{contents}");

    ExitCode::SUCCESS
}
