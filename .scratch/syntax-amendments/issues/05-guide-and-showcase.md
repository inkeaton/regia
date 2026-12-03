# The guide and showcase, after the changes

Type: task
Status: closed
Assignee: claude (session 2026-12-03, d)
Blocked by: 01-the-fact-words, 02-forgetting-every-match, 03-retiring-shifts, 04-suits-with-a-bound, 07-percentages, 08-one-range

## Question

Bring `docs/guide/` (the 1.5 reference for tool builders) and `docs/showcase/` (playbooks, plots, `banquet.regin`, README) in line with the four decisions: the new Fact words, the forget-every-match Statement in place of the `FOR EACH … FORGET` loops, `SHIFT` Statements in place of `SHIFTS` Labels, and at least one bounded `SUITS` where the showcase gains from it. Its reference Build (generated ASL) too, if it quotes the old forms. Check the prose against `GLOSSARY.md` and `docs/standards/docs.md`, and the Visual Editor chapters (24, 25) for old wording (map *Not yet specified*).

From *One range for every Propensity* (ADR 0054): convert every Trait value in the showcase by 2t − 1 (`banquet.regin`'s `bravery AT RANDOM(0.2, 0.8)` → `RANDOM(-0.6, 0.6)`, `0.9` → `0.8`, `0.8` → `0.6`; the `SUITS bravery` values in `noble_socializing` and `duelling`), so they match chapter 36's `.jcm` example, already converted. In the guide, the Trait range and the neutral 0.5 are stated in `03-vocabulary-and-files.md:55`, `08-randomness.md:266`, `16-precedence-and-labels.md:324`, `:354`, `:435`, `17-instancing.md:151`, `:154`, `:162` and `21-jason-the-build.md:327` (line numbers as of 2026-12-03).

From *Percentages for Propensity values*: the guide's chapters on numbers, labels, roles (`R15_17`'s wider rule) and Instancing gain the `%` spelling and `R04_09-unary-plus`. The showcase may keep decimals; use a percentage only where it reads better.

From *`SUITS` with a bound* (ADR 0055): the guide's labels chapter gains `ABOVE`/`BELOW`, the score-not-filter meaning, `R14_14-comparison-in-suits`, and the `below`/`above` terms in the Build chapter. A natural showcase use is `duelling` (flee `BELOW`, fight `ABOVE`).

Resolved when the edits are made; the resolution lists what changed.

## Resolution

Done on 2026-12-03 (AFK task).

**Showcase.**

- `RECORD`/`RECORDED` everywhere (`banquet.regin`, `scheming`, `dining`, `keeping_watch`, `noble_socializing`, `duelling`, `honor_duel`, `royal_banquet`); "learned"/"learns" in two comments became "recorded"/"records".
- `FORGET ALL stamina(?)` (`duelling` `WHEN REMOVED`) and `FORGET ALL wager(?who, ?)` (`honor_duel` `Spectator ?who LEFT`) replace the two `FOR EACH … FORGET` loops. `dining`'s loops stay: they do more than forget.
- The five `SHIFTS` became a first-Statement `SHIFT`: `dining` `FAILED`; `noble_socializing` laugh, scowl (inside its `GIVEN`) and gossip `GIVEN`; `duelling` walk-out, and `hit` (in both `GIVEN`s).
- Traits converted by 2t − 1: noble `bravery AT RANDOM(-0.6, 0.6)`, hothead `0.8`, knight `0.6`, `noble_socializing` `bravery AT 0.6`.
- Bounded `SUITS` in `duelling`: accept `SUITS bravery ABOVE 0.4`, walk out `SUITS bravery BELOW -0.8` (the old 0.7 and 0.1 converted). The line between them falls at -0.2.
- One percentage: `noble_socializing` `SHIFT sympathy BY -20%`.
- README coverage: new rows for ch 04 *Percentages*, ch 08 *Forgetting every match*, ch 14 *The retired `SHIFTS` Label*; ch 05, 07, 08, 13, 14, 21, 26 rows reworded.
- There is no reference Build (`jason/banquet/`) yet, so no ASL to change.

**Guide.**

- Fact words: every `LEARN`/`LEARNED`, and lowercase "learn" where it names the Action or Event (chapters 02–07, 09, 10, 12–14, 16–18, 22–24); "Learning and forgetting" is now *Recording and forgetting* (07); 19's stale case file name fixed; 23's Jason Item `recorded(f)`.
- Every showcase quote rewritten to match the files (checked by script: no guide `regia` block linked to a showcase file differs from it).
- 16 *Precedence and Labels*: intro table; *Propensities* (one two-sided range, neutral 0, percentages, ADR 0054); *Labels* rewritten for one Label, `ABOVE`/`BELOW`, score-not-filter, values and percentages, signs (`R14_14`), checks; *Suits alternatives* (the duel's bounds, neutral 0 as `AT 0`, ADR 0055); *Shifts* rewritten around the Statement (first Statement, in a `GIVEN`, `%` amounts, `R15_17`, `R04_09`, the retired `SHIFTS` and `R14_13`, ADR 0053); Trace example `BY SHIFT`.
- 05: new *Percentages* section, no leading `+` (`R04_09`), `R15_17` widened in two check lists. 11: `%` rule and `R15_17` hint. 17: one range, percentages and mixed bounds, `R21_07` wording, `R15_17` for `RANDOM(…)%`, `LIKE` table and `hot_knight` converted. 03, 08: range and neutral. 04, 06, 09: no Labels on a `GIVEN`, Picks no longer "mix with Labels". 07: new *Forgetting every match* section (`R08_10`, `R08_11`), `R08_01` hint. 06, 14: `FORGET ALL` in place of `FOR EACH` for forgetting.
- Jason chapters: 21 (`.jcm` and `regia_kind` values converted, neutral `bravery(0)`, `selectOption` changes no Mood); 22 (`regia.shift` in the gossip plan and a bullet on it, `FORGET ALL` row and bullet with the `.findall`); 23 (no `effects`, `bravery(0.6)`, the `below`/`above` terms, step 5 *Fits*); 25 (`mood` and `fact` writers). 18: `mood` entry only `BY SHIFT`.
- 02: `BY` exception and the one-line `hit` Plan; 20: the `HonorDuel` diagram node.

**Visual Editor chapters.** Spec 24 and 25 quote none of the old forms (25's Statement list `RECORD`/`FORGET`/`UPDATE` covers `FORGET ALL`); guide 20 had one diagram node, fixed.
