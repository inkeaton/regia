# Every Propensity lies in [-1, 1], neutral at 0

A Trait lay in [0, 1] and a Mood in [-1, 1], as VEsNA-Pro keeps them, so the neutral value was 0.5 for a Trait and 0 for a Mood (ADR 0033). The same number meant different things for the two kinds: `0` was the lowest bravery but an ordinary sympathy. Under `most_similar`, which sums |agent − plan|, a Trait could differ by at most 1 and a Mood by 2, so a Trait weighed half as much as a Mood. And a percentage spelling of Propensity values (`10%`) needs one scale to read the same everywhere.

We decided that **every Propensity is a two-sided scale over [-1, 1]**: -1 one extreme, 0 ordinary, 1 the other extreme. For `bravery`, -1 is as cowardly as an Agent gets. The neutral value is 0 for every Propensity, both for a kind given no value and for an unlabelled Suits alternative. `R14_04-wrong-label-value` and `R21_07-wrong-propensity-value` check one range, [-1, 1].

On Jason, VEsNA-Pro's `Temper` constructor is patched to accept Traits in [-1, 1], as it already accepts Moods and `temper([…])` targets. The Transpiler writes values as they are.

## Considered options

- **Keep [0, 1] for Traits.** The two kinds keep different scales and neutral values, and Traits weigh half as much in the score.
- **Write [-1, 1] in Regia and translate to (t + 1) / 2 in the Transpiler.** VEsNA-Pro stays unpatched, but Traits still weigh half as much, and the `.jcm` and `temper` annotations stop matching the source.

## Consequences

- **The change is silent.** An old value stays legal and changes meaning: `SUITS bravery AT 0.1` was quite cowardly and is now slightly brave. No Diagnostic can tell. No 1.5 Program exists outside this repo, and the showcase is converted by 2t − 1.
- VEsNA-Pro needs a fifth upstream change (`.scratch/implementation/vesna-pro-for-regia.md`).
- ADR 0033's neutral 0.5 for a Trait, and its "Trait values lie in [0, 1]", no longer apply. ADR 0033 is not edited.
- Decided in the ticket *One range for every Propensity* (`.scratch/syntax-amendments/issues/08-one-range.md`).
