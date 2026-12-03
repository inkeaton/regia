# Plan selection

Which Plan runs when several could react to the same Trigger on one Agent: inside a Playbook, between Playbooks, between a Plot and its Subplots, and in a Director. Decided in the ticket *Priority model* (`.scratch/regia-2/issues/14-priority-model.md`). It builds on chapters 03, 05, 06 and 11, and replaces `PRIORITY` in primer ch.2, ch.4 and ch.5. The proposal `docs/agents/Regia Plan Precedence and Composition (Proposal).md` was input: its composition-level relations, fall-through and conflict report are kept; its `STORY` unit, layers, numeric tie-breaks, handler labels and `WITH`/`PARALLEL` are not (see *Not in 2.0*). Why precedence is declared where Playbooks are put together is recorded in `docs/adr/0008-precedence-is-declared-where-playbooks-are-put-together.md`. Revised in the ticket *Which Plan runs* (`.scratch/regia-revision/issues/12-which-plan-runs.md`): falling through is one rule for every Trigger, a default gives way where it would close a cycle (`docs/adr/0032-a-default-gives-way-to-what-is-written.md`), and `SELF` has one meaning. Revised again in the ticket *The recency default* (`.scratch/priority-recency/issues/01-the-recency-default.md`): where the relations leave a choice, the Selection function and then the most recent decide, and name order leaves the language (`docs/adr/0056-an-unordered-competition-goes-to-the-most-recent.md`). Revised in the ticket *Plot relations and Playbook relations* (`.scratch/priority-recency/issues/05-plot-and-playbook-relations.md`): a Plot orders its own Playbooks and its direct Subplots as one set of members, and a Subplot no longer orders itself against its parent (`docs/adr/0057-a-plot-orders-its-playbooks-and-subplots-together.md`).

Labels and Propensities (`SUITS`, `TRAIT`, `MOOD`, and the `SHIFT` Statement) are defined in chapter 14 (`14-labels.md`).

## What this chapter decides

A Trigger arriving at an Agent raises four separate questions. 2.0 lets designers influence only the second:

| Question | 2.0 |
|---|---|
| Several things happened: which is handled first? | In arrival order. Fixed, no construct. |
| Several Plans could react to this Trigger: which runs? | **This chapter.** |
| A Plan is running: can a more important one interrupt it? | No. Running Plans take turns, one step at a time. Fixed, no construct. |
| Two running Plans do things that can't happen together | Not handled in 2.0. |

- **One Plan runs per Trigger on an Agent.** If two Playbooks react to the same Cue, only one of them does. Several Playbooks reacting to one Trigger is a future feature.
- The rules are the same for every Trigger kind: Cues, `RECORDED`, `FORGOTTEN`, `DROPPED`, `FAILED` and `TO` recipes, in Playbooks and in Plots.
- Choosing **among the matches of one Context** ("the guest I hate most") is a different question, decided in chapter 26 (`26-match-selection.md`).
- **The Trace says which mechanism decided.** When a Plan had rivals, its `plan` entry names them and how it won: `SUITS`, `PRECEDENCE`, recency or a default giving way (chapter 34). A `GIVEN` or `ELSE` needs no mention: the entry already shows which one ran.

## Candidates

The unit that competes is the **Trigger Block**: one `WHEN` or `TO` header with everything under it. Its `GIVEN` siblings never compete with each other; the first that holds wins (chapter 06).

A Trigger Block is a **candidate** for a Trigger when:

- its Playbook is currently given to the Agent (or, in a Director, its `DURING` Block is active), and
- its Trigger matches, Values and `FROM` included (chapters 03, 05; a Quota Trigger never matches the plain Cue, chapter 18), and
- it can run: one of its `GIVEN`s holds, or it has an `ELSE`, or it has no Context.

A Trigger Block whose `GIVEN`s all fail and that has no `ELSE` is **not a candidate**, and the Trigger **falls through** to the next candidate in order. This lets a story Playbook take over only when its own Context holds:

