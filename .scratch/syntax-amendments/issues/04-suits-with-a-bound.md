# `SUITS` with a bound

Type: grilling
Status: closed
Assignee: claude (session 2026-12-03, c)
Blocked by: 07-percentages

## Question

How does a `SUITS` Label say that a Plan suits an Agent whose Propensity is above or below a value (`SUITS bravery < 0.5`), and how does the Selection function use it?

- Operators: `<` and `>`, and whether `<=`/`>=` (the user's "`}`" in the request was probably one of these, or `=`) are allowed. Under scoring they mean the same as the strict forms, and having two spellings would break the test for one meaning. Whether `AT n` stays as the closeness form.
- Meaning: a **filter** (the Plan is a candidate only while the bound holds, like a Context on a Propensity; Propensities aren't Facts, chapter 14) or a **score** (fit is the distance to the range: 0 inside it, |agent − bound| outside, which generalises `AT` as a range of one point). What happens when every candidate is filtered out.
- Mixing in one Label (`SUITS bravery < 0.5, sympathy AT 0.7`), neutral unlabelled alternatives (ADR 0033: neutral at 0.5 / 0), `TIES` pools, and value ranges (`R14_04`).
- The ASL form: a new annotation shape inside `temper([…])` (for example `bravery(lt(0.5))`) or a separate annotation, and the change to `Temper.computeWeight` in the bridge (`.scratch/implementation/vesna-pro-for-regia.md` change 4; chapters 14, 32, 36). Jason first (ADR 0050).
- The Trace's `fits` for a bound (chapters 34, 35).
- New ADR superseding ADR 0033 in part?

When it closes: chapters 01 (if new tokens), 13, 14, 32, 34–36, cases, `GLOSSARY.md`, the bridge doc, any ADR.

## Resolution

Decided with the user on 2026-12-03; edits made the same day.

- **Q1, score, not filter.** A bound feeds the fit: 0 inside the range (the bound included), the distance to the bound outside. `AT n` is the range of one point. A bound never makes a Plan unreachable, so "every candidate filtered out" can't arise.
- **Q2, words, not signs.** `SUITS p ABOVE n` and `SUITS p BELOW n`; `ABOVE` and `BELOW` are reserved. A comparison sign after a Propensity in `SUITS` is the new `R14_14-comparison-in-suits` (hint: write `BELOW n`, `ABOVE n` or `AT n`). A sign would give `<` a second meaning (fit, not test) and make `<` and `<=` the same.
- **Q3:** `AT n` stays.
- **Q4:** forms mix in one Label; the fit is still the Target's sum. An unlabelled alternative stays neutral as `AT 0`; `TIES` pools unchanged.
- **Q5:** one form per Propensity; a band is `R14_02-repeated-propensity`, listed under *Not in 2.0*.
- **Q6:** bound values follow `AT` (literal or percentage in [-1, 1], `R14_04`). `BELOW 1` / `ABOVE -1` allowed, no warning.
- **Q7, ASL:** `temper([p(below(a)), q(above(b))])`, read by VEsNA-Pro's own temper selection once `computeWeight` scores a bound as max(0, agent − a) / max(0, b − agent). New bridge change 6.
- **Q8, Trace:** `fits` stays one number per alternative; only wording changes. This clears the map's fog patch on `TIES` and the Trace.
- **Q9:** new ADR 0055 (supersedes ADR 0033's single "close to n" form, without editing it). Glossary: *Suits Label* reworded.

Edits made: chapter 14 (ticket reference; the Labels table; the forms, scoring, `R14_14`, one form per Propensity, values; percentages example; neutral alternative; checks; *Not in 2.0* bands; ASL notes: the `below`/`above` terms, the patch, the score; 1.5 section); 13 (a Label scores, never filters); 01 (`ABOVE`, `BELOW` reserved; the gloss next to `AT`); 32 (step 5: bounds scored by the patched `computeWeight`); 34 (`fits` is one number whatever the forms); `GLOSSARY.md` (*Suits Label*); `.scratch/implementation/vesna-pro-for-regia.md` (change 6); new ADR 0055. Chapter 35 needed nothing (it defers `fits` to 32 and 34); chapters 24 and 25 quote no `SUITS`. New cases: `14-labels/suits-bounds.regia` (ok), `14-labels/comparison-in-suits.regia`, `14-labels/suits-bound-checks.regia`.
