# Plot relations and Playbook relations

Type: grilling
Status: closed
Assignee: claude
Blocked by: 01-the-recency-default

## Question

How a Plot's Staging-table relations (Subplots and `SELF`) and its Playbook-table relations work together, and whether that should change. The user asked to revise it.

What holds today (chapters 13, 32; ADR 0008): two candidates are compared at the first Plot where their paths split. Between branches, the Staging table decides. Inside `SELF`, the Playbook table decides. A Plot can't name a Subplot's Playbooks (`R13_03`), so the two kinds of relation never meet on the same pair.

To settle:

- **The one real interaction.** RoyalBanquet gives `Duelling` itself and writes `NobleSocializing OVER Duelling`, and its Subplot HonorDuel also gives `Duelling` (default: HonorDuel over `SELF`). The HonorDuel Giving wins, so RoyalBanquet's written relation silently has no effect. Allow it, warn, or rule it out?
- **Should the hierarchy stay strict?** Should a Plot be able to order its own Playbooks against a Subplot's block on one item (`NobleSocializing OVER HonorDuel ON insult_heard`), or reach a Subplot's Playbooks? ADR 0008 rejected the latter. Did anything change?
- Whatever the user finds awkward in the current scheme: ask first, before proposing.
- How each option fits the leaf-per-Giving walk from *The recency default*.

**From *The recency default*:** chapter 13 now relies on a Subplot always being ordered against `SELF` (by a relation or the default), so that a Giving's age is never compared with a Staging's. Any option that lets a Plot order one of its own Playbooks against a Subplot on some items, leaving others unordered, must say how those two ages compare. The rule is now candidate-wise (keep what nothing ranks above, then the Selection function, then the most recent), not a walk.

When it closes: chapters 13, 32 as needed, and an ADR if the hierarchy changes.

## Resolution

Grilled with the user, 2026-12-03. The user found two things awkward: `SELF` is all-or-nothing, and `PARENT` breaks modularity, since a writer has to read two files to see how a Plot and its Subplot fit. The two layers themselves were fine, but "why is X over Y" was hard to follow without knowing which Plot decided. All four recommendations were accepted:

1. **One set of members per Plot**: the Playbooks it gives out, its direct Subplots and its Director's `DURING` Blocks. Any two may share a relation (`NobleSocializing OVER HonorDuel ON insult_heard`). `SELF` is shorthand for each own member. A Subplot's Playbooks are still never named. Defaults are per pair (each Subplot over each own Playbook) and give way as in ADR 0032. Kept defaults chain, and that surprise is accepted and shown by the report. A Subplot is still always ordered against each own Playbook, so a Giving's age and a Staging's are never compared. A Director's Plans compete only with each other, so a `DURING` Block against a Playbook or a Subplot is `R13_06`.
2. **`PARENT` retired in `PRECEDENCE`**: only the Plot that starts a Subplot orders it. New `R13_14-retired-parent-relation` (no other check). `R13_11` retired, `R13_03` loses its `PARENT` part, and a cycle never spans two Plots. `PARENT` stays a keyword for `EXITED, BY PARENT`.
3. **A Playbook given by both a Plot and its Subplot**: allowed, no Diagnostic. The report shows both places, and `X OVER Subplot` is the fix.
4. **The report names the deciding Plot**: each line gives "given by P; Q: relation". The Trace's `in` is unchanged.

Edited: chapter 13 (*Who orders what*, *Defaults*, `PRECEDENCE`, checks, report example, rank-key note), chapter 01 (*Retired spellings*, reserved words), chapter 32 (one table per Plot, Rank `Prefix ++ [pb(P, AboveP)]`, the `st`-vs-`pb` comparison), chapter 31 (start step), `GLOSSARY.md` (*Precedence*), new ADR `docs/adr/0057-a-plot-orders-its-playbooks-and-subplots-together.md`. New cases: `docs/spec/cases/13-plan-selection/parent-relation-is-retired.regia`, `playbook-over-subplot.regia`. The guide, the showcase (HonorDuel's `PARENT OVER SELF ON scandal`) and the transpiler hand-off have notes added in their tickets.
