# Scan: whitespace and line breaks

Type: implementation
Status: closed
Assignee: Edoardo Vassallo
Blocked by: 14

## Goal

`scan(text: &str) -> Vec<Token>` exists in `regia-cli` and knows four kinds: whitespace (one token per run of spaces and tabs), a line break, a byte order mark at offset 0, and ERROR for everything else. The BOM has its own kind, chosen with the user: as ERROR it would later report `R01_12-stray-character`, and as whitespace `layout` would read it as indentation; dropping it would break print-back.

## Spec

Chapter 23, *What the lexer hands to the parser* (`scan` knows nothing about lines). Chapter 01, *Names, Strings and characters*: a line ends with `\n` or `\r\n` (one token), and a byte order mark at the start is ignored but kept, so print-back holds.

## Rust

Book ch 5: a struct (`Token { kind, range }`), `#[derive(Debug, PartialEq)]`. No `text` method yet: returning a slice of `source` from a method on `&self` needs a lifetime annotation (ch 10), so tests slice with `&source[token.range.clone()]`; the method comes with ch 10. The kind is a fieldless enum, used here and taught properly in the next ticket (ch 6). The lexer lives in `regia-cli` for now, until *The lexer moves into `regia-core`*.

## Test first

Unit tests (a preview of ch 11): `"a \r\n"` gives ERROR, whitespace, one line break, with their ranges; and the texts of all tokens (sliced from the input by their ranges) joined give back the input. Unit tests in a `mod tests` are new here: Book ch 11.1, *How to Write Tests*, read ahead.

## Done when

The tests pass; the four checks are clean; `Token`'s doc comment follows `comments-rust.md`.

## Not here

Diagnostics (`R01_12-stray-character` comes later); names; NEWLINE, which is `layout`'s.

## Resolution

Done on 2026-12-02. `scan` is in `transpiler/crates/regia-cli/src/lexer.rs`, with 9 unit tests; the four checks are clean.

- **Four kinds, not three.** The BOM has its own kind, `ByteOrderMark`, and counts only at offset 0 (a `\u{FEFF}` elsewhere is ERROR). As ERROR it would later report `R01_12-stray-character`, and as whitespace `layout` would read it as indentation. Dropping it would break print-back and the lossless tree.
- **One whitespace token per run** of spaces and tabs, stopping at a line break, so a line's indentation is one token for `layout`.
- **A lone `\r` is ERROR**: chapter 01 allows only `\n` and `\r\n`.
- **`range: Range<usize>`**, sliced with `.clone()`: it isn't `Copy`, but cloning it copies two `usize`s and allocates nothing.
- **No `text` method**: returning a slice of `source` from `&self` needs a lifetime (ch 10), so tests slice by range.
- **The loop** is `loop` with one `if` chain; the end of the text is the `else` branch's `None`, so there is no `unwrap()`.
- **`dead_code`**: `#[cfg_attr(not(test), expect(dead_code, …))]` until M2's `regia build` calls `scan`; then the unfulfilled expectation says to remove it.
