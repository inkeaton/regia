# Precedence in Jason

How the Jason Target enforces precedence (chapter 13). It covers how a Plot's `PRECEDENCE` relations become tables, the shape of a Giving's `Rank`, how a Subplot learns its place under its parent, the annotation on every Playbook plan, and the steps `selectOption` follows in Agents and Directors. Decided in the ticket *Precedence encoding in ASL* (`.scratch/regia-2/issues/38-precedence-encoding.md`). Its tables, leaves and steps replaced the levels, the name order and the `TIES` pools in the ticket *Recency in Jason* (`.scratch/priority-recency/issues/03-recency-in-jason.md`), which also checked Jason's message and event order (`jason-main/jason-interpreter/…/asSemantics/Agent.java`). The two tables per Plot (Stagings, then Playbooks) became one in the ticket *Plot relations and Playbook relations* (`.scratch/priority-recency/issues/05-plot-and-playbook-relations.md`), and the Rank lost its `st(self, …)` step. It builds on chapter 28's layout, chapter 29's Giving record, chapter 30's Directors and chapter 31's Stagings, and fills in the *ASL mapping notes* of chapter 13. It was checked against the latest VEsNA-Pro source (`vesna-pro-main/src/agt/vesna/VesnaAgent.java`, `Temper.java`, `TemperSelectable.java`).

## Tables: the relations are worked out at compile time

At runtime the Infrastructure only looks members up in lists. The Transpiler turns each Plot's relations into **tables**, each saying, for every member, which members rank above it.

Each Plot gets one table, ranking its **members** (chapter 13, *Who orders what*): the Playbooks it gives out and its direct Subplots (by Plot name). `SELF` in a relation stands for each of the Plot's own Playbooks. A Director's own Plans get a second, smaller table (*Directors*, below).

Each table is worked out **once for every Trigger item** named in an `ON` relation of that table, and once for every other item:

1. Collect the relations that apply to the item: those without `ON`, plus those `ON` that item. A cycle among them is `R13_01-precedence-cycle`.
2. Add the defaults of chapter 13, each Subplot over each of the Plot's own Playbooks, one pair at a time, each only if the relations already placed don't put that Playbook above that Subplot, directly or through a chain. A default left out is a line of the conflict report. Defaults never close a cycle: each one only adds an edge between two members not yet ordered the other way.
3. **Chain them**: for each member, the set of members above it through any chain of relations, members that give no candidate included. With `A OVER M` and `M OVER C`, C's set is `[a, m]`.

Nothing is sorted, and nothing breaks a free choice here: two members neither of which is in the other's set are **unordered**, and the choice between their candidates is made at runtime, by Propensities and recency (chapter 13, *Order*). With `C OVER A` and B unordered against both, A's set is `[c]` and B's and C's are empty.

The **conflict report** (chapter 13) prints what these same tables say, so what the report shows and what runs can't disagree.

A Plot started from several parents has a place in each parent's table, worked out with each parent's relations. Nothing is shared between them.

**How big it gets.** A member's set is at most the table's other members, and each `ON` item adds one more set for the members it changes. The sets travel inside the Ranks (below), so no Agent's files hold any table, and nothing about the tables is kept in Java (chapter 28).

## The Rank of a Giving

A Giving's `Rank` (the `Rank` of `regia_given`, chapter 29, and of `regia_standing`, chapter 30) is its **place in the tree**: a path of steps from the Root Plot down, one per table it passes through:

```
Rank = Prefix ++ [pb(P, AboveP)]
```

for a Giving of Playbook P by Staging G, where `Prefix` is G's own place in the tree (*The prefix*, below) and `AboveP` is what ranks above P in G's table, Subplots included.

The steps are:

- `st(Subplot, Start, Above)`: a Staging's place in its parent's table. `Subplot` is its Plot name, and `Start` the Staging's start number, from its parent (*The prefix*).
- `pb(Playbook, Above)`: the last step, the Playbook's place in the table of the Plot that gave it. The Giving's age isn't in the Rank: it is the `Seq` the Agent gave the Giving when it arrived (chapter 29).

