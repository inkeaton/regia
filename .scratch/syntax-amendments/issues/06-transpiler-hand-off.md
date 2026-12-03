# The transpiler hand-off

Type: task
Status: closed
Assignee: claude (session 2026-12-03, e)
Blocked by: 01-the-fact-words, 02-forgetting-every-match, 03-retiring-shifts, 04-suits-with-a-bound, 07-percentages, 08-one-range

## Question

Carry the four decisions into the transpiler track, without editing `transpiler/` (the user writes the code):

- A new ticket in `.scratch/transpiler/issues/`, cut small and sized for the user's current milestone: the lexer's renamed keywords (`LearnKw`, `LearnedKw` become `RECORD`/`RECORDED`; `FORGET`/`FORGOTTEN` stay), retired words still reserved with their errors (`LEARN` → `R08_09-retired-learn`, `LEARNED` → `R05_14-retired-learned`, `SHIFTS`), and any new tokens after `SUITS`. From *Percentages for Propensity values*: the lexer has no `%` token yet (only the retired `PERCENT` keyword, as of 2026-12-03), and the parser and checks need `%` after a Propensity value, the widened `R15_17`, and the new `R04_09-unary-plus`. From *`SUITS` with a bound*: the keywords `ABOVE` and `BELOW` after a Propensity in `SUITS`, `R14_14-comparison-in-suits` for a sign there, and the emitted `p(below(n))` / `p(above(n))` terms in `temper([…])`. Place it in `.scratch/transpiler/map.md`.
- Amend the existing tickets that quote the old words (12 *Sweep unsent cues*, 13 *Readable generated ASL*, 28 *Continuation lines*, and any found by a fresh search).
- Check `docs/spec/23-transpiler-architecture.md` and the transpiler's own docs for old wording.

Resolved when the ticket is written and the amendments are made.

## Resolution

Done on 2026-12-03. `transpiler/` was not touched.

- **New ticket** *Scan: the amended reserved words* (`.scratch/transpiler/issues/36-amended-reserved-words.md`), on M1, blocked by ticket 16 (closed); ticket 17 is now blocked by it, so it is the next on the frontier and the showcase dump of ticket 17 sees `RECORD`. It adds `RECORD`, `RECORDED`, `ABOVE`, `BELOW` and moves `LEARN`, `LEARNED`, `SHIFTS` to the retired family: 126 words, checked by diffing the lexer's test array against chapter 01 (the only differences were those four, besides the 1.0 words that aren't reserved). No new Rust concept.
- **`%` was already planned** in ticket 19 (*Placeholders, punctuation and operators*), contrary to the question's premise: it now cites chapter 04's *Percentages*, says a `%` is one token after a space too, leaves `R15_17` and `R04_09` to the parser, and tests `BY -12.5%`.
- **Parser, checks and emit** belong to milestones still in fog (M4, M6, M7), so they went into the transpiler map's *Not yet specified*, listing the words, codes and emitted terms; their Conformance cases already exist, and the M3 pending list will hold them.
- **Amended:** ticket 28 (`LEARNED` → `RECORDED` in chapter 01's example); closed tickets 12 and 13 got a dated note instead of a rewrite of their history; the M1 row of the transpiler map names ticket 36.
- **Checked clean:** chapter 23 (its "effects" in graph views are chapter 25's Body summary, which already says `RECORD`) and the transpiler's other docs. The only old words in code are in `lexer.rs`, which ticket 36 changes.
