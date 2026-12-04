# A stray character is R01_12-stray-character

Type: implementation
Status: closed
Assignee: Edoardo Vassallo
Blocked by: 17

## Goal

`scan` returns its Diagnostics in a list beside the tokens, and the first one is `R01_12-stray-character`.

## Spec

Chapter 01, `R01_12-stray-character`; chapter 23, *What the lexer hands to the parser*: a stray character is an ERROR token, which the parser steps over silently, so the mistake is reported once. Chapter 23, *Diagnostics*: `enum Code` (*Review: Diagnostics and where checks live*). The case `01-statements-and-blocks/bad-character-reported-once.regia` exists; it runs from M3.

## Rust

Book ch 6.1 again: `enum Code` holding only `R01_12-stray-character` for now, and a `Diagnostic` struct. Returning two lists from one function: a struct (`Lexed { tokens, diagnostics }`) rather than a tuple, and why.

## Test first

A unit test: `DO $glare` gives one `R01_12-stray-character` at the `$`, and the `$` is an ERROR token.

## Done when

The test passes; the dump shows the ERROR token; the four checks are clean.

## Not here

Non-ASCII stray characters (they need ch 8, in *Scan: Strings and R01_13-malformed-string*); rendering Diagnostics.

## Resolution

Done on 2026-12-04. In `transpiler/crates/regia-cli/src/lexer.rs`; the four checks are clean.

- **`enum Code`** has one variant, `R01_12StrayCharacter`: a code's `_` sits between digits, which `non_camel_case_types` allows (`R01_12_StrayCharacter` warns). **`Diagnostic { code, range }`** derives `Debug, PartialEq`; a `Span` with a file, severity and message come later.
- **`scan(text: &str) -> Lexed`**, with `Lexed { tokens, diagnostics }`: a struct, not a tuple, so both lists are reached by name. `Lexed` has no derives; its fields are read only in tests, so it carries `cfg_attr(not(test), expect(dead_code, …))` like `scan`.
- **One `R01_12-stray-character` per `Error` token, at the same bytes**, pushed in the one arm that makes `Error`. Until ticket 19 punctuation is still `Error`, so it reports too.
- **Decided with the user, no spec change:** a lone `\r` and a `\u{FEFF}` after offset 0 are stray characters, errors under `R01_12`, as chapter 01 already reads. Neither is something a writer can mean; a warning would leave the parser guessing at an invisible character. The help goes into the message when Diagnostics are rendered: name an invisible character by code point, and say a lone `\r` wants `\n` or `\r\n` line endings (a file in classic Mac endings gets one `R01_12` per line).
- **Tests:** `a_stray_character_is_reported_once` (tokens and Diagnostics of `DO $glare`), `dump_shows_a_stray_character`, `scan_keywords_and_names` now asserts no Diagnostics, and `alone_r_is_an_error` and `bom_not_at_the_start_is_an_error` assert their `R01_12`. Red checked by removing the push: exactly those three fail.
