# A missing file is an error

Type: implementation
Status: closed
Assignee: Edoardo Vassallo
Blocked by: 10

## Goal

No argument, or a file that cannot be read, gives a message on standard error and exit status 1.

## Spec

Chapter 23, *The command line* (exit status).

## Rust

Book ch 6.1–6.2, ahead of its place: `match`, here on a `Result`. New concept: `match` as an expression.

## Test first

Two integration tests, one per failure, checking the exit status and that standard output is empty.

## Done when

Both tests pass; no `expect` or `unwrap` on this path.

## Not here

`?` and error types (M2); Diagnostics.

## Resolution

Done on 2026-11-30. `main` returns `ExitCode`. `args.get(1)` and `fs::read_to_string` are each unwrapped by a `match` whose failure arm writes to standard error with `eprintln!` and leaves with `return ExitCode::FAILURE`. The arm's type is `!`, so the `match` stays an expression of the success type. `ExitCode` was chosen over `process::exit(1)`, which skips destructors. The messages name the path and the OS error. Their wording isn't spec, so the tests don't compare it. Two tests in `tests/cli.rs` (`regia_fails_with_no_argument`, `regia_fails_with_an_unreadable_file`) assert `status.code() == Some(1)` and an empty standard output. They were written together with `main`, so red-first was checked after the fact by breaking each arm in turn: each test failed only on its own arm. `main`'s doc moved from `# Panics` to `# Returns`. No `expect` or `unwrap` is left on this path. All four checks clean.
