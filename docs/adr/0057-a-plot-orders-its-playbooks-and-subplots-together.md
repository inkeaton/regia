# A Plot orders its Playbooks and Subplots together

ADR 0008 gave a Plot two separate orders: its direct Subplots against `SELF`, and its own Playbooks among themselves inside `SELF`. A Subplot could also place itself against the Plot that started it, as `PARENT`. This had two costs. `SELF` was all or nothing: a banquet couldn't say "`NobleSocializing` before the duel on `insult_heard`" without moving every one of its own Playbooks. And the order between a parent and a Subplot was written in two files, with a rule ("the parent wins") and a warning (`R13_11-overridden-subplot-relation`) for when they disagreed. A reader had to open both files to know which ran.

We decided that a Plot orders one set of **members**: the Playbooks it gives out, its direct Subplots and its Director's `DURING` Blocks. Any two members can share a relation, so `NobleSocializing OVER HonorDuel ON insult_heard` is legal. `SELF` stays, as shorthand for each of the Plot's own Playbooks and Director Plans. A Plot still never names a Subplot's Playbooks. The default becomes one per pair: each Subplot is over each of the Plot's own Playbooks, it gives way where it would close a cycle (ADR 0032), and the kept defaults chain like written relations.

A Subplot no longer orders itself against its parent. `PARENT` in a relation is a retired spelling, `R13_14-retired-parent-relation`, whose hint moves the relation to each parent. `R13_11` is retired, and a precedence cycle never spans two Plots.

## Considered options

- **Keep the two layers**: simple to draw, but the only fine-grained way to put one Playbook before a Subplot was to move all of `SELF`.
- **Let a Plot name a Subplot's Playbooks** (rejected in ADR 0008 too): the parent would depend on the Subplot's internals and break when they change.
- **Keep `PARENT`** so that a reusable Subplot can say "I yield to whoever starts me": convenient for the Subplot's author, but the order is then read in two places, and the parent's author, who is the only one who sees both sides, can be overruled or surprised. A Subplot meant to yield says so in its documentation, and each parent writes the relation.
- **Warn when a Plot gives a Playbook that one of its Subplots also gives**, since the Subplot's Giving beats the parent's relations about its own: it can be meant ("during the duel, the duel first"), and the Transpiler can't tell whether both Givings reach one Agent at once. The conflict report shows both places instead.

## Consequences

- Two candidates are compared in the one Plot where their places split, and why one beats the other is read in that Plot alone. Each line of the conflict report names that Plot next to the Plot that gives the Playbook.
- A Subplot is still always ordered against each of its parent's own Playbooks, by a relation or a default, so the age of a Giving is never compared with the age of a Staging (ADR 0056).
- A relation about one Playbook can reorder others through the defaults: with only `NobleSocializing OVER HonorDuel ON insult_heard`, the default `HonorDuel OVER Brawling` puts `NobleSocializing` above `Brawling` on that item. The conflict report shows the chain, and `Brawling OVER NobleSocializing` makes that default give way.
- In Jason, each Plot has one table instead of a Staging table and a Playbook table, and a Rank has one step per Plot (chapter 32).
- `PARENT` stays a keyword for `WHEN EXITED, BY PARENT` (chapter 20).
- Supersedes ADR 0008's "a Plot orders its Phases and its direct Subplots, each Subplot counting together with everything it starts" where it kept a Plot's Playbooks and Subplots apart, and its "a Subplot can only refer to the Plot that started it as `PARENT`". Supersedes ADR 0032's folding in of a Subplot's `PARENT` relations. Neither ADR is edited.
- Decided in the ticket *Plot relations and Playbook relations* (`.scratch/priority-recency/issues/05-plot-and-playbook-relations.md`).
