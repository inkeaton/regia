# The token dump

Type: implementation
Status: closed
Assignee: Edoardo Vassallo
Blocked by: 16, 36

## Goal

A dump function prints one token per line, and the first `insta` snapshot holds one.

## Spec

Chapter 23, *Tests*: one token per line with its kind, range and text; virtual tokens with empty text. Dumps are functions of the core used by tests; there is no dump command.

## Rust

An external crate as a dev-dependency (Book ch 7, *Using External Packages*, met in ch 2). Building a `String` with `format!` and `push_str`. Check `insta`'s current version and inline-snapshot API with crate-researcher and docs-researcher first; install `cargo-insta`.

## Test first

An inline snapshot of the dump of `WHEN food_served\n`, written empty, filled and reviewed with `cargo insta review`.

## Done when

The snapshot is accepted after reading it; the four checks are clean.

## Not here

File snapshots (ASL, M7).

## Choices settled before the test (2026-12-04)

- Line format: rowan's, `WhenKw@0..4 "WHEN"`, so token and tree dumps read alike.
- The dump takes `text` and `&[Token]`, so `layout`'s tokens (ticket 27) use the same function.
- Every line ends with `\n`, the last one included.

## Resolution

Done on 2026-12-04. `token_dump` is in `transpiler/crates/regia-cli/src/lexer.rs`, with the inline snapshot test `dump_of_a_when_line`; the four checks are clean.

- **`insta` 1.49.0** is a dev-dependency of `regia-cli` (ticket 22 moves it with the lexer). `[profile.dev.package]` sets `opt-level = 3` for `insta` and `similar` in the workspace root, since Cargo ignores member profiles. `*.pending-snap` is ignored by git. `cargo-insta` is installed locally.
- **`fn token_dump(text: &str, tokens: &[Token]) -> String`**: one line per token, `Kind@start..end "text"`, every line ending in `\n`. Kind and range print with `{:?}`; the text is `text` sliced by a clone of the range and printed with `{:?}`, so a line break's text stays on its line. A virtual token (ticket 27) prints `""` with no change.
- **The snapshot** was traced on paper first (`Newline` corrected to `LineBreak`: `scan` has no virtual tokens), then accepted with `cargo insta review` after a dry run that rejected a placeholder.
- **Not here:** `write!` into the `String` to save the per-line allocation (needs `fmt::Write`, ch 10; measure in M9).