```regia
PLAYBOOK Duelling:
    WHEN insult_heard(?s):
        GIVEN rival(?s):
            DO draw_sword
        # no ELSE: any other insult falls through to the everyday reaction
```

Falling through is the same for every Trigger kind, `TO` recipes included: a recipe whose `GIVEN`s all fail and that has no `ELSE` passes the Goal to the next recipe in the order, just as a Cue passes to the next `WHEN`. Only the end of the order differs. If no candidate is left, a Cue or Fact change is dropped (chapter 07), and a Goal fails because no Plan applies (chapter 11).

A Trigger Block with an `ELSE`, or with no Context, always applies, so it stops the Trigger: nothing ranked after it ever sees it. Whether a Playbook stops a Trigger or lets it pass is written in that Playbook, by its author, who can't see what comes after it. This is deliberate. The conflict report marks such a Block as a **full stop** and lists the candidates below it as unreachable, and those it is unordered against as "may be shadowed", so the effect of adding an `ELSE` can be read in one place. There is no warning: stopping the Trigger is often what the Playbook means, and the Transpiler can't tell which Playbooks are given at the same time.

## Order

The candidates are ranked, and the first one runs:

1. **Each Playbook offers its own.** Inside a Playbook the first Trigger Block in the text wins, unless its Trigger Blocks for this Trigger are Suits alternatives: then every alternative that can run is offered (*Inside a Playbook*, *Propensities*, below).
2. **Precedence**: the relations between the Playbooks, Plots and Phases the candidates belong to (below). Only the candidates that no other candidate ranks above stay.
3. **The Selection function**: if any candidate still in the running carries `SUITS`, it chooses among all of them (*Propensities*, below).
4. **Recency**: where a choice is still left, the most recent wins (*Defaults*, below). Among one Playbook's Suits alternatives, which share its age, the first in the text wins.

The order never depends on names, file order, include order or load order. Where the relations leave a choice, it depends on the Agent's Propensities, on when the Agent received each Playbook, and on when each Staging started.

### Inside a Playbook

**First in the text wins**, the same reading rule as `GIVEN` siblings:

```regia
PLAYBOOK NobleSocializing:
    WHEN insult_heard(host):     # wins when the host speaks
        DO complain
    WHEN insult_heard(?speaker): # everyone else
        DO frown
```

The Transpiler warns about a Trigger Block that can never run because an earlier one always catches its Trigger first. The exception is Suits alternatives (*Propensities*, below).

### Who orders what

Each author orders only what they can see:

- **A Playbook never names another Playbook.** It can't say "I beat Drunkard". Playbooks stay independent of each other and of any Plot.
- **A Plot orders its members**, as one set: the Playbooks it gives out, by name; its direct Subplots, by Plot name (it writes that name in `START SUBPLOT` anyway); and its Director's `DURING` Blocks. Any two members can share a relation: `NobleSocializing OVER HonorDuel ON insult_heard` puts one of the banquet's own Playbooks before the whole duel and leaves its other Playbooks where they were. A Plot never names a Subplot's Playbooks.
- **`SELF` is shorthand for each of a Plot's own members**: its Playbooks and its Director's Plans, never its Subplots. `HonorDuel OVER SELF` puts HonorDuel above each of them, one by one.
- **A Subplot counts together with everything it starts.** When RoyalBanquet says `HonorDuel OVER SELF`, every Playbook given by HonorDuel or by any Plot HonorDuel starts is ranked above RoyalBanquet's own. How HonorDuel and its own Subplots compare is HonorDuel's business. Nobody ever names a grandchild.
- **Only the Plot that starts a Subplot orders it.** A Subplot never orders itself against its parent: the parent is the only author who sees both sides, so the order is read in one place. A reusable Subplot meant to yield to whoever starts it says so in its documentation, and each parent writes the relation. `PARENT` in a relation is a retired spelling (`R13_14-retired-parent-relation`, below).
- **A Director's Plans compete only with each other.** They run on the Director, and Playbooks run on Agents, so a relation between a `DURING` Block and a Playbook or a Subplot orders nothing (`R13_06-relation-without-shared-trigger`).
- **There are no independent Plots.** Every Plot is the Root Plot or a Subplot below it (chapter 21), so every two Plots have a common ancestor that orders them.

