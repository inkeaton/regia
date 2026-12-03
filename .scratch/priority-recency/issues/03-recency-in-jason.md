# Recency in Jason

Type: grilling
Status: closed
Assignee: claude
Blocked by: 01-the-recency-default, 02-retiring-ties

## Question

How the Jason Target enforces the recency default. Start from the map's *implementation sketch* and confirm or change it, reading Jason and VEsNA-Pro source in `references/` first:

- **Compile time (chapter 32 *Levels*):** the topological sort with alphabetical free choice goes. What is emitted instead is the chained "is above" relation of each table, per item. In what shape (beliefs in the Agents' files, plan annotations), and how big does it get? Memories: *Java is plumbing only*, *Jason first*.
- **The Rank of a Giving:** the prefix becomes a path of (member, start number) steps. The `regia_start(Cast, Prefix, Args)` message and `regia_rank_prefix` change (chapters 31, 32). Where does a parent keep its start counter?
- **The age of a Giving:** a sequence number in `regia_given` (chapter 29), counted by the Agent as Givings arrive. Does Jason's message order from one Director keep statement order, so that "givings made together count in text order" holds without anything extra? Check `references/jason-main`.
- **A newcomer's standing Givings** replayed in the order they were made (chapters 29, 30, 19).
- **`selectOption` (chapter 32, steps 2–4):** the walk down from the Root, each Giving a leaf, the `Pos` step inside a Playbook unchanged, temper selection only for Suits alternatives, `regia_holds` and a closing Playbook's snapshot (do its Givings keep their ages?). The Director class doesn't change.
- **The bridge:** what `.scratch/implementation/vesna-pro-for-regia.md` loses or gains (the name sort before `VesnaAgent.selectOption`).

**From *The recency default*:** temper selection is no longer only for Suits alternatives. `selectOption` keeps the options that no other option ranks above. If any carries `temper`, it hands them all to temper selection sorted most recent first, so that `most_similar`'s first-on-a-tie is the most recent; otherwise it takes the most recent. A neutral alternative's `temper` must now cover the Propensities named by every candidate it may be unordered against, across Playbooks (chapter 14, line ~189, "one per pool"), so work out how that is known at compile time. Chapter 14's Jason lines (~189, ~195) and chapter 13's *ASL mapping notes* (already pointing here) to be updated.

When it closes: chapters 28–32, the bridge doc.

## Resolution

Grilled with the user, 2026-12-03. Every recommendation accepted.

- **Tables, not levels** (chapter 32): each Plot's Staging and Playbook tables say, per item, which members rank above each member, chained through every relation. Nothing is sorted. The sets travel inside the Rank's steps, generated inline by the Director, as `lv(…)` did: `st(Member, Start, Above)` for a Staging table, `pb(Playbook, Above)` for the last step; `Above` is a list, or `on(Default, [Item-List, …])`. No table in the Agents' files, nothing in Java.
- **Leaves**: each `regia_holds` is a leaf (its Rank, its `Seq`). Two leaves compare at their first different step: X ranks above Y if X's member is in Y's `Above` for the item; otherwise the larger start number, or `Seq`, is more recent.
- **The age**: `regia_given`, `regia_aside`, `regia_closing` and `regia_holds` gain a last argument `Seq`, from the per-Agent `regia_given_seq(N)`. An identical Giving arriving again only takes a new `Seq`. A restore takes a new `Seq`. A closing snapshot keeps the ages. Phase re-entry makes its setup newest (the fog item is closed as intended behaviour).
- **Start numbers**: the parent's `regia_start_seq(N)`; `regia_start(Cast, Prefix, Args)` keeps its form, its last step carrying the number.
- **Text order needs nothing extra**: one sender's messages arrive in order, and Jason's `selectMessage` and `selectEvent` are first in, first out (`Agent.java:609`, `:648`); VEsNA-Pro overrides neither. Recorded in chapter 29 and the bridge doc.
- **A joiner** gets the Plot's setups, then the current Phase's setups, the kind's lines and the standing Givings in the order the Staging made them, by `regia_standing_seq`: `regia_phase_seq(K)` taken at each Phase entry, `regia_lines_seq(L)` at the Root's setup lines. A repeated standing `ASSIGN` now takes a new `Seq`. The joiner fog item is closed.
- **`selectOption`**: 0 catch-all last, 1 Infrastructure, 2 lowest `Pos` per Playbook, 3 keep the leaves nothing ranks above, 4 most recent first, 5 `Temper.select` on `regia-jason`'s own `TemperSelectable` wrappers if any option has `temper`, else the first; 6 fits; 7 Trace, `by: RECENCY` without temper selection. Directors unchanged.
- **The neutral `temper` is built at runtime** by the wrapper, from the labelled options actually in the list. None is emitted, inside a Playbook either: a compile-time union over every possible rival would make the neutral candidate pay for Propensities no rival names.
- **Bridge**: no new VEsNA-Pro patch. It relies on `Temper.select` and `TemperSelectable` staying public, and on the default `selectMessage`/`selectEvent`.

Edited: chapters 13 (*ASL mapping notes*), 14 (*ASL mapping notes*: the neutral alternative, rule 3 of *Emitting as little as possible* removed, `selectOption`), 15 and 29 (the record's `Seq`), 19 (*Order* of joining), 28 (the agent class), 30 (`ENTER` step 5, `regia_begin` steps 4–5, the joiner's replay, the standing record), 31 (the start number, `Seq` in the record), 32 (rewritten: tables, steps, leaves, `selectOption`), 33 and 39 (record arity), 34 (`by: RECENCY`), 35 and 40 (step numbers); `.scratch/implementation/vesna-pro-for-regia.md`. No ADR: chapter 32 holds the reasons, and ADR 0056 already holds the trade-off. No glossary term: leaf and `Seq` are Target detail.

Left for later tickets: the rest of the `plan` entry and the conflict report (*The conflict report and the Trace*); the guide's Jason chapters 21–25, which still show the 6-argument record, levels and name order (*The guide and showcase*); the Transpiler's emitted steps (*The transpiler hand-off*).
