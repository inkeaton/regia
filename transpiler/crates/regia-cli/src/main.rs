//! The Regia 1.5 binary.
//!
//! Given a path, the program prints back its contents.
//! This is temporary until the commands of chapter
//! 23 (`build`, `check`, ...) replace it.

use std::env;
use std::fs;

/// Prints the contents of the file passed as input.
///
/// # Panics
///
/// Panics if no argument is passed at all, or if the passed path is to
/// an invalid file which cannot be read.
fn main() {
    let args: Vec<String> = env::args().collect();

    let file_path = &args[1];

    let contents = fs::read_to_string(file_path).expect("The path should point to a text file");
    print!("{contents}");
}
