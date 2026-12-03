# The transpiler hand-off

Type: task
Status: closed
Assignee: claude
Blocked by: 01-the-recency-default, 02-retiring-ties, 03-recency-in-jason, 04-the-report-and-the-trace, 05-plot-and-playbook-relations, 08-behaviour-cases-for-recency

## Question

Carry the decisions into the transpiler track, without editing `transpiler/` (the user writes the code):

- The lexer keeps `TiesKw` (reserved). The parser and checks need the retired-`TIES` error, with `R13_02`/`R13_05`/`R13_08` changed as decided.
- Precedence checks, the conflict report (`explain`) and emit change as decided in *Recency in Jason* and *The conflict report and the Trace*. Place them in `.scratch/transpiler/map.md` (tickets, or its fog if their milestone is far off), and amend any open transpiler ticket that mentions `TIES` or name order.

**From *Recency in Jason*:** the Transpiler emits per-item "above" sets in the Rank steps (`st(Member, Start, Above)`, `pb(Playbook, Above)`, chapter 32) instead of levels, and no neutral `temper` annotation at all (chapter 14). The Giving records gain a `Seq` argument in `regia/agent.asl`; `regia_start_seq`, `regia_phase_seq` and `regia_lines_seq` in `regia/director.asl`.

**From *The conflict report and the Trace*:** `explain precedence` prints chapter 13's new layout (depth, `unordered:` groups, unreachable vs may be shadowed); the Jason writer's `in`, and the `STARTED` entry's `parent` and `start` (chapters 34, 35).

**From *Plot relations and Playbook relations*:** a relation's two sides may be any mix of own Playbooks, direct Subplots and `DURING` Blocks; defaults are per pair (each Subplot over each own Playbook); one table per Plot; the Rank's suffix is the single step `pb(P, AboveP)`. New error `R13_14-retired-parent-relation` (gets no other check), `R13_11` retired, `R13_03` loses its `PARENT` part, `R13_06` also covers a `DURING` Block against a Playbook or Subplot. `PARENT` stays a keyword (`EXITED, BY PARENT`). New cases: `13-plan-selection/parent-relation-is-retired.regia`, `playbook-over-subplot.regia`.

**From *Behaviour cases for recency*:** ten new behaviour cases in `docs/spec/cases/13-plan-selection/` (one `#! regia: 2.0`) are the test-first targets for the Rank steps, the `Seq` and `selectOption`. The runner matches `over` as a set (chapter 34, *Matching*).

## Resolution

Done on 2026-12-03. `transpiler/` was not touched.

- **Lexer:** no new ticket. Ticket 36 (*Scan: the amended reserved words*, open) now also moves `TiesKw` to the retired keywords and gives `ParentKw` a doc saying where it is still written (`EXITED, BY PARENT`) and where it is retired (`PRECEDENCE`). The word count stays 126, since `TIES` was already counted. The transpiler map's M1 row says so.
- **Parser, checks, emit and `explain`** belong to milestones still in fog (M4–M8), so they went into the transpiler map's *Not yet specified* as one bullet per milestone. It lists the relation sides, `R13_13`/`R13_14`, the one table per Plot, the changed and retired codes, the check cases, the Rank steps with their "above" sets, `Seq`, the Director counters, no neutral `temper`, and the report's layout.
- **Runtime:** the ten behaviour cases, `selectOption`, `by: RECENCY`, `in` and the `STARTED` entry's `parent`/`start` belong to `regia-jason`, already *Out of scope* in the transpiler map. That line now names them.
- **Chapter 23:** "precedence ranks" (three places) and "ranks can't be computed" now say what the Model works out: each Plot's relations and defaults, chained, per item. Its `explain` text was already up to date.
- **Checked clean:** closed tickets 05 and 13. Their `regia_rank(Playbook, Item, Pos)`, the writer-local `Pos` and the Giving rules (`regia_is_given`, `regia_given_or_closing`) are unchanged in chapters 29 and 32, so they get no note. No other transpiler ticket mentions `TIES`, name order or levels.
