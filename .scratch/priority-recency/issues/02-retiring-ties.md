# Retiring `TIES`

Type: grilling
Status: closed
Assignee: claude
Blocked by:

## Question

Retire `TIES` under *Retired spellings* (chapter 01), with decision 8 of the map's *Decided while charting* as given. What is left:

- The error's code and hint. The next free chapter 13 number (`R13_13`?), and what the hint says to write: `OVER`, or Suits alternatives in one Playbook (a Plot can't write Labels for Playbooks it doesn't own, so the hint has to say what the Plot's author can do).
- `R13_02-misused-ties`: retired, or kept only for its `OVER` half? `R13_08-ties-without-suits` and the already retired `R13_09` are retired. Does a retired `TIES` get only the new error, with no `R13_02`/`R13_03` on what it names (as `R14_13` did for `SHIFTS`)?
- Chapter 13 *`TIES` between Playbooks* and *What the language promises*, chapter 14's `TIES` pools (neutral candidates, the competition of an unlabelled alternative), the `TIES between Plots` line of *Not in 2.0*.
- `GLOSSARY.md` *Selection function*: "or between Playbooks declared tied" goes.
- ADR 0033's `TIES` consequences: superseded by the ADR from *The recency default*, or by a line in it? (Old ADRs aren't edited.)
- Chapter 01's *Reserved words* and *Retired spellings* rows.

**From *The recency default*:** pooling across Playbooks is no longer something `TIES` does: every unordered competition pools when any candidate carries `SUITS` (chapter 13 *Candidates the relations leave unordered*). Chapter 13's `TIES` subsection, the `TIES` row of the relations table, `R13_02` and `R13_08` remain to retire. Name order is already gone from chapter 13. Write the `TIES` half as a new section of ADR 0056, which also supersedes ADR 0033's `TIES` parts. The glossary's *Selection function* no longer mentions tied Playbooks.

When it closes: chapters 01, 13, 14, the cases (including one for the retired spelling), `GLOSSARY.md`.

## Resolution

Grilled with the user, 2026-12-03. Every recommendation accepted.

- **The error:** `R13_13-retired-ties`, hint "retired: delete the relation. Playbooks no relation orders already go to the Selection function when one of them has `SUITS`, and otherwise to the most recent. Write `OVER` to order them". The Plot's author is offered only what a Plot can write. Chapter 01's *Retired spellings* row: write instead "nothing (delete it), or `A OVER B`".
- **Retired whole, no successor:** `R13_02-misused-ties` (neither half survives without `TIES`) and `R13_08-ties-without-suits` (an unordered competition without `SUITS` is a report line, ADR 0056).
- **Only its own error:** a `TIES` is not a relation: no `R13_03` on what it names, never part of an `R13_01` cycle (as `R14_13` for `SHIFTS`).
- **`TIES` between Plots** leaves *Not in 2.0*: unordered sibling Subplots already pool.
- **ADR 0056** gains a *Retiring `TIES`* section and supersedes ADR 0033's `TIES`-pool wording. `GLOSSARY.md` needed no change (*Selection function* was already clean).

Edited: chapter 01 (*Reserved words*: `TIES` moved to retired keywords; *Retired spellings* row), chapter 13 (relations table, `TIES` bullet and example line removed, *`TIES` between Playbooks* replaced by *The retired `TIES`*, checks, conflict report example line now `(unordered, SUITS -> Selection function)` pending *The conflict report and the Trace*, *Not in 2.0*), chapter 14 (neutral alternative's competition, `selectOption`; both point at *Recency in Jason*), chapter 28 (line 83's `selectOption` summary and the plain-Jason line), ADR 0056. New cases: `cases/13-plan-selection/ties-is-retired.regia`, `cases/13-plan-selection/retired-ties-gets-no-other-check.regia`.

Left for later tickets: chapter 32's `TIES` merging and name sort (*Recency in Jason*); the guide and showcase, including `royal_banquet.regia`'s `TIES` (*Guide and showcase*); the parser's `R13_13` (*The transpiler hand-off*).
