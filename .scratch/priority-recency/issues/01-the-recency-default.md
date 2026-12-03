# The recency default

Type: grilling
Status: closed
Assignee: claude
Blocked by:

## Question

Write the recency rule into the language, with decisions 1–5 and 7 of the map's *Decided while charting* as given. What is left to settle is the wording and the edge cases:

- Chapter 13, *Order* and *Defaults*: the ranking becomes precedence, then the Selection function (Suits alternatives only), then recency. The *Defaults* table's "name order" rows become "the most recent". "The order never depends on … the order Playbooks were … given" is reversed for unordered pairs, so say exactly what it still never depends on (file order, include order, load order). The name-order paragraph goes.
- The candidate-wise rule in words a writer can apply: "of the candidates nothing ranks above, the most recent". Check it against the chapter 32 example (`C OVER A`, B unordered) and against a member with no candidate sitting between two that have one.
- The age of a Giving, a Playbook given several times (newest Giving), Givings made together (text order, last newest), a newcomer's standing Givings (the order they were made). Where each rule lives: chapters 13, 16, 19 or 29.
- A Playbook given by two Plots: each Giving is its own place in the tree, which replaces "ranks at the best of its positions". Confirm that wording.
- Stagings of one Subplot under one parent: they no longer share a position (chapter 17, chapter 13 *Not decided here*).
- `R13_05` retired (decision 1). Does any warning remain for unordered competition, and is the Visual Editor rename note dropped?
- The new ADR, *An unordered competition goes to the most recent*: the trade-off is a static order that names a winner against an order that follows what the writer did. It supersedes ADR 0008's name-order consequence. `GLOSSARY.md`: *Precedence* and any new term (for example the age of a Giving), plus anything to avoid.

When it closes: chapters 13, 16/17/19/29 as found, the ADR, `GLOSSARY.md`, the chapter 13 cases.

## Resolution

Grilled with the user, 2026-12-03. Every recommendation was accepted, with one change the user made: **Propensities decide before recency**. This reopens charting decision 8.

- **The order** (chapter 13 *Order*): (1) each Playbook offers its first applicable Trigger Block, or its Suits alternatives that can run; (2) the relations keep the candidates that no other candidate ranks above (chained, members without a candidate included); (3) if any remaining candidate carries `SUITS`, the Selection function chooses among all of them, unlabelled ones neutral; (4) where a tie is left, the most recent wins, and within one Playbook the first in the text. The same rule applies at every level: one Plot, sibling Subplots, Stagings of one Subplot.
- **"Completely identical"** means equal fit. Under VEsNA-Pro's `most_similar` (argmin, first on a tie, `Temper.java:182`) recency breaks the tie. Under `random` the weighted draw decides.
- **The order never depends on** names, file order, include order or load order. Where the relations leave a choice, it depends on Propensities, when Givings arrived and when Stagings started.
- **Age rules** live in chapter 13 *Defaults*: per-Agent receive order; the newest Giving when given again; text order for Givings made one after another; a Staging's age counted by its parent. A Subplot is always ordered against `SELF`, so a Giving's age is never compared with a Staging's. Pointers in chapters 16 (setup order consequences: a Phase's setup is more recent than the Plot's, the later-declared Role is more recent, `CAST` oldest), 17, 19 and 14.
- **Each Giving is its own place**: a Playbook given by two Plots, or a Plot under two parents, competes from every place it holds, and the best counts. Two Stagings of one Subplot are siblings.
- **`R13_05` retired** with no replacement warning. The Visual Editor rename note dropped. Examples using `R13_05` in chapters 02, 23 and 27 now use `R13_07`/`R13_06`.
- **Why fits from different authors may be compared**: Propensities share one scale (ADR 0054), and `OVER` still overrides.
- **Glossary**: new *Recency*; *Precedence* and *Selection function* updated.
- **ADR**: `docs/adr/0056-an-unordered-competition-goes-to-the-most-recent.md`. Ticket 02 adds the `TIES` half.

Edited: chapters 02, 13, 14, 16, 17, 19, 23, 27; `GLOSSARY.md`; ADR 0056. No chapter 13 case depended on name order. Recency cases remain fog (behaviour cases). Left for later tickets: chapter 13's `TIES` subsection and `R13_02`/`R13_08` (02); chapter 14's Jason lines 189 and 195 and chapter 32 (03); the conflict report's full shape (04).
