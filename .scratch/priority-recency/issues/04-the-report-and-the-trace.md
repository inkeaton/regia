# The conflict report and the Trace

Type: grilling
Status: closed
Assignee: claude
Blocked by: 01-the-recency-default, 02-retiring-ties

## Question

What the compile-time report and the runtime Trace say, with decision 9 of the map's *Decided while charting* as given:

- The conflict report's new shape (chapter 13 example, chapter 23's `regia explain <entry> precedence`): relation-ordered lines, an unordered group "most recent wins", "may be shadowed" below an unordered full stop, the `TIES` line removed. Write the new example out in full.
- When is a candidate definitely unreachable, and when only "may be shadowed"?
- The Trace `plan` entry: `by: RECENCY` instead of `NAME` (chapters 34, 35). Does the entry name what made the winner newest (its Giving, or its Staging's start), so a run can be read back without the Director's log?
- Does `by: SUITS` change now that it only means Suits alternatives?

**From *The recency default*:** an unordered group goes to the Selection function first if any member carries `SUITS`, then to the most recent. Chapter 13's example has a provisional `Feasting, Gossip (unordered -> most recent)` line. `by: SUITS` now also covers unordered candidates from different Playbooks.

When it closes: chapters 13, 23, 34, 35, the cases touched.

## Resolution

Grilled with the user, 2026-12-03. Every recommendation accepted.

- **The report's layout** (chapter 13): one line per candidate, numbered by depth (1 when nothing ranks above it), naming the giving Plot and the relation or default that puts it below; one line per place for a Playbook that holds two. Then one `unordered:` line per largest group nothing orders, with `SUITS -> Selection function, then most recent` or `most recent`. Then defaults left out. A ranked list alone can't show an unordered pair across levels (`C OVER A`, B unordered with both). The `TIES` line is gone. Chapter 23's `explain` line follows.
- **Unreachable**: a full stop ranks above it through the relations, chained, defaults included. **May be shadowed**: a full stop is unordered against it. Both only while the full stop's Playbook is given; no Diagnostic. An always-applicable Suits alternative is no full stop for its own Playbook's alternatives. Unreachable candidates stay out of the `unordered:` lines.
- **`in`** (chapter 34): an Agent's `plan` entry, and each rival in `over`, names the Staging whose Giving it ran from (`in: director:HonorDuel#2`; console ` IN <director>`). In Jason, the Director of the option's most recent remaining leaf (chapter 35).
- **`parent` and `start`** on a Subplot's `staging` `started` entry (console ` BY <parent> #<start>`). The child writes `STARTED`, so two Stagings started back to back can reach the Trace out of start order; `start` orders them. With `in`, a `RECENCY` choice reads back from the Trace alone.
- **`by: SUITS`** means the Selection function chose, among Suits alternatives or unordered candidates of several Playbooks. `fits` covers every candidate that went to it, neutral ones included. A fit tie broken by recency stays `SUITS`; `RECENCY` only when no candidate carried `SUITS`.
- **The Visual Editor**: chapter 25's rename-preview item "competitions that flip" deleted. Showing "most recent wins" on the graph ruled out of scope.

Edited: chapters 13 (*Falling through*, *Conflict report*), 23 (`explain`), 25 (rename preview), 30 (`regia_begin` step 1), 32 (step 7), 34 (`by`, `over`, `SUITS`, `in`, `staging` fields, console forms), 35 (`in`, the `STARTED` entry's sources); `GLOSSARY.md` *Conflict report*. No case touched: no check case reads the report, and no behaviour case has a `plan` entry with rivals yet (*Behaviour cases for recency*).

Left for later tickets: the guide's report and Trace examples (chapters 16, 18, 23) and `BY` lines (*The guide and showcase*); the report's printer, and the Jason writer's `in`, `parent` and `start` (*The transpiler hand-off*).
