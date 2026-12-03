# The guide and showcase, after the changes

Type: task
Status: closed
Assignee: claude
Blocked by: 01-the-recency-default, 02-retiring-ties, 03-recency-in-jason, 04-the-report-and-the-trace, 05-plot-and-playbook-relations

## Question

Carry the decisions into `docs/guide/` (02, 08, 16, 21, 23, README at least, found by `grep -n "TIES\|name order"`) and `docs/showcase/`, following `docs/standards/docs.md`:

- Replace the `Dining TIES NobleSocializing ON insulted` example: with `OVER`, with Suits alternatives, or by letting recency decide, whichever reads best for the banquet.
- Teach "the most recent wins", including the surprise that the last `ASSIGN` in a Role setup is the newest.
- The conflict report and Trace examples from *The conflict report and the Trace*.
- Check that the showcase relies on no name-order outcome.

**From *Recency in Jason*:** the guide's Jason chapters (21–25, mostly 23) still show the 6-argument `regia_given`, `regia_aside`, `regia_closing` and `regia_holds`, levels with alphabetical free choice, `lv(…)` steps, the name sort before `VesnaAgent.selectOption`, the compile-time neutral `temper`, and the joiner's old replay order. Bring them in line with chapters 29–32.

**From *The conflict report and the Trace*:** the guide's report examples take chapter 13's new layout (depth numbers, `unordered:` lines, "may be shadowed"); its Trace examples gain ` IN <director>` on Agents' `plan` lines and ` BY <parent> #<start>` on Subplot `STARTED` lines (chapter 34); `BY SUITS` covers unordered candidates across Playbooks.

**From *Plot relations and Playbook relations*:** a Plot's relations order one set of members (its Playbooks, its direct Subplots, its `DURING` Blocks), `SELF` is shorthand for each own member, and `PARENT` in `PRECEDENCE` is retired (`R13_14-retired-parent-relation`). In the showcase, drop HonorDuel's `PARENT OVER SELF ON scandal` and write `Keeping_watch OVER HonorDuel ON scandal` (or `SELF OVER HonorDuel ON scandal`) in RoyalBanquet; check whether `Keeping_watch OVER NobleSocializing ON scandal` is then implied by the chain. The guide's chapters 12, 13, 16 and 23–24 lose `PARENT` relations, the Staging and Playbook tables (one table per Plot) and the `st(self, …)` step. The report's lines name the deciding Plot next to the giving one (chapter 13's example). Teach the one surprise: a relation about one Playbook can reorder others through the per-pair defaults.

## Resolution

Done by the agent, 2026-12-03 (task, AFK). Choices made where the ticket left them open:

- **`Dining TIES NobleSocializing ON insulted`** is deleted, not rewritten. Both sides carry `SUITS`, so the pooled Selection already does what the line said; a comment in RoyalBanquet's `PRECEDENCE` marks the pair as unordered on purpose. Equal fits go to `Dining`, given later.
- **HonorDuel's `PARENT OVER SELF ON scandal`** becomes `SELF OVER HonorDuel ON scandal` in RoyalBanquet, not `Keeping_watch OVER HonorDuel ON scandal`. It keeps the knight's `scandal` order (`Keeping_watch`, `NobleSocializing`, `Wagering`) exactly as before; the other spelling would rank the duel's `Wagering` above `NobleSocializing`'s gossip. With `SELF`, `Keeping_watch OVER NobleSocializing ON scandal` is not implied and stays. The guide teaches the chain surprise with the `Keeping_watch OVER HonorDuel` variant.
- **The showcase relies on no name order.** No competition is left to recency alone, which the showcase README lists as a gap.

Edited:

- Showcase: `plots/royal_banquet.regia`, `plots/honor_duel.regia`, `playbooks/dining.regia` (comment), `README.md` (chapter 02 and 13 rows, gaps).
- Guide 16: the four steps of *Order*; *The most recent wins* (replaces *Name order*), with the last-`ASSIGN`-is-newest surprise; *A Plot and its Subplots* rewritten (one set of members, `SELF`, `PARENT` retired, per-pair defaults and the chain surprise, Stagings as siblings); *Unordered Playbooks with Labels* (replaces *Tied Playbooks*, with the retired `TIES`); *Reading the order* (defaults table, report by depth with `unordered:` and "may be shadowed", Trace with `IN` and `RECENCY`).
- Guide 23: seven-argument records with `Seq`, *Tables* (replaces *Levels*), the `st`/`pb` Rank, *Leaves*, `selectOption`'s eight steps with the runtime neutral `temper`, state tables.
- Guide 24: `st`/`pb` Ranks in every snippet, `regia_start_seq`, a repeated standing `ASSIGN` taking a new `Seq`, the 2.0 joiner replay order. Guide 21, 22, 25: `selectOption`, record arities, `in`, `BY <parent> #<start>`.
- Guide 02 (the `#@allow` example now uses `R13_07`), 08, 11, 13, 18 (`in` field, `RECENCY`, `IN` on Agents' `PLAN` lines), 19 (`R13_05` examples replaced with `R13_06`), 20 (the rename preview's "competitions that flip" removed), README.

**Spec disagreements found and fixed** (stale after earlier tickets): chapter 02's `#@allow` prose still cited "an order by name" (now a Trigger Block kept below one that always catches it); chapter 23's `preview(operation)` still listed "name-order flips".
