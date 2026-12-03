# The Fact words

Type: grilling
Status: closed
Assignee: claude (session 2026-12-03)
Blocked by:

## Question

Which words replace `LEARN` (Statement) and `LEARNED` (Trigger kind word), and do `FORGET`/`FORGOTTEN` change with them?

- Each Fact Action is worded like the Trigger kind it fires (chapter 08), so the choice is a pair: Statement and past-participle kind word. The kind word fires whatever caused the change: the Agent's own Statement, a `TELL`, a game report, a Role setup. It must read well in all of them (`WHEN at(?p) <WORD>`, `WHEN hates(?h) <WORD>, FROM ?teller`).
- Candidates to weigh: `NOTE`/`NOTED`, `REMEMBER`/`REMEMBERED` (pairs with `FORGET`, but suggests recall and may collide with future memory features), `RECORD`/`RECORDED`, `DISCOVER`/`DISCOVERED` (long; odd for a Fact the Agent asserts), and any others the grilling finds. Check each against the test for one meaning (ADR 0041), the reserved words, the GLOSSARY and the Visual Editor's wording.
- Whether `UPDATE f TO f2` still reads as "forget then <word>".
- How the Role setup reads (`ROLE Guest:` blocks list Facts with the Statement, ADR 0046).

When it closes: chapter 01 (*Reserved words*, *Retired spellings* with new codes such as `R08_NN-retired-learn`), 05, 08, 13, 16, 39, every other spec chapter and case that uses the words, `GLOSSARY.md`, and an ADR if one is warranted (*Not yet specified* on the map).

## Resolution

Grilled with the user on 2026-12-03.

- **`RECORD f` / `WHEN f RECORDED`** replace `LEARN`/`LEARNED`. The glossary already said "a Plan records a Fact", and the word works whatever the source (own Plan, `TELL`, game, setup). Rejected: `NOTE` (too close to Comment, reads as an annotation in a setup), `REMEMBER` (suggests recall, would take a future memory word), `ADD` (reads as arithmetic), `STORE` (sounds like a database).
- **`FORGET`/`FORGOTTEN` stay.** `UPDATE f TO f2` is now glossed "forget `f`, then record `f2`" and still fires `FORGOTTEN` then `RECORDED`.
- **Two retired codes**: `R08_09-retired-learn` (hint: retired: write `RECORD f`) and `R05_14-retired-learned` (hint: retired: write `RECORDED`). Both words are reserved. The hints say nothing about neurosymbolic plans.
- **Setups and Instancing** use `RECORD` unchanged. The gloss "the Agent comes to know `f`" (chapters 16, 21) is kept: it is still accurate and doesn't depend on the source.
- **ADR 0052** *Facts are recorded; `LEARN` is reserved for learning*. The older ADRs that quote `LEARN` aren't edited.
- **Prose**: lowercase "learn" was changed only where it names the Fact Action or its Event (chapters 05, 07, 08, 10, 11, 12, 20, 30, 34, and the glossary's Fact, Event, Trigger, Trigger kind and Basic Action entries). Plain-English "find out" uses were kept.

Edits made: every spec chapter and case that used the words (28 files, including the Jason Item `recorded(f)` in chapter 32 and the Graph view, chapter 25); chapter 01 *Reserved words* and *Retired spellings*; codes and provenance in chapters 05 and 08; new cases `cases/05-goals-and-triggers/retired-learned.regia` and `cases/08-basic-actions/retired-learn.regia`; `GLOSSARY.md`; `docs/adr/0052-facts-are-recorded-learn-is-reserved.md`. The guide, showcase and transpiler are left to *The guide and showcase, after the changes* and *The transpiler hand-off*.
