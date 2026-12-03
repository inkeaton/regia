# One range for every Propensity

Type: grilling
Status: closed
Assignee: claude (session 2026-12-03)
Blocked by:

## Question

Should Traits share the Moods' range, [-1, 1], so that every Propensity has one scale and one neutral value? What changes in the spec and in VEsNA-Pro?

## Resolution

Decided with the user on 2026-12-03, while grilling *Percentages for Propensity values*; edits made the same day.

- **U1, meaning:** a Trait is a two-sided scale like a Mood: -1 one extreme (`bravery`: as cowardly as an Agent gets), 0 ordinary, 1 the other extreme. **Neutral is 0 for every Propensity**, for a kind with no value and for an unlabelled Suits alternative. `R14_04` and `R21_07` lose their per-kind ranges: one range, [-1, 1].
- **U2, Jason:** patch VEsNA-Pro. `Temper`'s constructor accepts [-1, 1] for personality (`Temper.java:67`; plan targets are already accepted in [-1, 1], line 108). A new change 5 in `.scratch/implementation/vesna-pro-for-regia.md`; it absorbs the "wrong ranges in error messages" fix. Traits and Moods then weigh the same in Σ |agent − plan|. Rejected: translating (t + 1) / 2 in the Transpiler (Traits would keep half a Mood's weight, and the `.jcm` would differ from the source).
- **U3, silent change accepted:** old values stay legal but change meaning (`SUITS bravery AT 0.1` was quite cowardly, is now slightly brave). No Diagnostic can tell. No 1.5 Program exists outside this repo. The showcase converts by 2t − 1 (in *The guide and showcase, after the changes*).
- **U4:** a new ADR, superseding ADR 0033's neutral 0.5 (ADR 0033 itself not edited).

Edits made: chapter 14 (*Propensities*: the two-sided scale, one range, neutral 0; *The Labels*: values; *Suits alternatives*; *The `SHIFT` Statement*: dropped "as for a Label"; `R14_04`; ASL notes on ranges, the neutral `temper` and the VEsNA-Pro patch; 1.5 section); 13 (neutral alternative); 21 (example values converted by 2t − 1, `AT` range, neutral, `R21_07`); 36 (the `.jcm` and `regia_kind` examples converted by 2t − 1, `king`'s neutral `bravery(0)`, the neutral value and range); `GLOSSARY.md` (*Propensity*: the scale, neutral 0, and no longer "how running a Plan changes the Agent", stale since ADR 0053); `.scratch/implementation/vesna-pro-for-regia.md` (new change 5, which absorbs the `computeWeight` message fix; the `effects` message fix stays under *Fixes Regia doesn't rely on*); new ADR 0054. New case `cases/21-instancing/propensity-value-out-of-range/` (a negative Trait is legal, 1.5 is `R21_07`). `cases/14-labels/suits-value-out-of-range.regia` already used [-1, 1] for a Trait (`bravery AT -0.5`), so it now agrees with chapter 14 unchanged. Chapters 01 and 14's `SUITS … bravery AT 0.8` examples stay: still legal, still brave. The guide and the showcase are listed on *The guide and showcase, after the changes*.