`Above` is a list of members, or `on(Default, [Item-List, …])` where the table has `ON` relations: `Default` for every item, except `List` for the listed items.

```
[st(honorDuel, 3, [keeping_watch]), pb(duelling, on([rematch], [when(insult_heard)-[rematch, brawling]]))]
```

reads: HonorDuel, the third Staging its parent started, below its parent's `Keeping_watch`; then `Duelling`, in HonorDuel's table, below HonorDuel's Subplot Rematch (by the default), and also below `Brawling` on `insult_heard`.

### Leaves

Each Giving the Agent holds is one **leaf**: its `Rank`, with its `Seq` as the age of the last step. A closing Playbook's leaves are the Givings in its snapshot (chapter 29, *The closing*), with the ages they had.

Two leaves are compared **for one item**, the one the competing plans react to, at their **first different step**. Every path starts at the Root and goes down through the same tables, so the two steps there come from the same table: two Subplots, a Subplot and a Playbook, or two Playbooks of one Plot. Two steps are the same when they name the same member with the same number: start number at an `st` step, `Seq` at a `pb` step. So two Stagings of one Subplot differ at their own step, and two Givings of one Playbook by one Staging differ at the last step.

- **Ranks above.** Leaf X ranks above leaf Y when X's member is in the `Above` of Y's step, for the item. This is chapter 13's precedence, chained, a Subplot counting together with everything it starts.
- **More recent.** Of two leaves neither of which ranks above the other, the one with the larger number at that step is more recent: the start number at an `st` step, the `Seq` at a `pb` step. An `st` step and a `pb` step are never compared by age: a Subplot is always ordered against each of its parent's own Playbooks (chapter 13), so one of them ranks above the other. Two leaves of one Playbook from one Staging differ only in `Seq`.

Both are worked out for the leaves at hand, never over a whole table, so recency can't form a cycle with the relations and never re-ranks earlier Givings.

### The prefix

- The Root Director's file holds the initial belief `regia_rank_prefix([])`.
- When a parent starts a Subplot, it takes the next number `N` of its `regia_start_seq` and sends the child its prefix: `regia_start(Cast, Prefix, Args)` (chapter 31), where `Prefix` is the parent's own prefix plus one step, `st(Child, N, Above)`, with `Above` what ranks above the child Plot in the parent's table, the parent's own Playbooks included. The child stores it as `regia_rank_prefix(Prefix)`.
- Every `ASSIGN`, Role setup `ASSIGN` and standing Giving of a Plot appends the same constant step for its Playbook, `[pb(P, AboveP)]`, generated inline. The Director builds the Rank with `.concat(Prefix, Suffix, Rank)`.
- Two Stagings of one Plot under one parent get different start numbers, so they are siblings like any other two (chapter 13). A Plot started from two parents gets a different prefix in each Staging, so its Givings carry different Ranks. Which leaf wins is decided per item at selection time (below). Nothing about the second parent is worked out ahead of time.

### A Playbook given several times

The Agent keeps every `regia_given` belief (chapter 29) and **never stores a merged Rank**. Each Giving is its own leaf, read through `regia_holds`. A Playbook given by two Plots competes from both places, and the best leaf counts (chapter 13, *Each Giving is its own place*); a Playbook given several times by one Staging has leaves that differ only in `Seq`, so its newest Giving is the one that counts. Since `ON` relations make steps item-dependent, the best leaf for one item may not be the best for another.

## The plan annotation

Every plan compiled from a Playbook's Trigger Block carries one annotation in its label:

```
@regia_plan__nobleSocializing__5[regia_rank(nobleSocializing, when(insult_heard), 0), temper([sympathy(-0.5)])]
```

`regia_rank(Playbook, Item, Pos)` is the **fixed part** of the rank:

