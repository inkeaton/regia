# Print a file

Type: implementation
Status: closed
Assignee: Edoardo Vassallo
Blocked by: 09

## Goal

`regia <path>` prints the file unchanged.

## Spec

Chapter 23: the CLI gathers files, the core does no I/O. The bare `regia <path>` is scaffolding until the commands of M8.

## Rust

Book ch 12.1–12.2, ahead of its place: arguments and `fs::read_to_string`. New concept: calling the standard library; `Result` is met only as `expect`, and is covered in ch 9.

## Test first

An integration test runs the binary on `docs/showcase/playbooks/courtesy.regia` and compares the output with the file, byte for byte.

## Done when

The test passes, and running it on a showcase file shows the file.

## Not here

Any error handling.

## Resolution

Done on 2026-11-30. `regia <path>` reads the file with `fs::read_to_string` and writes it with `print!` (not `println!`: the file brings its own final newline). The path goes to the OS as given, so a relative path resolves against the working directory. A first version joined it to `env!("CARGO_MANIFEST_DIR")`, which builds the source folder into the binary. `tests/cli.rs` builds the fixture's absolute path from `CARGO_MANIFEST_DIR` and passes it to `.arg(&file)`, so it doesn't depend on the directory Cargo runs tests from. It was seen failing first, on a leftover `With text:` prefix. `main` documents its two panics (no argument, unreadable file) under `# Panics`; ticket 11 removes both. All four checks clean.
