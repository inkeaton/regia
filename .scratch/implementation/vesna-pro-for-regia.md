# Changes to VEsNA-Pro for Regia

Type: task (implementation)
Status: draft
Assignee:
Blocked by: none. How Regia reaches `Temper` was decided in [*Moods and Labels on VEsNA-Pro*](../showcase-1-5/issues/20-moods-on-vesna.md) on the showcase map (2026-11-19): an upstream patch, with only what's below.

## Question

What has to change in VEsNA-Pro (`references/vesna-pro-main/`) for the Jason Target to run Regia Programs? Collect each change here as the planning maps find it, with where it was found. Apply them when the Jason Target is implemented.

## Changes Regia relies on

1. **Move to JaCaMo 1.3.1, so Jason 3.3.2.** One line in `build.gradle`: `org.jacamo:jacamo:1.2` → `1.3.1` (CArtAgO becomes 3.1). Tested on 2026-11-18: VEsNA-Pro compiles unchanged, and its example `vesna.jcm`, run against a stub WebSocket game, behaves exactly as on 1.2. It needs JDK 21 or later. Gradle 9.7.1 also has to run on JDK 21, since it can't run on JDK 27. A headless run needs a `logging.properties` with a `ConsoleHandler` in the project folder. Not yet tried: percepts from the game, many agents, load on virtual threads. Adopted: chapter 28 says Regia runs on Jason 3.3.2.
2. **`VesnaAgent.getTemper()`**, public. The `temper` field and `initTemper` are private, so a subclass can't reach the Agent's `Temper` (chapter 14, *ASL mapping notes*).
3. **`Temper.shift(String mood, double delta)`**, public. It adds `delta` to the Mood and keeps it within [-1, 1]; a Mood the Agent doesn't hold is skipped. `regia.shift` (the `SHIFT` Statement) calls it; it is the only place a Mood changes, since the `SHIFTS` Label and its `effects` annotation are retired (ADR 0053). This also fixes the bug where a Mood pushed below -1 is set to 0.
4. **`random` weights fixed.** `computeWeight` returns the `most_similar` score (Σ |agent − plan|) under both strategies, and `random` draws with weights that fall as that score rises, so the closest fit is the likeliest. Today `random` weighs by Σ Mood × target, which goes wrong for negative values, and its draw is wrong for fractional or negative weights. `RegiaAgent` reads `computeWeight` for the `plan` entry's `fits` (chapter 32, step 5).
5. **Traits in [-1, 1].** `Temper`'s constructor accepts a personality value in [-1, 1], as it already does for Moods (`Temper.java:67`; `computeWeight` already accepts `temper([…])` targets in [-1, 1], line 108). Every Propensity is a two-sided scale, neutral at 0 (chapter 14, ADR 0054), so Traits and Moods weigh the same in Σ |agent − plan|. The two range error messages are corrected with it: the constructor's names [-1, 1] for both kinds, and `computeWeight`'s says [-1, 1], not [0, 1]. Found in the ticket *One range for every Propensity* (`.scratch/syntax-amendments/issues/08-one-range.md`).
6. **Bounds in `temper([…])`.** `computeWeight` reads a target that is `below(a)` or `above(b)` instead of a number, and scores it as the distance to its range: max(0, agent − a) for `below(a)`, max(0, b − agent) for `above(b)`, 0 inside (the bound included). A plain number keeps |agent − target|. Upstream casts every target to a number, so a bound throws. The `SUITS` bounds `BELOW` and `ABOVE` emit these terms (chapter 14, ADR 0055). Found in the ticket *`SUITS` with a bound* (`.scratch/syntax-amendments/issues/04-suits-with-a-bound.md`).

Dropped: a hook in `Temper` for the Trace. `regia.shift` writes the `mood` entry and `RegiaAgent` reads fits through the public `computeWeight`, so the Trace needs no help from `Temper`.

## Fixes Regia doesn't rely on

- Leaving out `strategy` throws a `NullPointerException`. Chapter 36 always writes `strategy` with `temper`.
- The readme's `nearest` strategy is rejected.
- The `effects` range message says [-100, 100] (`Temper.java:251`). Regia emits no `effects` (ADR 0053).

## Not a change

- Reading game messages: `regia.RegiaAgent` overrides the public `myHandleMsg` (chapter 37: "Nothing changes in VEsNA-Pro").
- Intention selection: `regia.RegiaAgent.selectIntention` overrides VEsNA's with Jason's round-robin (chapter 28), so VEsNA's `selectIntention`, and the `effects` it would apply, are never used; Regia emits no `effects` anyway. Nothing changes upstream.
- Option selection: `regia.RegiaAgent.selectOption` does its own ranking, then calls `Temper.select` directly (through `getTemper()`, change 2) on wrappers of its own that implement `TemperSelectable`, so it can give an unlabelled option its neutral `temper` for the options actually left (chapter 32, step 5). It never calls `VesnaAgent.selectOption`, and sorts nothing by name. It relies on `Temper.select` and `TemperSelectable` staying public, and on `most_similar` taking the first option on a tie (`Temper.java:182`), which is the most recent. Found in the ticket *Recency in Jason* (`.scratch/priority-recency/issues/03-recency-in-jason.md`).
- Message and event order: a Giving's age is the order the Agent received it, which relies on Jason's default first-in-first-out `selectMessage` and `selectEvent` (chapter 29). `VesnaAgent` overrides neither, and must not start to.
- The Directors' body: `regia.DirectorAgent` doesn't extend `VesnaAgent` (chapter 30), so its private, port-parsing body setup stays as it is.
