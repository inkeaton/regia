# An unordered competition goes to the most recent

When several Playbooks on one Agent could react to the same Trigger and no relation orders them, something still has to choose. ADR 0008 chose **name order**: the alphabetically first Playbook or Plot, with a warning (`R13_05-competition-ordered-by-name`). The choice was arbitrary, a rename could change behaviour, and the warning fired for pairs the writer had no reason to order. The Selection function only chose where a Plot wrote `TIES`.

We decided that where the relations leave a choice, **Propensities and then recency decide**. Of the candidates that no other candidate ranks above, the Selection function chooses if any of them carries `SUITS`, with the unlabelled ones neutral. Otherwise, or among candidates that fit equally, **the most recent wins**: the Playbook the Agent received most recently, and between Plots the Staging its parent started most recently. Name order leaves the language, and `R13_05` is retired with no warning in its place. An unordered competition is a line of the conflict report.

Recency is decided among the candidates, not over a whole table, so it never forms a cycle with the relations and never re-ranks Givings that aren't competing. A Giving's age is the order the Agent received it in, and giving a Playbook again makes it the most recent. Givings made together count in text order, the last one most recent. A newcomer to a Role receives its standing Givings in the order they were made. Each Giving is its own place in the order, which replaces "a Playbook given twice ranks at its best position".

## Considered options

- **Keep name order** (ADR 0008): it names a winner statically and is reproducible, but the winner follows spelling, not anything the writer did, and the warning asks for relations between pairs that may never meet.
- **An error for unordered competition**: the Transpiler knows which Playbooks an Agent can hold, not which are given at the same time, so it would demand relations for pairs that never meet (ADR 0008).
- **A random pick**: makes runs irreproducible. Variety is written with `RANDOMLY`.
- **File, include or load order**: as invisible as name order, and changes when files are reorganised.
- **Recency without the Selection function**, keeping `TIES` as the only way to bring Propensities in: a writer who labels a Playbook's Plans with `SUITS` would see the Labels ignored against every rival the Plot didn't tie.

The objection to numeric priority in ADR 0008 was that writers working apart guess numbers that only mean something next to each other. A `SUITS` fit doesn't have this problem: it is scored against the Agent's own Propensities, which share one scale from -1 to 1 (ADR 0054). So fits written for different Playbooks can be compared, and the Plot can still override them with `OVER`.

## Retiring `TIES`

With unordered candidates pooled into the Selection function whenever one of them carries `SUITS`, `A TIES B` says nothing that leaving it out doesn't: the two Playbooks were already unordered, and `TIES` between Playbooks ordered by `OVER` was an error. So `TIES` is a retired spelling. Writing it is `R13_13-retired-ties`, whose hint says to delete the relation or write `OVER`, and the word stays reserved. A retired `TIES` gets no other check, as with the retired `SHIFTS` Label. `R13_02-misused-ties` and `R13_08-ties-without-suits` are retired with it, and `TIES` between Plots leaves *Not in 2.0*, since unordered sibling Subplots already pool.

Keeping `TIES` as a harmless synonym was considered: it would be a second way to write nothing, and its old meaning (a Selection only where the Plot asked for one) would mislead readers of older Programs.

## Consequences

- The order never depends on names, file order, include order or load order. Where the relations leave a choice, it depends on the Agent's Propensities and on what the Agent was given, and when.
- Recency is runtime behaviour. The Transpiler can't say statically which of two unordered Playbooks wins, and the conflict report says "most recent wins" instead of naming one.
- Givings made together have an order: in a setup, a Phase's Playbooks are more recent than the Plot's, and an Agent in two Roles holds the later-declared Role's Playbooks as the more recent. The guide calls this out.
- A `SUITS` Label in one Playbook brings its unordered rivals in other Playbooks into the Selection, as neutral candidates.
- Supersedes ADR 0008's name-order consequence and its "Mood decides only among Mood alternatives and Playbooks declared `TIES`". Supersedes ADR 0033's `TIES`-pool wording: the competition of an unlabelled candidate is now its Playbook's Suits alternatives or the unordered candidates it competes with. Neither ADR is edited.
- Decided in the tickets *The recency default* (`.scratch/priority-recency/issues/01-the-recency-default.md`) and *Retiring `TIES`* (`.scratch/priority-recency/issues/02-retiring-ties.md`).
