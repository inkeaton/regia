# Only `SHIFT` changes a Mood

A Mood had two ways to change. The `SHIFTS m BY n` Label, on a Trigger or a `GIVEN`, changed it when the Plan was chosen. The `SHIFT m BY n` Statement changed it when the Statement ran. Chapter 14 kept the Label because it is fixed and sits on the header, so a reader sees the change without reading the Body. On Jason the Label needed `RegiaAgent.selectOption` to read an `effects` annotation and shift the Moods, and the Trace needed a second source of `mood` entries, linked to the `plan` entry.

We decided that **only the `SHIFT` Statement changes a Mood**. `SHIFTS` is a retired spelling, `R14_13-retired-shifts-label` (hint: write `SHIFT m BY n` as the Plan's first Statement), reserved for ever. `SUITS` is now the only Label, and a header says only how its Plan is chosen. The Transpiler emits no `effects`, `selectOption` changes no Mood, and every `mood` entry comes from `regia.shift`.

A Plan is chosen only once its Context holds, and its first Statement runs before anything else in its Body can fail. So a `SHIFT` written first changes the Moods at the same point a `SHIFTS` did, and leaves the same Trace.

## Considered options

- **Keep both** (chapter 14 until now). Two constructs for one effect fail the one-meaning test (ADR 0041), and the Label kept a second path through the Jason agent class and the Trace.
- **Keep only the Label.** A change that depends on what happens in the Body, or on a computed amount, can't be written as a fixed header value.

## Consequences

- A reader no longer sees a Plan's Mood change on its header, and the Graph view has to find it in the Body.
- A Trigger's `SHIFTS` covered every `GIVEN` and `ELSE` under it. The `SHIFT` is now written in each of them.
- ADR 0033's consequences about when a `SHIFTS` applies, and the timing rule of the ticket *Moods and Labels on VEsNA-Pro*, no longer apply. ADR 0044's `BY` as an amount now covers `SHIFT` only. Those ADRs are not edited.
- Decided in the ticket *Retiring the `SHIFTS` Label* (`.scratch/syntax-amendments/issues/03-retiring-shifts.md`).
