# Labels and Propensities

How a Trigger carries Labels, which Labels exist, and the Propensities they name. Decided in the ticket *Label syntax and mood Labels* (`.scratch/regia-2/issues/15-label-syntax.md`). It builds on chapters 01, 05, 06 and 13, and replaces `PRIORITY`, `TEMPER` and `EFFECTS` in primer ch.1 and ch.4. The facts about VEsNA-Pro used here are in the research note on branch `research/vesna-pro-temper` (file `research/vesna-pro-temper.md`). The Jason notes below were settled in the ticket *Moods and Labels on VEsNA-Pro* (`.scratch/showcase-1-5/issues/20-moods-on-vesna.md`), with the facts of the research note *How Jason behaves where the translation waits* (branch `research/jason-facts`, question 6). The `SHIFTS` Label was retired in the ticket *Retiring the `SHIFTS` Label* (`.scratch/syntax-amendments/issues/03-retiring-shifts.md`), ADR 0053. Percentages as Propensity values were added in the ticket *Percentages for Propensity values* (`.scratch/syntax-amendments/issues/07-percentages.md`), and `SUITS` bounds (`ABOVE`, `BELOW`) in the ticket *`SUITS` with a bound* (`.scratch/syntax-amendments/issues/04-suits-with-a-bound.md`), ADR 0055.

## Propensities

A **Propensity** is a named disposition of an Agent, used to choose between Plans and changed by running them. The word comes from VEsNA-Pro. There are two kinds:

- a **Trait** never changes during a run (VEsNA-Pro's personality);
- a **Mood** changes as the Agent runs Plans.

Every Propensity is a **two-sided scale over [-1, 1]**: -1 is one extreme, 0 is ordinary, 1 is the other extreme. For `bravery`, -1 is as cowardly as an Agent gets and 1 as brave; for `sympathy`, -1 is hostile and 1 warm. Traits and Moods share the scale, so a value means the same for both. Decided in the ticket *One range for every Propensity* (`.scratch/syntax-amendments/issues/08-one-range.md`), ADR 0054.

Both are declared in the Vocabulary:

```regia
TRAIT bravery
MOOD sympathy, aggressiveness
```

- Propensities take **no parameters**.
- They share the Program's one flat namespace and its one-kind-per-name rule (chapter 10, ADR 0006). `MOOD angry` and `FACT angry` is an error.
- They are declared at **file level only**, like `CUE` and `ACTION`. A Propensity belongs to the whole Agent, never to one Playbook.
- They may give an External name with `<external> AS <name>` (chapter 10), for when the Target calls them something else.
- Matching re-declarations merge (chapter 10).
- **Starting values come from Instancing**, per Agent kind or individual Agent, as `bravery AT 0.3` or `AT RANDOM(a, b)` drawn per Agent (chapter 21; VEsNA-Pro: the `temper(...)` parameter in the `.jcm`). Every value lies in [-1, 1].
- **A Propensity a kind gives no value is neutral**: 0, for a Trait and a Mood alike. No warning: an ordinary Agent is something a writer can mean. Revised in the ticket *Labels and the Selection function* (`.scratch/regia-revision/issues/13-labels-and-selection.md`), ADR 0033; the neutral Trait moved from 0.5 to 0 in ADR 0054.
- **Propensities are not Facts.** In 2.0 a Context can't test them. The `SUITS` Label mentions them, and only the `SHIFT` Statement changes a Mood (below).

## Writing Labels

Labels are clauses of a Trigger's header, after its core (chapter 05, *The shape of a Trigger*). They may stand in any order with `FROM` or `BY`; tools write them last. Each one starts with `, KEYWORD`:

```regia
WHEN insult_heard, SUITS sympathy AT -0.5:
    DO complain
```

- Labels can come **in any order**. Each Label appears **at most once** on a header.
- A Label naming several Propensities lists them with **`,`**: `SUITS sympathy AT -0.5, bravery AT 0.8`. After a `,`, a Propensity name continues the list and a Label keyword (or `FROM`, `BY`) starts the next clause (chapter 01). Propensities joined with `AND` are the retired spelling (`R14_12-retired-and-in-label`): `AND` is only the Context operator.
- Naming the same Propensity twice in one Label is an error.
- A long header wraps after any `,` (chapter 01):

  ```regia
  WHEN hates(?h) RECORDED, FROM ?teller,
          SUITS sympathy AT -0.5, bravery AT 0.8:
      ...
  ```

- The same `,` shape is used by `, WEIGHT` on `OPTION` (chapter 09) and `, WITHOUT WAITING` (chapter 08). Weights are not Labels.

## The Labels

The set is **fixed by the language**. A Target can't add its own. 2.0 has exactly one:

| Label | Form | Names | Meaning |
|---|---|---|---|
| **Suits** | `SUITS p AT n[, …]`, `SUITS p ABOVE n[, …]`, `SUITS p BELOW n[, …]` | Traits and Moods | The Plan best fits an Agent whose `p` is close to `n` (`AT`), or at or above `n` (`ABOVE`), or at or below `n` (`BELOW`). The Selection function uses it to choose (chapter 13). |

- **Each Propensity in a `SUITS` Label takes one form**: a point (`AT n`) or a bound (`ABOVE n`, `BELOW n`). The forms mix freely in one Label: `SUITS bravery BELOW -0.2, sympathy AT 0.7`.
- **A bound scores, it doesn't filter.** An Agent inside the range (the bound itself included) fits that Propensity perfectly. Outside, it fits worse the farther it is from the bound, as it would from an `AT` value. `AT n` is the range of one point. A bound never makes a Plan unreachable: whether it runs is the Selection function's choice among the alternatives (ADR 0055).

  ```regia
  WHEN challenged, SUITS bravery BELOW -0.2: DO flee
  WHEN challenged, SUITS bravery ABOVE 30%:  DO fight
  WHEN challenged:                           DO bluff
  ```

  A coward (`bravery` -0.6) fits `flee` perfectly, an ordinary Agent (0) fits the neutral `bluff` perfectly, and a hero (0.7) fits `fight`.
- **Comparison signs are not bounds.** `<`, `>`, `<=`, `>=`, `=` and `!=` after a Propensity in `SUITS` are `R14_14-comparison-in-suits`. In a Context a sign is a test that holds or doesn't (chapter 04). A bound is a fit, and its edge belongs to the range, so a sign would give `<` a second meaning and make `<` and `<=` the same (ADR 0041, the test for one meaning).
- A Propensity takes **one form only**: a band (`bravery ABOVE 0.2, bravery BELOW 0.6`) names it twice, `R14_02-repeated-propensity` (*Not in 2.0*).
- **Values** are Number literals in [-1, 1], for a Trait and a Mood alike, after `AT`, `ABOVE` and `BELOW` alike. A value outside it, an Expression or a Placeholder is an error. Labels are fixed when the Program is written, so they can't depend on a run. `BELOW 1` and `ABOVE -1` suit every Agent equally, and that is allowed: "any bravery" can be meant.
- A value can be written as a **percentage** (chapter 04): `SUITS bravery AT 30%` is `SUITS bravery AT 0.3`, `BELOW -20%` is `BELOW -0.2`, and the range is [-100%, 100%].
- A name that isn't a declared Propensity is an error.
- **A Label never changes a Mood.** Only the `SHIFT` Statement does (below). The `SHIFTS` Label is retired (*The retired `SHIFTS` Label*, below).

## Where Labels go

| Header | `SUITS` |
|---|---|
| `WHEN …` / `TO …` in a Playbook | yes |
| `GIVEN …` / `ELSE` under a Trigger | **error** |
| A Director's Plans (in a Plot) | **error** |

- **On a Trigger**, a Label applies to every Plan under it: each `GIVEN` and the `ELSE` (chapter 06).
- `SUITS` is never allowed on a `GIVEN` or `ELSE`, since `GIVEN` siblings never compete (chapter 13).
- **On a Director's Plans**, any Label is an error, and so is `SHIFT`: Directors have no Propensities (chapter 20).

## Suits alternatives

Chapter 13's rule, restated in terms of `SUITS`:

- When one Trigger Block for a Trigger in a Playbook carries `SUITS`, **every** Trigger Block for that Trigger in the Playbook is a **Suits alternative**. The Selection function picks one of those whose Context holds.
- **An unlabelled alternative is neutral.** It competes as if it suited every Propensity the labelled alternatives name at the neutral value, 0, as `AT 0`, whether they name it with `AT` or a bound. It is the Plan for an Agent with nothing particular about it. Mixing labelled and unlabelled Blocks is allowed.
- **Candidates the relations leave unordered** (chapter 13) work the same way, across Playbooks and Plots: an unlabelled one competing with at least one `SUITS` is neutral, so a Label in one Playbook brings its unordered rivals into the Selection.
- How the Selection function weighs the fit belongs to the Target. VEsNA-Pro's is in *ASL mapping notes*.

Revised in the ticket *Labels and the Selection function*, ADR 0033.

## The `SHIFT` Statement

`SHIFT m BY n` changes Mood `m` by `n` when the Statement runs. Several Moods are listed with `,`: `SHIFT sympathy BY 0.1, anger BY -0.2`.

```regia
TO have_dinner:
    DO eat(?dish)
    IF tasty(?dish):
        SHIFT sympathy BY 0.1
```

- It is a Basic Action (chapter 08). It names **Moods only**; a Trait is an error.
- `n` is any Number Expression (chapter 04), Placeholders included: unlike a Label, it is worked out at run time. `SHIFT sympathy BY ?amount * 0.1`.
- The amount can be a **percentage** (chapter 04), with the `%` after the whole amount: `BY 10%`, `BY -10%`, `BY ?x%`, `BY (?n * 2)%`. A `%` inside it, such as `BY ?x * 10%` or `BY RANDOM(10%, 20%)`, is `R15_17-misplaced-percent-sign`. `BY RANDOM(10, 20)%` is a whole roll (chapter 04), so the amount is one of 10%, 11%, … 20%. A leading `+` is `R04_09-unary-plus`: write `BY 10%`.
- It applies **at once**, before the next Statement, whatever happens to the Plan afterwards. The Mood is kept within [-1, 1].
- It is allowed in Playbooks only. A Director has no Propensities (chapter 20).
- **`SHIFT` is the only way to change a Mood.** A change that belongs to the whole Plan is written as its first Statement: it runs right after the Plan is chosen, before anything else in the Body can fail.
- **Every Mood change is in the Trace**, as a `mood` entry written when the `SHIFT` runs (chapter 34). A `SUITS` choice records in the winner's `plan` entry the fit of each alternative, so why it was chosen can be read.

## The retired `SHIFTS` Label

Until the ticket *Retiring the `SHIFTS` Label*, a second Label, `SHIFTS m BY n`, changed a Mood when its Plan was chosen. It is a retired spelling (chapter 01): writing it is `R14_13-retired-shifts-label`, and `SHIFTS` stays reserved. A Mood now has one way to change, the `SHIFT` Statement, and a Plan's header says only how it is chosen (ADR 0053).

The rewrite puts a `SHIFT` first in the Body of every Plan the Label applied to:

- On a `WHEN` or `TO`, `SHIFT m BY n` is the Body's first Statement.
- On a Trigger over a `GIVEN` chain, it is the first Statement of every `GIVEN` and of the `ELSE`.
- On a `GIVEN` or `ELSE`, it is that Plan's first Statement, after any `SHIFT` that came from its Trigger.

```regia
WHEN insult_heard:
    GIVEN hates(host):
        SHIFT sympathy BY -0.1, aggressiveness BY 0.2
        DO complain
    ELSE:
        SHIFT sympathy BY -0.1
        DO toast(host)
```

The Moods change as before: a Plan is chosen only once its Context holds, and its first Statement runs before anything in its Body can fail. A `SHIFTS` gets only `R14_13-retired-shifts-label`: the other checks of this chapter aren't run on what it names.

## Targets without Labels

A Target that doesn't support a Label **ignores** it, with **one warning per Program per Label** ("`SUITS` has no effect on Target X"). The Program still compiles. Ignoring `SUITS` means Suits alternatives fall back to text order, and candidates the relations leave unordered to the most recent (chapter 13).

## Transpiler checks

**Errors**

- `R14_01-unknown-or-repeated-label` An unknown Label keyword, or a Label repeated on one header.
- `R14_02-repeated-propensity` A Propensity named twice in one Label.
- `R14_03-undeclared-label-name` A name in `SUITS` that isn't a declared Propensity, or a name in `SHIFT` that isn't a declared Mood.
- `R14_04-wrong-label-value` A Label value that isn't a Number literal (a decimal or a percentage), or that lies outside [-1, 1]. The message keeps the writer's spelling: `110%` lies outside [-100%, 100%].
- `R14_05-misplaced-suits` `SUITS` on a `GIVEN` or `ELSE`.
- `R14_06-label-in-director` Any Label on a Director's Plan, or `SHIFT` in a Director's Body.
- `R14_07-local-propensity` A `TRAIT` or `MOOD` declared inside a `PLAYBOOK` or `PLOT`.
- `R14_11-repeated-mood-in-shift` The same Mood named twice in one `SHIFT`.
- `R14_12-retired-and-in-label` Propensities in a `SUITS` Label, or Moods in a `SHIFT`, joined with the retired `AND` (hint: list them with `,`).
- `R14_13-retired-shifts-label` The retired `SHIFTS` Label (hint: retired: write `SHIFT m BY n` as the Plan's first Statement).
- `R14_14-comparison-in-suits` A comparison sign (`<`, `>`, `<=`, `>=`, `=`, `!=`) after a Propensity in a `SUITS` Label (hint: write `BELOW n`, `ABOVE n` or `AT n`; a bound is a fit, not a test).

**Warnings**

- `R14_08-unsupported-label` A Label the Target doesn't support (once per Program per Label).
- `R14_09-unused-propensity` A declared Propensity that no Label and no `SHIFT` names. Absence check (chapter 23).
- `R14_10-inapplicable-shifts-label` Retired: a `SHIFTS` Label came to apply whenever its Plan was chosen (*Moods and Labels on VEsNA-Pro*), and the Label is itself retired (ADR 0053).

`R13_04-mixed-suits-trigger-blocks` and `R13_09-unlabelled-ties-candidate` (mixing labelled and unlabelled candidates) are retired, ADR 0033. `R14_10-inapplicable-shifts-label` (a `SHIFTS` Label the Target can never apply) is retired: a `SHIFTS` Label came to apply whenever its Plan was chosen (*Moods and Labels on VEsNA-Pro*), and the Label itself is now retired (ADR 0053).

## Reserved words

Every keyword is listed in chapter 01, *Reserved words* (`01-statements-and-blocks.md`).

## Not in 2.0

Map: *Not yet specified*. Deferred in the ticket *Labels and the Selection function*, ADR 0033.

- **The fit defined by the language** (for instance the mean distance over the Propensities an alternative names), scored by the Infrastructure instead of the Target. Today alternatives naming different sets of Propensities are compared however the Target weighs them.
- **Testing Propensities in a Context** (`GIVEN aggressiveness > 0.5`).
- Named value levels (`SUITS sympathy AT LOW`), alongside named Weight levels.
- **Bands**: a Propensity bounded on both sides in one Label (`bravery ABOVE 0.2, bravery BELOW 0.6` is `R14_02` today). Deferred in the ticket *`SUITS` with a bound*.
- Labels from other Targets.

## ASL mapping notes

For *The full ASL mapping* to pick up. VEsNA-Pro facts are from the research notes above, as of upstream commit `3f857f5`. The changes Regia needs in VEsNA-Pro are collected in *Changes to VEsNA-Pro for Regia* (`.scratch/implementation/vesna-pro-for-regia.md`).

- **Labels stay plan annotations**, so the emitted ASL stays plain AgentSpeak that VEsNA-Pro already reads. `SUITS p AT a, q AT b` becomes the plan annotation `temper([p(a), q(b)])`, a percentage written as its decimal (`AT 30%` gives `p(0.3)`). A bound keeps its word as a term inside the same annotation: `SUITS p BELOW a, q ABOVE b` becomes `temper([p(below(a)), q(above(b))])`, still plain AgentSpeak and still read by VEsNA-Pro's own temper selection. External names replace Regia names. The Transpiler never emits VEsNA-Pro's `effects` annotation: Moods change only through `SHIFT` (ADR 0053).
- **Propensities are in [-1, 1] in VEsNA-Pro too.** `Temper` takes Moods and `temper([…])` targets in [-1, 1]. Upstream it takes Traits in [0, 1] only; the patch below widens them to [-1, 1] (ADR 0054). A negative value or target needs no translation: `most_similar` compares |agent − target| (research `research/jason-facts`, question 6), so a Trait and a Mood weigh the same.
- **A neutral alternative** gets no annotation. When `selectOption` hands a list with any `temper` to temper selection, it gives each option without one the `temper` naming every Propensity that a labelled option in that list names, at the neutral 0 (`t(0)` for a Trait, `m(0)[mood]` for a Mood), through a `TemperSelectable` wrapper of its own (chapter 32, step 5). The list is the candidates actually left, Suits alternatives and unordered candidates from any Playbook alike, which only the run knows. A compile-time union over every possible rival would make the neutral candidate pay for Propensities no rival in the list names. Decided in the ticket *Recency in Jason* (`.scratch/priority-recency/issues/03-recency-in-jason.md`).
- **Propensity values** go into the Agent's `.jcm` as `temper(t1(v), …, m1(v)[mood], …)`, with Moods tagged `[mood]`. The `strategy` parameter (`most_similar` or `random`) must be written whenever `temper` is, or VEsNA-Pro's `Temper` constructor throws. It is the `strategy` setting of Instancing's `TARGET jason` group, defaulting to `most_similar` (chapter 21).
- **Emitting as little as possible.** Most Programs have no Propensities, and VEsNA-Pro runs an Agent without a `temper` safely (`selectOption` then takes the first option, the most recent, chapter 32, and `temper` annotations are ignored). So:
  1. A Program where no Label and no `SHIFT` names a Propensity emits no `temper` annotation and no `temper` or `strategy` parameter.
  2. A kind gets `temper` and `strategy` in its `.jcm` only if a Playbook its Roles can be given (the reach that decides which Role file holds a Playbook, chapters 28 and 29, `MAPPING ?who` included: in the showcase `king` gets one, because `Duelling` names `bravery`) names a Propensity in a Label or a `SHIFT`. Its `temper` lists exactly those Propensities, each with the kind's value or the neutral one. A Mood must be listed to be shifted: `Temper.shift` skips a Mood the Agent doesn't hold.
- **`regia.RegiaAgent.selectOption` changes no Mood.** Once an agent class overrides `selectOption`, Jason calls it exactly once for every event that has applicable plans, even a single one (`TransitionSystem`, rule *SelAppl*). It computes each candidate's fit with `Temper.computeWeight` for the winner's `plan` entry (chapter 35), hands the candidates nothing ranks above to temper selection, most recent first, when any carries `temper` (chapter 32), and writes the chosen plan's `plan` entry. Until ADR 0053 it also applied a `SHIFTS` Label's `effects` here.
- **Temper never schedules intentions.** VEsNA-Pro's `selectIntention` uses Moods to choose which running intention takes the next step, and would apply a plan's `effects` on every step it picks it. Under `most_similar` a plan with no `temper` scores 0, so every unlabelled intention, the generated `regia_*` plans included, would step before any labelled one. `regia.RegiaAgent.selectIntention` therefore takes Jason's default, `intentions.poll()`: running Plans step in turn, and Moods only choose among a Trigger's alternatives (*Suits alternatives*, above).
- **`SHIFT m BY e`** becomes `regia.shift([m(E)])` after `E` is computed, a `regia-jason` internal action that shifts each Mood through `Temper.shift` and writes the `mood` entry. A Statement's amount is known only at run time, so it can't be an annotation. A percentage is divided by 100: `BY ?x%` becomes `regia.shift([m(X/100)])`.
- **Moods live in `Temper`**, which is the Agent's own state in VEsNA-Pro, not `regia-jason` plumbing. No belief mirrors them: a Context can't read Propensities, and the Trace shows their values (the `TEMPER` `cast` entry, chapter 36, and every `mood` entry).
- **What Regia needs from VEsNA-Pro**, as an upstream patch: `VesnaAgent.getTemper()`, since the field is private and a subclass can't reach it; a `Temper` constructor that accepts Traits in [-1, 1]; `Temper.shift(mood, delta)`, which keeps the Mood within [-1, 1] (today a Mood pushed below -1 is set to 0) and skips a Mood the Agent doesn't hold; and `computeWeight` returning the `most_similar` score under both strategies, with `random` drawing by weights that fall as that score rises; and `computeWeight` scoring a bound as the distance to its range, max(0, agent − a) for `p(below(a))` and max(0, b − agent) for `p(above(b))` (upstream it reads every target as a number and throws on a bound). Today `random` weighs by Σ Mood × target, which goes wrong for negative values, and its draw is wrong for fractional or negative weights. No hook in `Temper` is needed: `RegiaAgent` writes the Trace.
- **Known VEsNA-Pro behaviour** that the language doesn't promise:
  - Scores under `most_similar` are the sum of |agent − plan| over the plan's listed Propensities (with the patch, the distance to the range for a bound), unnormalised; the lowest wins, and on a tie the first option. A Propensity the Agent lacks adds 0. A plan without `temper` scores 0, a perfect fit, which is why neutral alternatives get one.
  - Leaving out `strategy` throws (above). The 1.0 vendored copy never runs temper-based intention selection.
- Spec 13's ranking runs in `selectOption` before temper selection, so VEsNA-Pro only ever compares candidates of equal rank.

## Regia 1.5

All of this chapter is in 1.5 (ADR 0025). The `BY` of `SHIFT` is an amount: chapter 01's closed exception, since every other `BY` names who did it (ADR 0044). The `SHIFTS` Label is retired in 1.5 and 2.0 alike (ADR 0053). Every Propensity lies in [-1, 1], neutral at 0, in 1.5 and 2.0 alike (ADR 0054). So do percentages as Propensity values, and `SUITS` bounds (`ABOVE`, `BELOW`, ADR 0055).

Decided in the ticket *The Regia 1.5 cut* (`.scratch/regia-revision/issues/22-the-1-5-cut.md`).

## Not decided here

- Directors have no Propensities (chapter 20). Plot moods (pacing, tension) are with *Richer Propensities*.
- How Labels and Propensities map on Targets other than Jason+VEsNA: *Supporting multiple Targets*.