| Argument | Holds |
| --- | --- |
| `Playbook` | the Playbook's Jason name |
| `Item` | the plan's Trigger item, as written in `ON`: `when(e)`, `recorded(f)`, `forgotten(f)`, `to(g)`, `reached(g)`, `dropped(g)`, `failed(g)`, `ended(g)` (Jason names; the ending Items are chapter 40's). A Quota Trigger on `e` is `when(e)` |
| `Pos` | the Trigger Block's place among the Playbook's Trigger Blocks with the same Trigger, from 0 in text order |

- **Suits alternatives share one `Pos`**, so they all reach temper selection (chapter 13).
- **`GIVEN` siblings share their Trigger Block's `Pos`**. They already exclude each other through negated Contexts (chapter 06).
- Writing the item out means the Java never has to know how each Trigger kind is lowered to ASL.
- It replaces chapter 13's `playbook(Name)` annotation, which is retired. `regia.stop_playbook` (chapter 29) finds a Playbook's plans by `regia_rank`'s first argument.
- `temper` (chapter 14) is emitted next to it unchanged, for a labelled Trigger Block only. An unlabelled candidate gets no `temper` annotation: its neutral `temper` depends on which candidates it meets, which is known only at runtime (*`selectOption` in Agents*, step 5).

## `selectOption` in Agents

The `regia-jason` Agents' class overrides `selectOption(options)`. Jason passes it only **applicable** options: the `regia_given` guard (chapter 29) has already removed the plans of Playbooks the Agent doesn't hold, apart from a closing Playbook's ending plans, and a Trigger Block whose `GIVEN`s all fail isn't there, which is chapter 13's fall-through.

0. **A catch-all last.** An option annotated `regia_unheard` (chapters 30 and 39) or `regia_noop` (an ending nobody listens to, chapter 40) is chosen only when it is the only option. Otherwise it is left out before the steps below.
1. **Infrastructure first.** If no option carries `regia_rank`, call `super.selectOption(options)` unchanged. Infrastructure triggers all start with `regia_`, which designer names can't (chapter 28), so an Infrastructure plan never competes with a Playbook plan.
2. **First in the text, per Playbook.** Among the options of one Playbook, keep only those with the lowest `Pos`. This is chapter 13's "first in the text wins". Suits alternatives share a `Pos`, so they all stay.
3. **Keep what nothing ranks above.** Each option has one leaf per `regia_holds` of its Playbook (*Leaves*, above), so a closing Playbook's ending plans rank by its snapshot. Keep the leaves that no other option's leaf ranks above for the option's `Item`, then the options that still have a leaf. An option with `regia_rank` but no `regia_holds` for its Playbook means the guard was bypassed: drop it and leave a Trace entry.
4. **Most recent first.** Sort the options that are left by their most recent remaining leaf, most recent first. Options of one Playbook share their leaves, so they keep their text order.
5. **Choose.** If any option carries `temper`, wrap each option in a `TemperSelectable` of `regia-jason`'s own, in this order, and call `Temper.select` (VEsNA-Pro's temper selection, through `VesnaAgent.getTemper()`). The wrapper's `getLabel()` returns the plan's label, and for an option without `temper` adds the **neutral `temper`**: every Propensity that a labelled option in the list names, at 0, a Mood keeping its `[mood]` tag (chapter 14). Temper selection takes the first of the options that fit equally under `most_similar`, which is the most recent. If no option carries `temper`, take the first, the most recent.
6. **Fits.** When step 5 used temper selection, compute each option's fit with `Temper.computeWeight` on the wrapper's label, for the winner's `fits`. A `SUITS` bound (`p(below(a))`, `p(above(b))`, chapter 14) is scored by the same call, once VEsNA-Pro is patched to read it. No Mood changes here: only `SHIFT` changes one (chapter 14, ADR 0053).
7. **Write the Trace.** Write the chosen plan's `plan` entry (chapter 35, *The `plan` entry*): its Block, from its label through the source map; its Placeholder values, from the option's unifier; and, when options were removed, `over` and `by`. `by` is the step that removed the last rival: `PRECEDENCE` at step 3 (`DEFAULT` when the loser was a default giving way, chapter 13), `SUITS` at step 5 with temper selection, with `fits`, and `RECENCY` at step 5 without it. This runs after step 1's `super` call too: what decides whether an entry is written is whether the chosen plan's label stands for a designer's Block in the source map, and a catch-all or Infrastructure plan doesn't. The entry and each rival in `over` also carry `in`, the Director of their most recent leaf (chapter 35).

