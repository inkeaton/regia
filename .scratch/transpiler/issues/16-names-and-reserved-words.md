# Scan: names and every reserved word

Type: implementation
Status: closed
Assignee: Edoardo Vassallo
Blocked by: 15

## Goal

A name is a NAME token, and each reserved word is a kind of its own.

## Spec

Chapter 01, *Names, Strings and characters* and *Reserved words*: the 2.0, later and retired words get kinds too (chapter 23: context never decides whether a word is a keyword). Keywords are matched exactly: `when` is a name. `BELIEVE` and the other dropped 1.0 words are names.

## Rust

Book ch 6.1–6.2: an enum with many variants, `match` on a `&str` to pick the kind, exhaustiveness. A small drill first: an enum and a `match` with no lexer in it.

## Test first

Unit tests: `WHEN`, `when`, `EVENT`, `TOLD`, `BELIEVE` and `food_served` get the kinds above.

## Done when

The tests pass; every word of *Reserved words* has a kind, checked by counting against the list; the four checks are clean.

## Not here

Dotted names (a later ticket); `R01_10-keyword-as-name`, which isn't the lexer's.

## Resolution

Done on 2026-12-03. `name_length`, `word_kind` and the name branch of `scan` are in `transpiler/crates/regia-cli/src/lexer.rs`, with 19 unit tests; the four checks are clean.

- **`SyntaxKind`**, renamed from `Kind`: clippy's `enum_variant_names` flagged `Kind::KindKw` (the Instancing word `KIND`), and `SyntaxKind` is the name rowan's tree uses in M2.
- **`Kw` on every keyword, `Name` for names.** The keyword `NAME` and the name token would both be `Name`, and `SELF` can't be a variant called `Self`; one suffix on every keyword solves both, as rust-analyzer does.
- **A flat enum**, 127 variants, in chapter 01's families and order, one nested divider per family. A category nested in the kind (`Keyword(Keyword::When)`) was weighed and dropped: a word has several roles (`BY`, `OR`, `RANDOMLY`), the parser matches single words, and rowan needs one flat list. Questions like "is it retired" will be methods listing variants.
- **Variant docs** are ``/// `WORD`, a <family word> (chapter NN).``; retired words name their replacement.
- **A word is read whole, then looked up**: `WHENEVER` is one name. A name starts with an ASCII letter, so `_hi` and `2food` give an `Error` and then a name, and `caffè` gives the name `caff` and an `Error` for `è`.
- **Names stay ASCII in 1.5.** Unicode names were asked for and recorded for later in the post-2.0 backlog (`.scratch/regia-2/map.md`): Jason atoms are ASCII, and the encoding and case folding need a design of their own.
- **The count test** holds the 122 words in a `[&str; 122]` and checks that each has a kind of its own and none is `Name`. It is only as complete as that array; a forgotten `word_kind` arm is a `Name` the compiler can't see (a macro in ch 20 could generate both from one list).
- **Split of the work**, now in `docs/.dev/CLAUDE.md`: the user wrote the Plan header family, the functions and every test; Claude wrote the other 117 variants, arms and array words, generated from a table checked against the spec, and applied the doc corrections from review.
- **`name_length` returns `usize`, 0 for no name.** Moving to `Option<usize>` with `else if let` is left to ticket 20, which teaches `if let` and reworks this branch.