Two candidates are compared in the one Plot where their places split: two of its Playbooks, one of its Playbooks and a Subplot, or two Subplots. Why one beats the other is always read in that Plot's relations and defaults, and the conflict report names it.

### Defaults

With nothing declared:

| Competition | Winner | The designer hears |
|---|---|---|
| Two Trigger Blocks in one Playbook | the first in the text | a warning only if one can never run |
| A Subplot and one of its parent's own Playbooks | **the Subplot** | a line in the conflict report |
| A Phase's Plan and a `DURING PLOT` Plan (Director) | **the Phase** | a warning only if the Phase's Trigger Block always catches the Trigger |
| One Playbook given by two Plots | no competition | nothing |
| Two Playbooks given by the same Plot | the Selection function if either carries `SUITS`, else **the most recently given** | a line in the conflict report |
| Two sibling Subplots, or two Stagings of one Subplot | the Selection function if either carries `SUITS`, else **the most recently started** | a line in the conflict report |

- **A Subplot beats each of its parent's own Playbooks**: it is the more specific part of the story. There is one default per pair, so a relation about one Playbook leaves the others below the Subplot. Since every story hangs under the Root Plot, "the story beats everyday behaviour" needs no declaration.
- **A Phase beats `DURING PLOT`** for the same reason: it is the more specific state.
- **A default gives way to what is written.** The written relations of a Plot are placed first. Each default is then added only if it doesn't contradict what the written relations already imply, directly or through a chain. A default is never part of a cycle: in `RoyalBanquet`, `Keeping_watch OVER HonorDuel ON scandal` and `HonorDuel OVER Poisoning` already put `Keeping_watch` above `Poisoning` on `scandal`, so the default `Poisoning OVER Keeping_watch` is left out for that item, and the conflict report says so. The defaults that are kept chain like written relations: with only `NobleSocializing OVER HonorDuel ON insult_heard`, the default `HonorDuel OVER Brawling` puts `NobleSocializing` above `Brawling` on `insult_heard`, and the report shows the chain. Nothing written is ignored, so it is a line of the report, not a Diagnostic. A cycle made only of written relations is still an error (`R13_01-precedence-cycle`). Why: ADR 0032.
- **Each Giving is its own place in the order.** A Playbook given by two Plots, or a Plot started under two parents, is still one Playbook with one set of Trigger Blocks. Its Trigger Blocks compete from every place it holds, and the best of them is the one that counts. A Playbook given both by a Plot and by one of its Subplots holds two places: while the Subplot runs, its Giving is above the parent's own Playbooks by default, whatever the parent wrote about its own Giving. That can be meant ("during the duel, the duel first"), so it is no Diagnostic: the conflict report shows both places, and `NobleSocializing OVER HonorDuel` puts a Playbook before the Subplot's.
- **Where the relations leave a choice, Propensities and then the most recent decide.** Of the candidates that no other candidate ranks above (through the relations, chained, members without a candidate included), the Selection function chooses if any of them carries `SUITS` (*Propensities*, below). Otherwise, or among candidates that fit equally, the one whose Playbook the Agent received most recently runs; between Plots, the one whose Staging its parent started most recently. With `C OVER A` and B unordered against both, A never runs while C is a candidate, however recent A is: the choice is between B and C. With `A OVER M` and `M OVER C`, A beats C even when M has no candidate.
- **What makes a candidate recent:**
  - A Giving's age is the order **the Agent received it** in, counted per Agent. Givings arrive one at a time, in the order they are made: the `ASSIGN`s of one Body in text order, the last one most recent; a setup in the order of chapter 16; the standing Givings that reach an Agent joining a Role in the order they were made (chapter 19).
  - A Playbook given several times by one Staging takes the age of its **newest** Giving: giving it again makes it the most recent.
  - A Staging's age is the order **its parent started it** in, counted by the parent. Two Stagings of one Subplot under one parent are siblings like any other.
  - In a Plot, a Subplot is always ordered against each of the Plot's own Playbooks, by a relation or by the default (left out only where the written relations order the pair the other way), so the age of a Giving is never compared with the age of a Staging.
