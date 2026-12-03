# Forgetting every match

Type: grilling
Status: closed
Assignee: claude (session 2026-12-03)
Blocked by: 01-the-fact-words

## Question

How does a Plan forget every Fact that matches a pattern, which today is written `FOR EACH wager(?who, ?stake): FORGET wager(?who, ?stake)` (showcase: `duelling.regia`, `dining.regia`, `honor_duel.regia`)?

- Spelling: `FORGET ALL hates(?)` (`ALL` keeps its Quota sense of "every", chapter 18), a blank in plain `FORGET` simply allowed, or another word. *The Fact words* kept `FORGET`/`FORGOTTEN`, and the Fact Action that adds is now `RECORD`/`RECORDED` (ADR 0052).
- Patterns: blanks (`?`) mixed with filled Placeholders (`wager(?who, ?)`); whether a fresh named Placeholder (`?stake`) is allowed and what it would mean; Expressions in the pattern.
- What fires: Jason's `.abolish` fires one `-f` per removed Fact (map *Notes*), so one `FORGOTTEN` each, matching `FOR EACH`. Confirm this is the meaning, and what the Trace writes.
- `R08_01-unfilled-action-argument` and its `FOR EACH` hint; whether a lone `FORGET` with a blank becomes this Statement or stays an error; game Facts (`R08_07`).
- Whether the `FOR EACH … FORGET` form should warn and suggest the new Statement.
- A Director's Plans: same Statement?

When it closes: chapters 01, 08, 26, 39, cases, `GLOSSARY.md`.

## Resolution

Grilled with the user on 2026-12-03.

- **`FORGET ALL f`** forgets every Fact that matches. `ALL` is already reserved and means "every" (Quotas, chapter 18), so no new word is needed. Rejected: `FORGET EVERY` (a new word), and a blank in plain `FORGET` (implicit: one `?` typed instead of `?x` would wipe every match).
- **Pattern**: `?` and `?_name` are allowed. This is the only place in a Body they are. Certainly-filled Placeholders, Values and Expressions are allowed too. A named Placeholder that isn't filled is an error, `R08_10-unfilled-placeholder-in-forget-all` (hint: `?`).
- **Meaning**: it removes each match whatever its source and fires one `FORGOTTEN` per removed Fact, in no specified order. The Trace writes one `fact` entry per Fact. No match does nothing and doesn't fail. Jason: one `.abolish` with fresh variables. `Agent.abolish` calls `delBel` for each match, so there is one `-f` each. A `.findall` before it gives the Trace its list.
- **Without a blank**: warning `R08_11-forget-all-without-blank` (hint: `FORGET f`).
- **`FORGET hates(?)`** stays an error under one code, `R08_01`, with the hint `FORGET ALL`. `R03_06` gives way to it in Basic Action arguments and doesn't apply inside a `FORGET ALL` pattern.
- **`FOR EACH … FORGET`** stays valid, with no warning: preferring the shorter form is a matter of style. A style linter is a post-2.0 idea (map, *Out of scope*).
- **Directors**: the same Statement on their own Facts. `R08_07` applies as for `FORGET`.
- **`FORGET` only**: `DROP` stays on `FOR EACH` (map, *Out of scope*).
- **No ADR**: the change adds to the language and is easy to reverse. Chapter 26's post-2.0 "`FORGET EVERY` shorthand" line now says it came forward.

Edits made: chapter 08 (table row, argument rule, new section *Forgetting every match*, `R08_01` hint, `R08_07`, new `R08_10` and `R08_11`, ASL notes, provenance); 26 (*Forgetting everything that matches*, *Not decided here*); 03 (`?` rule, `R03_06`); 01 (`ALL` in *Reserved words*); 20 (Director Statements table); 34 and 35 (`fact` entries); 39 (`FORGET ALL` mapping); `GLOSSARY.md` (*Basic Action*). New cases in `cases/08-basic-actions/`: `forget-all.regia`, `forget-all-unfilled-placeholder.regia`, `forget-all-without-blank.regia`, `blank-in-forget.regia`. The showcase's `honor_duel` and `duelling` loops are left to *The guide and showcase, after the changes*.
