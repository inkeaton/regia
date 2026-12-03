# Facts are recorded; `LEARN` is reserved for learning

Since Regia 2.0's first drafts, an Agent added a Fact with `LEARN f` and a Plan heard it with `WHEN f LEARNED`. If Agents later gain neurosymbolic capabilities, "learn" is the word a reader expects for what they learn subsymbolically: a policy, a preference, a weight. Keeping it for adding one symbolic Fact would leave that meaning without its natural word, or give one keyword two senses, which the one-meaning test (ADR 0041) forbids.

We decided that the Fact Action is **`RECORD f`** and its Trigger kind word is **`RECORDED`**. `FORGET`/`FORGOTTEN` stay. `UPDATE f TO f2` keeps its meaning, now glossed "forget `f`, then record `f2`". `LEARN` and `LEARNED` become retired spellings: reserved for ever, with the errors `R08_09-retired-learn` and `R05_14-retired-learned`, whose hints say only "retired: write `RECORD f`" and "retired: write `RECORDED`". A Role setup, `CAST:` and Instancing's `KIND`/`AGENT` lines use `RECORD` unchanged (ADR 0046).

ADRs 0003, 0009, 0020, 0026, 0035, 0043, 0046 and 0050 write `LEARN` or `LEARNED`; they are not edited, and read with this rename.

## Considered options

- **`NOTE`/`NOTED`.** Reads well for a heard Fact, but "note" is an avoided synonym of Comment, and `NOTE invited` in a setup reads like an annotation.
- **`REMEMBER`/`REMEMBERED`.** Pairs with `FORGET`, but `REMEMBERED` reads as recalling something already known, and it claims a word that future memory features would want, the same reason `LEARN` goes.
- **`ADD`/`ADDED`.** Jason's own name ("belief addition"), but `ADD purse(10)` reads as arithmetic.
- **`STORE`/`STORED`.** Sounds like a database, and also suggests memory.
- **Renaming `FORGET` too** (`ERASE`, `DELETE`). Forgetting is cognitive as well, but a learning layer needs its word for gaining knowledge first, and can name its losing side later. A third rename would cost more than the slight mix of registers in `RECORD … FORGET`.

`RECORD` was chosen because the glossary already described the act that way ("a Plan records a Fact"), it says nothing about how the Fact arrived (the Agent's own Plan, a `TELL`, the game, a setup), and it reads well in a setup. Nothing in the language writes the Trace, so a reader has no logging Statement to confuse it with.

## Consequences

- Every Program and generator that wrote `LEARN` or `LEARNED` gets an error naming the new word; Regia is generated too, so the errors stay for ever (chapter 01).
- The Jason precedence Item for the kind is `recorded(f)` (chapter 32).
- `TOLD`, reserved as a future Fact kind word for every tell (chapter 07), is unaffected.
- Decided in the ticket *The Fact words* (`.scratch/syntax-amendments/issues/01-the-fact-words.md`).