- **Why the most recent:** what the writer did last is the Agent's newest situation, it can't be changed by renaming or moving a file, and it never draws: given the same Givings in the same order, it makes the same choice. An unordered competition is therefore a line of the conflict report, not a Diagnostic. Why: ADR 0056.

## `PRECEDENCE`

A Plot writes its relations in one `PRECEDENCE:` Block, next to its `ROLE` and `PHASE` declarations:

```regia
PLOT RoyalBanquet:
    ROLE Host
    ROLE Guest
    PHASE reception INITIAL
    PHASE feast

    PRECEDENCE:
        Brawling OVER NobleSocializing
        Brawling OVER Drunkard ON insult_heard
        HonorDuel OVER SELF
        Keeping_watch OVER HonorDuel ON scandal   # one of the banquet's Playbooks before the duel
        Rematch OVER Wedding
        DURING PLOT OVER DURING feast ON assassin_spotted

    DURING reception:
        ...
```

| Relation | Meaning |
|---|---|
| `A OVER B` | Every candidate of A ranks above every candidate of B. |
| `A OVER B ON item` | The same, only for Triggers on `item`. Elsewhere A and B stay unordered. |

- `A` and `B` name members of this Plot (*Who orders what*, above), in any combination and either order:
  - Playbooks this Plot gives out;
  - its direct Subplots, by Plot name;
  - `SELF`, each of its own Playbooks and Director Plans;
  - `DURING PLOT` and `DURING <phase>`, for the Director's own Plans.
- `HonorDuel OVER SELF` writes down what the defaults already say. `SELF` earns its place the other way round, putting every own member before a Subplot at once: `SELF OVER Poisoning ON scandal`.
- `ON` takes a Trigger's item, with its kind word if it has one: `ON insult_heard`, `ON hates RECORDED`, `ON dinner` (a `TO` recipe), `ON dinner FAILED`.
- **Relations are static.** They hold for the Plot's whole life, in every Phase. A relation only matters while both sides are given, so "Brawling beats NobleSocializing during the feast" follows from when each is given.
- **`OVER` is not transitive across Plots.** Each Plot's relations order only what that Plot names. Inside one Plot, relations combine: `A OVER B` and `B OVER C` put A above C.
- Numeric priorities (`PRIORITY 5`) don't exist. An order is always written as a relation by someone who can see both sides.

## Propensities

