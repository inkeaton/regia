# Behaviour cases for recency

Type: grilling
Status: closed
Assignee: claude
Blocked by:

## Question

Which Conformance cases show recency and the pooled Selection at runtime, and can chapter 27's behaviour-case format (a scripted game, ADR 0014) express them? Recency depends on the order things happened ("Givings A then B, then the Cue"), so check whether a case can script a sequence of Givings and Stagings before the Trigger, and what it expects in the Trace (`by: RECENCY`, `by: SUITS`, `by: PRECEDENCE`).

Candidates to settle:

- Two Playbooks of one Plot, unordered, no `SUITS`: the later `ASSIGN` wins; giving the first one again makes it win.
- `C OVER A`, B unordered: A never runs while C is a candidate (chapter 13, *Defaults*).
- Two Stagings of one Subplot: the later one's Playbook wins.
- An unordered pool with one `SUITS`: the neutral candidate gets its neutral `temper` from the options actually present (chapter 32, step 5), and an equal fit goes to the most recent.
- A restored Giving and a re-entered Phase's setup become the most recent.

Graduated from the map's fog once *The recency default* and *Recency in Jason* closed. When it closes: the cases in `docs/spec/cases/`, chapter 27 if the format needs a change.

**From *The conflict report and the Trace*:** an expected `plan` entry with rivals now carries `in` on the winner and on each rival in `over`, and a Subplot's `STARTED` entry `parent` and `start` (chapter 34). A fit tie broken by recency is `by: SUITS`.

## Resolution

Grilled with the user, 2026-12-03. Every recommendation accepted.

- **The format is enough.** Recency is set up by the Program's own Statements: `> cue link …` steps run Director Plans that `ASSIGN`, `REMOVE … FROM Role ?g`, `ENTER` a Phase again or `START SUBPLOT`. Each step waits for the run to settle, so Givings made in separate steps arrive in a fixed order. No new script step.
- **`over` is matched as a set** (chapter 34, *Matching*): the language doesn't fix the order a Target lists the rivals in.
- **Fits the language promises.** The `SUITS` cases use one Propensity per Label and identical Labels, where chapter 14 decides the outcome on any Target. They check the winner and `BY SUITS`, not `fits`, which the console line doesn't show.
- **Ten behaviour cases** in `docs/spec/cases/13-plan-selection/`, each a folder (`game.regin`, `watch.regia`, `case.trace`). Each sequence runs both ways where it can, so no fixed order such as name order passes:
  1. `most-recent-giving-wins`: Beta then Alpha, so Alpha wins. Beta is given again and wins.
  2. `assigns-in-one-body-count-in-text-order`: the last `ASSIGN` of a Body wins, both ways.
  3. `ranked-candidate-is-never-beaten-by-recency`: `Charlie OVER Alpha`, Alpha given last. Charlie wins `BY RECENCY` over Alpha and Beta.
  4. `relation-chains-through-member-without-candidate`: `Alpha OVER Mid OVER Charlie`, and Mid's only Block fails its `GIVEN`. Alpha wins `BY PRECEDENCE`, though Charlie is newest.
  5. `later-staging-wins`: `Drill(1)`, then `Drill(2)`. Drill#2 gives Left, then Drill#1 gives Right. Left wins (`IN director:Drill#2`): between Plots, the Staging's age counts, not the Giving's.
  6. `neutral-candidate-gets-temper-from-rivals-present`: unlabelled Alpha, Beta with `SUITS bravery AT 0.5`, Charlie with `SUITS greed AT 1`, `Beta OVER Charlie`. The guard has bravery 0 and greed 1. Alpha wins `BY SUITS`; if its neutral Label had also counted greed, Beta would have won.
  7. `equal-fit-goes-to-most-recent`: identical Labels, and the later Giving wins `BY SUITS`.
  8. `restored-giving-is-most-recent`: Alpha, then Beta, then Alpha set aside and given back. Alpha wins.
  9. `re-entered-phase-setup-is-most-recent`: `ENTER watch` from inside `watch` gives the setup's Alpha again, and it beats the later Beta.
  10. `joiner-ranks-standing-givings-in-order` (`#! regia: 2.0`): the joiner receives Beta, then Alpha, and ranks them as guard_1 does.

Edited: chapter 34 (*Matching*). Chapter 27 needed no change. The cases are the Transpiler's test-first targets for the precedence emit and `selectOption` (*The transpiler hand-off*). None of them runs until the M3 case runner and a Jason run exist.
