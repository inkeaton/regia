# Map: Regia 1.5 syntax amendments

Label: wayfinder:map

## Destination

Five syntax changes, each decided and carried into `docs/spec/` (chapters, Conformance cases, chapter 01's *Reserved words* and *Retired spellings*, error codes), `GLOSSARY.md` and any ADRs. Then the guide, the showcase, `.scratch/implementation/vesna-pro-for-regia.md` and the transpiler map are brought in line. The five changes are: new words for `LEARN`/`LEARNED` (and maybe `FORGET`), a Statement that forgets every matching Fact, `SUITS` with a bound (`SUITS bravery < 0.5`), the retirement of the `SHIFTS` Label, and percentages as an alternative spelling of Propensity values (`SHIFT bravery BY 10%`, added 2026-12-03), on the premise that every Propensity, Traits included, lies in [-1, 1]. A ticket closes when its edits are made, not when the answer is agreed.

Charted with the user on 2026-12-03.

## Notes

- **Execution is in the map.** Unlike a plain wayfinder map, each decision ticket also edits the spec, glossary and ADRs; the last two tickets carry the changes into the derived docs and the transpiler track.
- **Scope rule** (as in the syntax review, `.scratch/syntax-review/map.md`): the 1.5 spec and the Jason Target chapters (28–40). A 2.0-only construct that shares a renamed word gets the matching spelling. The primer stays frozen, branch `1.0` is untouched, and old ADRs aren't edited: a new ADR supersedes them (for example 0033 for `SUITS`).
- **Retired words** follow the *Retired spellings* rule (chapter 01; ticket *Retired spellings and their codes*): reserved forever, with a per-chapter error code that names the new spelling. For `LEARN`/`LEARNED` this also keeps the words free for a future neurosymbolic meaning (subsymbolic learning); the error says only "retired: write X".
- **Why `LEARN` goes:** if Agents later gain neurosymbolic capabilities, "learn" is the word for what they learn subsymbolically, so it is reserved for that.
- **The test for one meaning** and the other principles of *The principles of the 1.5 syntax* (`.scratch/syntax-review/issues/01-principles.md`, ADR 0041) apply to every new word.
- **Transpiler code is the user's to write** (tutor rules, `CLAUDE.local.md`). This map never edits `transpiler/`: it hands off a ticket to `.scratch/transpiler/`.
- **Facts found while charting:**
  - `FORGET f` already maps to `.abolish(f)` (chapter 39). Jason's `Agent.abolish` (`references/jason-main/jason-interpreter/.../asSemantics/Agent.java:1129`) removes every non-rule belief that unifies with the pattern, calling `delBel` on each, so a pattern fires one `-f` (one `FORGOTTEN`) per removed Fact.
  - VEsNA-Pro's `Temper.computeWeight` (`references/vesna-pro-main/src/agt/vesna/Temper.java:89`) scores a candidate as Σ |agent − plan| under `most_similar`, and reads only `temper([p(v), …])` with a numeric `v`.
  - Removing `SHIFTS` removes `effects` from what `RegiaAgent.selectOption` applies; `Temper.shift` remains for `SHIFT` (bridge change 3).
- **Memories to weigh:** *Language vs game design*, *Jason first*, *Regia is generated too*.
- Tickets: `.scratch/syntax-amendments/issues/NN-<slug>.md`, with `Type:`, `Status:`, `Assignee:` and `Blocked by:` lines. The frontier is the open, unblocked, unclaimed tickets, lowest number first.
- Skills: `grilling` and `domain-modeling` for every grilling ticket; `docs/standards/docs.md` for the guide and showcase.

## Decisions so far

<!-- one line per resolved ticket: [title](issues/NN-slug.md): gist -->

- [The Fact words](issues/01-the-fact-words.md): `RECORD f` / `RECORDED`, and `FORGET`/`FORGOTTEN` stay. `LEARN`/`LEARNED` are retired (`R08_09`, `R05_14`), ADR 0052.
- [Forgetting every match](issues/02-forgetting-every-match.md): `FORGET ALL wager(?who, ?)` removes every match, one `FORGOTTEN` each. New `R08_10` (unfilled named Placeholder) and `R08_11` (no blank). `FOR EACH … FORGET` stays valid.
- [Retiring the `SHIFTS` Label](issues/03-retiring-shifts.md): only `SHIFT` changes a Mood; `SHIFTS` is `R14_13-retired-shifts-label`, rewritten as a first-Statement `SHIFT` in each Plan. No `effects` on Jason. ADR 0053.
- [One range for every Propensity](issues/08-one-range.md): every Propensity, Traits included, is a two-sided scale over [-1, 1], neutral at 0. VEsNA-Pro's `Temper` patched (bridge change 5); old Trait values change meaning silently. ADR 0054.
- [Percentages for Propensity values](issues/07-percentages.md): `n%` is n/100, only after a `SUITS` value, a `SHIFT` amount (after the whole amount) or an Instancing value or `RANDOM` bound; Jason and the Trace get decimals. `R15_17` widened, new `R04_09-unary-plus`. No ADR.
- [`SUITS` with a bound](issues/04-suits-with-a-bound.md): `SUITS p ABOVE n` / `BELOW n` score (distance to the range), never filter; signs are `R14_14-comparison-in-suits`; one form per Propensity; ASL `p(below(n))` with VEsNA-Pro bridge change 6. ADR 0055.
- [The guide and showcase, after the changes](issues/05-guide-and-showcase.md): showcase and guide carry all five changes; `duelling` gains `ABOVE 0.4`/`BELOW -0.8`, `noble_socializing` one `-20%`; Traits converted by 2t − 1; no reference Build exists yet.
- [The transpiler hand-off](issues/06-transpiler-hand-off.md): new M1 ticket *Scan: the amended reserved words* (36, before the token dump); `%` already in ticket 19, amended; parser, checks and emit noted in the transpiler map's fog; tickets 12, 13, 28 amended. Map complete.

## Not yet specified

- Nothing left. The `TIES`/Trace patch closed with *`SUITS` with a bound*, and the Visual Editor's wording with *The guide and showcase, after the changes*.

## Out of scope

- **Writing the lexer changes** in `transpiler/`: the user writes them on the transpiler track, from the ticket that *The transpiler hand-off* creates.
- **Neurosymbolic learning itself**: this map only frees the words.
- **The primer and the 1.0 branch**: frozen.
- **`DROP ALL`** and other `ALL` forms of Basic Actions: only `FORGET` takes `ALL` (*Forgetting every match*). The map's changes don't include them.
- **A style linter** (suggestions such as `FOR EACH … FORGET` → `FORGET ALL`): a clippy-like tool, post-2.0 (*Forgetting every match*).