The **Selection function** is the Target's way of choosing among equally ranked Plans by the Agent's Propensities, its Traits and Moods (VEsNA-Pro's temper selection today). Propensities decide only where a writer chose to let them, by writing `SUITS`, and never against the relations: among one Playbook's Suits alternatives, and among the candidates the relations leave unordered.

### Suits alternatives inside a Playbook

When a Trigger Block in a Playbook carries a `SUITS` Label, every Trigger Block in that Playbook with the same Trigger is a **Suits alternative**. They are different Plans even when their Contexts are identical, and none shadows another. Every alternative whose Context holds goes to the Selection function, which picks one:

```regia
PLAYBOOK NobleSocializing:
    WHEN insult_heard, SUITS sympathy AT -0.5: DO complain
    WHEN insult_heard, SUITS sympathy AT 0.5:  DO toast(host)
```

- **A `SUITS` Label scores, it never filters** (chapter 14, ADR 0055): an alternative whose bound (`ABOVE`, `BELOW`) the Agent misses still competes, fitting worse.
- **An unlabelled alternative is neutral** (chapter 14, ADR 0033): it competes as if it suited the Propensities the others name at the neutral value, 0. With no `SUITS` on any of them, the Trigger Blocks are not alternatives and the first in the text wins.
- The "can never run" warning doesn't apply between alternatives: they are meant to overlap.
- Alternatives are always separate Trigger Blocks. `GIVEN` siblings are never alternatives, and `SUITS` on a `GIVEN` is an error (chapter 14).

### Candidates the relations leave unordered

Where the relations leave several candidates with none above another (*Defaults*, above), they go to **one** Selection: each Playbook's Suits alternatives that can run, and each other Playbook's winning Trigger Block. It makes no difference whether they come from one Plot, from sibling Subplots or from two Stagings of one Subplot. If any of them carries `SUITS`, the unlabelled ones are neutral, as inside a Playbook (chapter 14), so a Label in one Playbook is enough to bring its unordered rivals into the Selection. Where the Selection function leaves a tie (candidates that fit equally, or no `SUITS` at all), the most recent wins.

A Plot can't write Labels for the Playbooks it gives out: only a Playbook's author can say what its Plans suit. The Plot still decides with `OVER`, which the Selection function never overrides. Fits written by authors who never saw each other's Playbooks can be compared, because every Propensity lies on the same scale, from -1 to 1 (ADR 0054). Why: ADR 0056.

### The retired `TIES`

Until the ticket *Retiring `TIES`*, `A TIES B` was the only way to pool two Playbooks' candidates into one Selection. Candidates the relations leave unordered now pool on their own (above), so the relation says nothing that leaving it out doesn't. It is a retired spelling (chapter 01): writing it is `R13_13-retired-ties`, and `TIES` stays reserved. The rewrite is to delete the line, or to write `A OVER B` where one side should win. A `TIES` is not a relation, so it gets only `R13_13-retired-ties`: the other checks of this chapter (`R13_01`, `R13_03`) aren't run on what it names. Why: ADR 0056.

### What the language promises

- The Selection function picks **exactly one** of the candidates it is given, and it is only given candidates that **no other candidate ranks above**: Propensities never override precedence.
- How it scores (Traits, current Moods, and how a fit over several Propensities is weighed) belongs to the Target (ADR 0033). A run that uses it is reproducible only given the same Mood history.
- **A Target without a Selection function** resolves Suits alternatives by text order and unordered candidates by recency, with **one warning per Program** (chapter 14: an unsupported Label is ignored with one warning per Program per Label).
- A Program with no `SUITS` Labels never uses the Selection function.

## Instancing

Instancing orders nothing. A Program has exactly one Root Plot and Instancing never starts a Plot (chapter 21), so stories that run side by side are Subplots of the Root Plot, ordered by its `PRECEDENCE`. All precedence is written in Regia source.

## Transpiler checks

**Errors**

- `R13_01-precedence-cycle` A cycle in one Plot's written relations (the message prints the cycle). Defaults are never part of one.
- `R13_02-misused-ties` Retired (ADR 0056): `TIES` is itself retired.
- `R13_03-relation-to-absent-item` A relation naming a Playbook the Plot never gives out, a Plot it never starts, or a Phase it doesn't have. Its *never* parts are an absence check (chapter 23).
- `R13_04-mixed-suits-trigger-blocks` Retired (ADR 0033): Trigger Blocks with and without `SUITS` may be mixed.
- `R13_13-retired-ties` The retired `TIES` relation (hint: retired: delete the relation. Playbooks no relation orders already go to the Selection function when one of them has `SUITS`, and otherwise to the most recent. Write `OVER` to order them).
- `R13_14-retired-parent-relation` A relation naming `PARENT` (hint: retired: only the Plot that starts a Subplot orders it. Move the relation to each parent, naming the Subplot by its Plot name: `PARENT OVER SELF ON scandal` in HonorDuel becomes `SELF OVER HonorDuel ON scandal` in RoyalBanquet). Like `R13_13`, it gets no other check. `PARENT` stays a keyword for `WHEN EXITED, BY PARENT` (chapter 20).

**Warnings**

- `R13_05-competition-ordered-by-name` Retired (ADR 0056): an unordered competition goes to the Selection function and then the most recent, and is a line of the conflict report.
- `R13_06-relation-without-shared-trigger` A relation that never matters, because its two sides share no Trigger, or because one side is a `DURING` Block and the other a Playbook or a Subplot (catches typos and stale relations after a Playbook changes). Absence check (chapter 23).
- `R13_07-unreachable-trigger-block` A Trigger Block that can never run (inside a Playbook, or a `DURING PLOT` Plan fully shadowed by a Phase's).
- `R13_08-ties-without-suits` Retired (ADR 0056): `TIES` is retired, and an unordered competition with no `SUITS` goes to the most recent, a line of the conflict report.
- `R13_09-unlabelled-ties-candidate` Retired (ADR 0033): an unlabelled candidate in a mixed `TIES` pool is neutral.
- `R13_10-suits-without-selection-function` `SUITS` on a Target without a Selection function (once per Program).
- `R13_11-overridden-subplot-relation` Retired (ADR 0057): a Subplot no longer orders itself against its parent (`R13_14-retired-parent-relation`), so there is nothing to drop.
- `R13_12-default-left-out` Retired: a default left out is a line of the conflict report.

**Conflict report.** `regia explain <entry> precedence` (chapter 23) lists, per Role and Trigger, what the relations decide and what they leave to runtime:

- **One line per candidate**, numbered by depth: 1 when nothing ranks above it, otherwise one more than the deepest candidate above it. The line names the Plot that gives the Playbook, then the Plot whose relation or default puts it below, with that relation or default: the one Plot where its place splits from the candidate above it. A Playbook that holds two places (given by two Plots, or under two parents) has one line per place.
- **One `unordered:` line per largest group** of candidates that no relation orders against each other, with how it is decided: `SUITS -> Selection function, then most recent` when any of them carries `SUITS`, else `most recent`. A ranked list can't show these by itself: with `C OVER A` and B unordered against both, B is unordered with A too, on another level.
- **Full stops.** A Trigger Block that always applies (an `ELSE`, or no Context) is marked as a full stop. A candidate that a full stop ranks above, through the relations (chained, defaults included), is **unreachable**. A candidate that a full stop is unordered against **may be shadowed**: recency or the Selection function decides at runtime whether it runs. Both hold only while the full stop's Playbook is given, and neither is a Diagnostic. An always-applicable Suits alternative is no full stop for the other alternatives of its own Playbook, which all go to the Selection function with it. An unreachable candidate is left out of the `unordered:` lines.
- **Defaults left out**, each with its Plot and the written relations it would contradict.

```
Guest, insult_heard:
  1. Duelling           (given by HonorDuel)
  2. NobleSocializing   (given by RoyalBanquet; RoyalBanquet: HonorDuel over NobleSocializing, default)
Guest, insulted:
  1. Dining             (given by RoyalBanquet)
  1. NobleSocializing   (given by RoyalBanquet)
  unordered: Dining, NobleSocializing   (SUITS -> Selection function, then most recent)
Guest, scandal:
  1. Keeping_watch      (given by RoyalBanquet)
  2. Duelling           (given by HonorDuel; RoyalBanquet: Keeping_watch OVER HonorDuel ON scandal)
  3. NobleSocializing   (given by RoyalBanquet; RoyalBanquet: HonorDuel over NobleSocializing, default)
  default left out in RoyalBanquet: Poisoning over Keeping_watch (contradicts Keeping_watch OVER HonorDuel ON scandal, HonorDuel OVER Poisoning)
Guest, food_served:
  1. Feasting           (given by RoyalBanquet) full stop (ELSE)
  1. Gossip             (given by RoyalBanquet) may be shadowed by Feasting
  2. Toasting           (given by RoyalBanquet; RoyalBanquet: Feasting OVER Toasting) unreachable: below the full stop Feasting
  unordered: Feasting, Gossip   (most recent)
```

Decided in the ticket *The conflict report and the Trace* (`.scratch/priority-recency/issues/04-the-report-and-the-trace.md`). Each line naming the Plot that decided, apart from the Plot that gives, was added in the ticket *Plot relations and Playbook relations*.

## Reserved words

Every keyword is listed in chapter 01, *Reserved words* (`01-statements-and-blocks.md`).

## Not in 2.0

Map: *Not yet specified*.

- **Several Playbooks reacting to one Trigger**, in order or concurrently (the proposal's `WITH`/`PARALLEL`). In Jason this needs a generated dispatcher that starts one intention per Playbook.
- **Pre-emption** and **Actions that can't run together**: a model of what an Agent's body can do at once, which the language doesn't have. Two Plans of one Agent racing (a Body's `IF` and a `DROP` from another Plan) is the writer's to arrange, and the Trace shows who won.
- **A Phase Plan that adds to `DURING PLOT`'s** instead of replacing it. What both should do goes in a recipe both pursue, or stays in `DURING PLOT` alone.
- **Layers**: named, cross-cutting precedence categories ("every safety reaction beats every social one") ordered once for the whole Program.
- **Naming single Trigger Blocks** in relations.
- **Knowing which Playbooks are given at the same time**, which would remove false warnings (`R13_06`, `R13_07`).

## ASL mapping notes

Settled in chapter 32 (`32-jason-precedence.md`):

- **The order never comes from the plan library.** Jason's default picks the first applicable plan in plan-library order, which follows include order. Precedence is enforced explicitly instead, so loading Playbooks at runtime and reorganising files can't change behaviour.
- **Rank key.** When a Director gives a Playbook, it passes a rank key: the path of places from the top down (starting at the Root Plot: one place per Plot, each Staging's among its parent's members, then the Playbook's among the members of the Plot that gave it). Each step names the member and what ranks above it in that Plot's relations, chained, per item; a Staging's step also carries its start number. The Agent stores it as the `Rank` of its `regia_given` record (chapter 29), with the Giving's age, `Seq`, the order it received it in. Each Giving is its own leaf. Decided in the ticket *Recency in Jason* (`.scratch/priority-recency/issues/03-recency-in-jason.md`).
- **Annotations.** Each Trigger Block's plans carry `regia_rank(Playbook, Item, Pos)` (chapter 32), which replaces the `playbook(Name)` proposed by the Jason dynamic-plans research. `priority(N)` is no longer emitted.
- **Selection** happens in `selectOption`, in the `regia-jason` agent class that extends VEsNA-Pro's (chapter 28), which sees every candidate plan: keep the applicable options that no other option ranks above; if any of them carries `temper`, hand them all to VEsNA-Pro's temper selection, most recent first, so that its first-on-a-tie is the most recent; otherwise take the most recent. Inside a Playbook, an unlabelled Trigger Block's position in the text is part of the key, so text order holds without relying on plan order.
- **Suits alternatives** are separate plans with their `temper` annotations (an unlabelled one gets its neutral `temper` from `selectOption` at runtime, chapter 14) and no negated sibling Contexts between them, so `selectOption` sees them all. `GIVEN` siblings keep chapter 06's negated Contexts and carry no `temper`.
- A Plot started from two different parents gets its prefix from whichever parent started each Staging, and the best Giving is taken per item at selection time (chapter 32). Other Targets need only "keep the candidates nothing ranks above, then the Selection function, then the most recent".

## Regia 1.5

All of this chapter is in 1.5 (ADR 0025). What it says about Quota Triggers has nothing to apply to in 1.5.

Decided in the ticket *The Regia 1.5 cut* (`.scratch/regia-revision/issues/22-the-1-5-cut.md`).

## Not decided here

- How Subplots are started and identified: chapter 17 (`17-subplots.md`). Each Staging is its own place: two Stagings of one Subplot under one parent are siblings, and a Plot under two parents competes from each place it holds.
- Directors have no Propensities (chapter 20).
- Choosing among a Context's matches: chapter 26 (`26-match-selection.md`).