Step 3 compares every pair of leaves. An event has only a handful, so nothing cleverer is needed.

**Why the neutral `temper` is built at runtime.** Which candidates an unlabelled one meets across Playbooks and Plots depends on what is given and which Stagings run, so the Transpiler can't know it. Naming every Propensity that any candidate for the item ever names would be wrong, not just larger: under `most_similar` the neutral candidate would pay |agent − 0| for Propensities no rival in the list names, and lose for no reason. The same runtime rule covers Suits alternatives inside one Playbook, so no neutral `temper` is emitted at all.

The chosen option is removed from Jason's original list, as Jason expects.

## Directors

A Director's competing plans all come from one Plot, and each plan has one fixed item. Its rank is therefore **resolved completely at compile time**:

```
@regia_plan__royalBanquet__7[regia_phase(feast), regia_rank(0, 0)]
```

`regia_rank(Level, Pos)`:

- `Level` is the plan's level in the Plot's Director table for the plan's item: by default a Phase's plans are 0 and `DURING PLOT`'s are 1, and `DURING PLOT OVER DURING feast ON assassin_spotted` swaps them for that item (chapter 13). Only one Phase is current at a time, so the table has two members: the Phases together, and `DURING PLOT`.
- `Pos` is the Trigger Block's place in its `DURING` Block among those with the same Trigger, as for Playbooks.

`regia.DirectorAgent.selectOption` leaves out a `regia_unheard` option first, as step 0 above does, then calls `super` if no option has `regia_rank`, else compares `[Level, Pos]` step by step and takes the first best. Whichever way it chose, it then writes the chosen plan's `plan` entry as step 7 above does, with `by: PRECEDENCE` (or `DEFAULT`) when a lower `Level` lost. There is no runtime part, no prefix, and no temper: Directors have no Propensities (chapter 20) and no Labels (chapter 14).

The **ranking helper** of the Agents' class (chapters 28 and 30) resolves a step's `Above` for an item and compares two leaves. The Director class compares its `[Level, Pos]` lists of numbers.

## Infrastructure state

Rows added to chapter 28's table:

| Concept | Held by | Functor and arguments |
| --- | --- | --- |
| The Staging's place in the tree | Director (the Root: initial belief; a Subplot: from `regia_start`) | `regia_rank_prefix(Path)` |
| The next Subplot's start number | Director (initial belief `regia_start_seq(0)`) | `regia_start_seq(N)` |

## Messages

Changed from chapter 31:

| Message | From → to | Meaning |
| --- | --- | --- |
| `achieve regia_start(Cast, Prefix, Args)` | parent → new child | start the Staging with this cast and these arguments, at this place in the tree; the last step of `Prefix` carries its start number |


## Trace entries

**Warnings**

- `T32_01-unguarded-ranked-option` A ranked option whose Playbook has no `regia_holds` (neither given nor closing), so its guard was bypassed: the option is dropped.

## Regia 1.5

All of this chapter is in 1.5 (ADR 0025).

Decided in the ticket *The Regia 1.5 cut* (`.scratch/regia-revision/issues/22-the-1-5-cut.md`).

## Not decided here

- The Trace entry for an option whose guard was bypassed: chapters 34 and 35.
- A plain-Jason agent class without VEsNA-Pro, where step 5 would always take the most recent: not in 2.0 (chapter 28).
