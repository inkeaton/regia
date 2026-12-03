# A `SUITS` bound scores, it doesn't filter, and is written with words

A `SUITS` Label said only that a Plan fits an Agent whose Propensity is close to a value (`SUITS bravery AT 0.3`, ADR 0033). Writers also want to say that a Plan fits a whole side of the scale: any coward, any hero. A bound could be a **filter**, so that the Plan is a candidate only while it holds, or a **score**, so that it feeds the fit like an `AT` value.

We decided that **a bound is a score**. `SUITS bravery BELOW -0.2` fits perfectly an Agent at or below -0.2, and fits worse the farther the Agent is above it. `ABOVE` is the other side, and `AT n` is the range of one point. A bound is written with the words **`ABOVE` and `BELOW`**. A comparison sign after a Propensity in `SUITS` is `R14_14-comparison-in-suits`. A Propensity takes one form in a Label, and bands are left for later.

On Jason the bound stays inside VEsNA-Pro's annotation, `temper([bravery(below(-0.2))])`, and VEsNA-Pro's `computeWeight` is patched to score it as the distance to the range.

## Considered options

- **A filter.** It is a Context test on a Propensity, which chapter 14 leaves out of 2.0 because Propensities are not Facts. When every alternative is filtered out, nothing would run, and the language would need a rule for that case. It would also let a Label decide alone, while inside a Playbook only the Agent's Selection function decides.
- **Comparison signs** (`SUITS bravery < -0.2`). Under scoring, `<` would mean a fit in a Label and a test in a Context, so one symbol would have two meanings (ADR 0041). An Agent at the bound fits perfectly, so `<` would also mean the same as `<=`.
- **A separate annotation read by `RegiaAgent`.** It keeps VEsNA-Pro unpatched, but Regia would have to redo temper selection in its own Java.

## Consequences

- A reader may expect `BELOW` to exclude. The spec says, and the Trace shows in `fits`, that an Agent outside the range only fits worse.
- `ABOVE` and `BELOW` are reserved words.
- VEsNA-Pro needs a sixth upstream change (`.scratch/implementation/vesna-pro-for-regia.md`). Upstream, a bound makes `computeWeight` throw.
- An unlabelled alternative stays neutral as `AT 0`. `fits` stays one number per alternative.
- ADR 0033's single "close to n" form no longer covers every Suits Label. ADR 0033 is not edited.
- Decided in the ticket *`SUITS` with a bound* (`.scratch/syntax-amendments/issues/04-suits-with-a-bound.md`).
