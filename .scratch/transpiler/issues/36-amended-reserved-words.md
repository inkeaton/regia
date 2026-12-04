# Scan: the amended reserved words

Type: implementation
Status: closed
Assignee: Edoardo Vassallo
Blocked by: 16

## Goal

The lexer's keywords match chapter 01's *Reserved words* again after the syntax amendments of 2026-12-03 (`.scratch/syntax-amendments/map.md`): four new words get kinds, and four words move to the retired family.

## Spec

Chapter 01, *Reserved words* and *Retired spellings*; the words come from:

- chapter 08 and 05 (*The Fact words*, ADR 0052): `RECORD` is the Agent Statement and `RECORDED` the Trigger kind word. `LEARN` and `LEARNED` are retired (`R08_09-retired-learn`, `R05_14-retired-learned`) and stay reserved;
- chapter 14 (*Retiring the `SHIFTS` Label*, ADR 0053): `SHIFTS` is retired (`R14_13-retired-shifts-label`) and stays reserved;
- chapter 14 (*`SUITS` with a bound*, ADR 0055): `ABOVE` and `BELOW` are clause words after a Propensity in `SUITS`;
- chapter 13 (*The retired `TIES`*, ADR 0056; added by *The transpiler hand-off* of `.scratch/priority-recency/`): `TIES` is retired (`R13_13-retired-ties`: delete it, or write `OVER`) and stays reserved. `PARENT` keeps its kind: it is retired only inside `PRECEDENCE` (`R13_14-retired-parent-relation`, ADR 0057) and still written in `WHEN EXITED, BY PARENT:` (chapter 20).

`FORGET` and `FORGOTTEN` are unchanged, and `ALL` already has a kind (`FORGET ALL` reuses it). Context still never decides whether a word is a keyword (chapter 23).

## Rust

No new concept: practice of ch 6.1–6.2 on the enum and `match` of ticket 16.

## Test first

- Unit tests: `RECORD`, `RECORDED`, `ABOVE` and `BELOW` get kinds of their own; `LEARN`, `LEARNED`, `SHIFTS` and `TIES` still get theirs, not `Name`.
- The count test grows from 122 to 126 words, checked again against chapter 01's list (`TIES` was already counted, so moving it changes no count).

## Done when

The tests pass; the variants sit in chapter 01's families and order (`RecordKw` among the Agent Statements, `RecordedKw` among the Trigger kind words, `AboveKw` and `BelowKw` after `AtKw`, and `LearnKw`, `LearnedKw`, `ShiftsKw` and `TiesKw` among the retired keywords); the retired variants' docs name their replacement, as `PercentKw`'s does; `ParentKw`'s doc says where it is still written (`EXITED, BY PARENT`, chapter 20) and where it is retired (`PRECEDENCE`, chapter 13); the four checks are clean.

## Not here

- The retired-word errors themselves (`R08_09`, `R05_14`, `R14_13`, `R13_13`, `R13_14`): the parser reports them (M4, M6).
- The `%` token: ticket 19, with the operators.
- `FORGET ALL`, `SUITS p ABOVE n`, a sign in `SUITS` (`R14_14-comparison-in-suits`), `%` placement (`R15_17-misplaced-percent-sign`) and `R04_09-unary-plus`: parser and checks (M4, M6).
- Emitting `p(above(n))` / `p(below(n))` in `temper([…])` and the decimal for `n%`: emit (M7).

## Resolution

Done on 2026-12-04, by Claude at the user's request: an update to ticket 16's code, with no new concept. `SyntaxKind`, `word_kind` and the count test in `transpiler/crates/regia-cli/src/lexer.rs`; the four checks are clean.

- **Four new kinds**, in chapter 01's families: `RecordedKw` takes `LearnedKw`'s place first among the Trigger kind words, `AboveKw` and `BelowKw` follow `AtKw` among the clause words, and `RecordKw` takes `LearnKw`'s place after `DoKw` among the Agent Statements.
- **Four moved to the retired family**, in chapter 01's order: `LearnedKw` after `EventKw`, `LearnKw` after `ChangeKw`, and `ShiftsKw` and `TiesKw` after `PercentKw`. Their docs name the replacement, as `PercentKw`'s does; `TiesKw`'s says "delete it, or write `OVER`".
- **`ParentKw`** stays a structure word; its doc says it is written in `EXITED, BY PARENT` (chapter 20) and retired in `PRECEDENCE` (chapter 13).
- **Tests**: `amended_words_are_keywords` and `newly_retired_words_are_keywords` (red first: the four variants didn't exist), and the count array grows to `[&str; 126]`. A script checked the enum, the `match` arms and the array against chapter 01's list, word for word and in order.
- Also rewrapped `word_kind`'s doc, which went past column 80.
