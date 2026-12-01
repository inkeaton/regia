# Drill: ownership, borrowing and slices

Type: exercise
Status: closed
Assignee: Edoardo Vassallo
Blocked by: 11

## Goal

Know who owns a piece of text before the lexer starts slicing one.

## Spec

None.

## Rust

Book ch 4: moves, `clone`, references and `&mut`, the rules of references, string slices. Compare with C++ (`std::move`, `const&`, `std::string_view`) and Python (everything shared).

## Test first

Tests given in `docs/.dev/exercises/ch04_ownership/`: a function returning the first word of a line as `&str`, one returning a line's leading whitespace as `&str`, and one program that must be fixed by reading the borrow checker's error.

## Done when

The tests pass, clippy is clean, and each fix to the broken program is explained back.

## Not here

Lifetimes in signatures (ch 10): every function here takes one `&str` and returns a slice of it, so elision covers it.

## Resolution

Done on 2026-12-01. Exercise in `docs/.dev/exercises/ch04_ownership/`.

- **Part 1.** All three snippets were predicted and kept as tests. A `String` moves and an `i32` is `Copy`. A reference ends at its last use, not at the end of its scope (E0502). Slicing inside `è` panics at run time.
- **Part 2.** `indentation` is `&line[..line.len() - rest.len()]`, where `rest` comes from `trim_start_matches([' ', '\t'])`. `first_word` slices past the indentation, then `find(...).unwrap_or(rest.len())`. Neither allocates. Slicing at a space or tab is always safe: in UTF-8 every byte of a multi-byte character starts with `1`.
- **Part 3.** `report` borrows `&str` (clone and the give-back were rejected). `push_str` runs before `first_word` borrows (`to_string` was rejected). `make_label` returns a `String` (a `&'static str` literal can't hold text built at run time).

All 17 tests pass, and clippy and fmt are clean in both crates. For the lexer: tokens borrow the source, so the source must stay unchanged, unmoved and alive while they exist.
