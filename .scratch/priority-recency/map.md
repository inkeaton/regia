# Map: The most recent wins, and `TIES` retired

Label: wayfinder:map

## Destination

Two changes to Precedence, decided and carried into `docs/spec/` (chapters 01, 13, 14, 29–32, 34, 35 and the Conformance cases), `GLOSSARY.md` and a new ADR. Then the guide, the showcase, `.scratch/implementation/vesna-pro-for-regia.md` and the transpiler map are brought in line. The two changes are: (1) where the relations leave two candidates unordered, the **most recent wins**: the most recently given Playbook within a Plot, the most recently started Staging among siblings. This replaces name order. (2) `TIES` is retired. A ticket closes when its edits are made, not when the answer is agreed.

Charted with the user on 2026-12-03.

## Notes

- **Execution is in the map**, as in `.scratch/syntax-amendments/map.md`: each decision ticket also edits the spec, the glossary and the ADRs, and the last two tickets carry the changes into the derived docs and the transpiler track.
- **Scope rule:** the 1.5 spec and the Jason Target chapters (28–40). All of chapters 13 and 32 are in 1.5. The primer stays frozen, branch `1.0` is untouched, and old ADRs aren't edited: the new ADR supersedes the name-order and `TIES` parts of 0008 and 0033.
- **Transpiler code is the user's to write** (tutor rules, `CLAUDE.local.md`). This map never edits `transpiler/`. The lexer already has `TiesKw` (`transpiler/crates/regia-cli/src/lexer.rs`), which stays, because a retired keyword stays reserved.
- **Decided while charting** (grilled with the user, 2026-12-03). Each ticket writes down its share of these. They are not reopened:
  1. Where the relations (written relations and defaults, chained) leave a free choice, the most recent wins. **Name order leaves the language**, and `R13_05-competition-ordered-by-name` is retired.
  2. **Recency is decided among the candidates**, not over a whole table: keep the candidates that no other candidate ranks above (through the chained relations, including members with no candidate), then the most recent of those wins. This never forms a cycle and never re-ranks earlier Givings.
  3. A Giving's age is the order **the Agent received it** (one counter per Agent). A Staging's age is the order **its parent started it** (counted by the parent). Stagings of the same Plot are ordered by recency like any other siblings.
  4. A Playbook given several times by one Staging takes the age of its **newest** Giving, so giving it again refreshes it.
  5. **Givings made together count in text order, the last one newest** (several `ASSIGN`s in one Plan, a Phase's Role setup). This is a written rule, and the guide calls out the surprise.
  6. An Agent joining a Role receives its standing Givings **in the order they were made**, so it ranks them as the Role's other members do.
  7. Unchanged: first in the text inside a Playbook, a Phase over `DURING PLOT` in a Director, a Subplot over its parent.
  8. `TIES` is retired under *Retired spellings* (chapter 01): the word stays reserved and gets a permanent error. *Amended by The recency default:* the Selection function chooses among Suits alternatives inside a Playbook **and** among all the candidates the relations leave unordered, when any of them carries `SUITS` (unlabelled ones neutral). Recency breaks what it leaves tied.
  9. The conflict report stays. It shows what the relations decide, groups unordered candidates as "most recent wins", and marks candidates below an unordered full stop as "may be shadowed", with no Diagnostic. In the Trace, `by: NAME` becomes `by: RECENCY`.
  10. A new ADR, *An unordered competition goes to the most recent*.
- **The implementation sketch** (from charting, for *Recency in Jason* to confirm or change): the closure of each table's relations per item is emitted as data in the generated ASL, never cached in Java (memory *Java is plumbing only*). `regia_given` gains a sequence number. The prefix becomes a path of (member, start number) steps. `selectOption` keeps the candidates that no other candidate ranks above, hands them to temper selection, most recent first, if any carries `temper`, and otherwise takes the most recent. Each Giving is its own leaf, which replaces "a Playbook given twice keeps its best key". Directors don't change.
- **Memories to weigh:** *Language vs game design*, *Jason first*, *Java is plumbing only*, *Playbooks decide, Plots nudge*.
- Tickets: `.scratch/priority-recency/issues/NN-<slug>.md`, with `Type:`, `Status:`, `Assignee:` and `Blocked by:` lines. The frontier is the open, unblocked, unclaimed tickets, lowest number first.
- Skills: `grilling` and `domain-modeling` for every grilling ticket. `docs/standards/docs.md` for the guide and the showcase.

## Decisions so far

<!-- one line per resolved ticket: [title](issues/NN-slug.md): gist -->

- [The recency default](issues/01-the-recency-default.md): relations, then the Selection function if any unordered candidate has `SUITS`, then the most recent. Each Giving is its own place. `R13_05` retired. ADR 0056, glossary *Recency*.
- [Retiring `TIES`](issues/02-retiring-ties.md): `R13_13-retired-ties` (delete it, or `OVER`), gets no other check; `R13_02`, `R13_08` and `TIES` between Plots retired. ADR 0056 section.
- [Recency in Jason](issues/03-recency-in-jason.md): "above" sets per item carried in the Rank's steps; each Giving a leaf with a per-Agent `Seq`; parent start numbers; joiner replay in the Staging's order; neutral `temper` built at runtime. Chapter 32 rewritten.
- [The conflict report and the Trace](issues/04-the-report-and-the-trace.md): report by depth plus `unordered:` groups, "unreachable" vs "may be shadowed"; `plan` entries gain `in`, Subplot `STARTED` entries `parent` and `start`; `by: SUITS` means the Selection function, ties included.
- [Plot relations and Playbook relations](issues/05-plot-and-playbook-relations.md): a Plot orders its Playbooks, direct Subplots and `DURING` Blocks as one set (`SELF` = each own member, per-pair defaults); `PARENT` in `PRECEDENCE` retired (`R13_14`); report names the deciding Plot. One table per Plot in Jason. ADR 0057.
- [The guide and showcase, after the changes](issues/06-guide-and-showcase.md): `TIES` line deleted (both sides labelled); HonorDuel's `PARENT` relation moved to RoyalBanquet as `SELF OVER HonorDuel ON scandal`, keeping the knight's order; guide 16 and 23 rewritten, the rest swept; two stale spec lines (02, 23) fixed.
- [Behaviour cases for recency](issues/08-behaviour-cases-for-recency.md): ten behaviour cases in `13-plan-selection/` (one marked 2.0), each run both ways where it can. Recency is set up with link Cues and Director Plans, with no new script step. `over` is matched as a set (chapter 34). The `SUITS` cases rely only on fits that chapter 14 fixes.

- [The transpiler hand-off](issues/07-transpiler-hand-off.md): ticket 36 also retires `TiesKw`; parser, checks, emit and `explain` noted per milestone in the transpiler map's fog; runtime parts under its `regia-jason` out-of-scope line; chapter 23's "precedence ranks" reworded. Map complete.

## Not yet specified

Nothing left: every open question is a ticket.

## Out of scope

- **Writing the transpiler changes** in `transpiler/`: the user writes them on the transpiler track, from the ticket that *The transpiler hand-off* creates.
- **Several Playbooks reacting to one Trigger, pre-emption, layers, `TIES` between Plots**: still *Not in 2.0* (chapter 13).
- **The primer and the 1.0 branch**: frozen.
- **Showing "most recent wins" on the editor's graph**: editor UI, beyond the destination; nothing in chapters 24–25 depends on it now that the rename preview's "competitions that flip" is gone ([The conflict report and the Trace](issues/04-the-report-and-the-trace.md)).
