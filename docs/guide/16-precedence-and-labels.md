# Precedence and Labels

During the feast a knight is watching a duel when a Guest nearby passes on some gossip. Three of the knight's Playbooks have a Plan for `scandal`: `Keeping_watch` would have it watch the speaker, `NobleSocializing` snigger, `Wagering` hush them. Only one of them runs. This chapter is about which one: the order of Plans inside a Playbook, the order a Plot writes between the Playbooks it gives and the Subplots it starts, the `SUITS` Label through which an Agent's Propensities choose between Plans, the most recent Giving where nothing else decides, and the `SHIFT` Statement that changes a Mood.

| We write | It decides | Where |
|---|---|---|
| two Trigger Blocks for one Trigger | the first in the text runs | a Playbook, a `DURING` Block |
| `A OVER B`, `A OVER B ON <item>` | A's candidates rank above B's | a Plot's `PRECEDENCE:` Block |
| nothing, between two members of a Plot | the Selection function if a candidate carries `SUITS`, else the most recent | — |
| `SUITS <propensity> AT <n>`, `ABOVE <n>`, `BELOW <n>` | which of several alternatives suits the Agent | a Playbook's `WHEN` or `TO` header |
| `SHIFT <mood> BY <n>` | how running a Plan changes a Mood | a Playbook's Body |

How a `GIVEN` chain works and how a Trigger falls through is in *Plans*. Givings are in *Playbooks and Roles*, Phases in *Plots and Directors*, Subplots in *Subplots and Stagings*. Propensities are declared as in *Vocabulary and files*, and get their values in *Instancing*.

## One Plan per Trigger

[`playbooks/keeping_watch.regia`](../showcase/playbooks/keeping_watch.regia)
```regia
WHEN scandal(?), FROM ?speaker:
    GIVEN on_duty AND (NOT seat(?) OR NOT hungry):   # standing guard, or seated and not thinking of food
        DO watch(?speaker)
    # no ELSE: a hungry knight at the table leaves gossip to NobleSocializing
```

[`playbooks/noble_socializing.regia`](../showcase/playbooks/noble_socializing.regia)
```regia
WHEN scandal(?victim), FROM peer ?speaker:
    GIVEN grudge(?victim, ?):
        DO snigger
    GIVEN grudge(?speaker, ?):
        SHIFT sympathy BY -0.1
        DO roll_eyes
    # no ELSE: gossip about strangers falls through to the next Playbook
```

[`playbooks/wagering.regia`](../showcase/playbooks/wagering.regia)
```regia
WHEN scandal(?), FROM ?speaker:
    DO hush(?speaker)
```

A Trigger reaching an Agent starts one Plan, however many of its Playbooks have one for it. The knight doesn't watch, snigger and hush. The rule is the same for every Trigger kind, in Playbooks and in Plots: Cues, `RECORDED`, `FORGOTTEN`, a Goal's endings, and `TO` recipes.

What competes is the Trigger Block: one `WHEN` or `TO` header with everything under it. The `GIVEN`s under one header never compete with each other: the first that holds runs (*Plans*). A Trigger Block is a candidate for a Trigger when:

- its Playbook is given to the Agent at that moment (for a Director, its `DURING` Block is active);
- its Trigger matches, Values and `FROM` included: gossip from someone who doesn't play `peer` never reaches the `NobleSocializing` Block;
- it can run: one of its `GIVEN`s holds, or it has an `ELSE`, or it has no Context.

The candidates are ranked and the first runs. Four steps decide, each only where the one before leaves a choice:

1. Each Playbook offers its own: the first of its Trigger Blocks in the text, or all of its Suits alternatives.
2. Precedence: the order of the Playbooks and Plots the candidates belong to, written in the Plots or given by a default. Only the candidates that nothing ranks above stay.
3. The Selection function: the Target's choice by the Agent's Propensities, if any candidate still in the running carries `SUITS`.
4. Recency: the most recent wins, the Playbook the Agent received last or the Staging its parent started last.

The order never depends on names, file order or `IMPORT` order. Where the relations leave a choice, it depends on the Agent's Propensities and on the order things were given and started.

On `scandal` the knight's order is `Keeping_watch`, `NobleSocializing`, `Wagering`, for reasons the sections below give. The first two have a Context and no `ELSE`, so the gossip falls through them until one holds:

```mermaid
flowchart TD
    E([scandal reaches a knight]) --> K{Keeping_watch:<br/>on duty, and standing<br/>or not hungry?}
    K -- yes --> K1[watch the speaker]
    K -- no --> N{NobleSocializing:<br/>about me, or a grudge<br/>against victim or speaker?}
    N -- yes --> N1[pass it on, snigger<br/>or roll eyes]
    N -- no --> W{Wagering held:<br/>a duel on?}
    W -- yes --> W1[hush the speaker]
    W -- no --> D[dropped, unheard]
```

Three questions next to this one have a fixed answer and no construct. Several Triggers are handled in the order they arrive. A running Plan is never interrupted by a more important one: running Plans take turns, one step at a time. Two running Plans whose Actions can't happen together are not kept apart; the Trace shows which got there first.

**Checks**

- A Cue that no candidate takes → `T07_02-cue-found-no-plan` (Trace, `unheard`)
- A Goal that no candidate takes → `T11_04-goal-found-no-plan` (Trace, Failure)

Spec: chapter 13, *What this chapter decides*, *Candidates*, *Order*.

## Inside a Playbook

[`playbooks/noble_socializing.regia`](../showcase/playbooks/noble_socializing.regia)
```regia
# Gossip about me: the speaker is spreading my humiliation.
WHEN scandal(ME), FROM peer ?speaker:
    SHIFT sympathy BY -20%
    TELL 50% OF peer wronged(ME, ?speaker)
    PURSUE resent(?speaker)

# Gossip about someone else.
WHEN scandal(?victim), FROM peer ?speaker:
```

Both Trigger Blocks match gossip about ourselves. The first in the text wins, the same reading rule as for `GIVEN` siblings, so a Guest who hears its own name passes it on and never sniggers at itself. Gossip about anyone else matches only the second.

The same rule orders a Goal's ending Plans:

[`playbooks/dining.regia`](../showcase/playbooks/dining.regia)
```regia
WHEN have_dinner FAILED WITH no_food:
    PURSUE make_do, WITHOUT WAITING      # the fallback
WHEN have_dinner FAILED:
    SHIFT sympathy BY -0.3
    DO complain
```

A dinner that failed for want of food goes to the first Plan; any other Failure goes to the second. Written the other way round, the plain `FAILED` would catch every Failure and the fallback would never run. The Transpiler warns about a Trigger Block that an earlier one always catches:

```regia
WHEN have_dinner FAILED:
    SHIFT sympathy BY -0.3
    DO complain
WHEN have_dinner FAILED WITH no_food:   # never runs: the Plan above catches it
    PURSUE make_do, WITHOUT WAITING
```

- "Always catches" means the earlier Block's Trigger covers the later one's and the earlier Block always applies: no Context, or an `ELSE`.
- A Block that an earlier one catches only sometimes gets nothing: `scandal(ME)` above catches the second Block's Trigger only for one victim.
- Suits alternatives are the exception: they are meant to overlap (*Suits alternatives*, below).

**Checks**

- A Trigger Block an earlier one in the same Playbook always catches → `R13_07-unreachable-trigger-block` (warning)

Spec: chapter 13, *Inside a Playbook*. For a Goal's ending Plans, chapter 11.

## `PRECEDENCE`

[`plots/royal_banquet.regia`](../showcase/plots/royal_banquet.regia)
```regia
PRECEDENCE:
    Keeping_watch OVER NobleSocializing ON scandal   # a knight on duty is a Guard first
    SELF OVER HonorDuel ON scandal                   # gossip and guard duty come before hushing
    HonorDuel OVER Poisoning
    # Dining and NobleSocializing stay unordered on insulted: over dinner, temper decides
```

A Playbook never names another Playbook: `Keeping_watch` can't say it comes before `NobleSocializing`. Playbooks stay independent of each other and of any Plot. The Plot that gives both is the one author who sees them side by side, and it writes their order as relations in one `PRECEDENCE:` Block, next to its `ROLE` and `PHASE` declarations.

The first line orders two Playbooks `RoyalBanquet` gives: on `scandal`, every candidate of `Keeping_watch` ranks above every candidate of `NobleSocializing`. The second and third order the banquet's Subplots, read in *A Plot and its Subplots*. The comment marks a pair left unordered on purpose, read in *Unordered Playbooks with Labels*.

| Relation | Meaning |
|---|---|
| `A OVER B` | Every candidate of A ranks above every candidate of B. |
| `A OVER B ON <item>` | The same, only for Triggers on that item. Elsewhere A and B stay unordered. |

`A` and `B` name members of this Plot, in any mix:

- a Playbook this Plot gives, by a Role's setup, a Phase's setup, `CAST`, or `ASSIGN`;
- a direct Subplot, by its Plot name;
- `SELF`, each of the Plot's own Playbooks and Director Plans;
- `DURING PLOT` or `DURING <phase>`, for the Director's own Plans.

`ON` takes a Trigger's item, with its kind word if it has one:

| We write | It covers |
|---|---|
| `ON scandal` | every Trigger on the Cue, `scandal(ME)` and `scandal(?victim)` alike |
| `ON on_duty RECORDED` | recording the Fact |
| `ON have_dinner` | the Goal's recipes, `TO have_dinner` |
| `ON have_dinner FAILED` | its `FAILED` Plans |

- Relations are static. They hold for the Plot's whole life, in every Phase. A relation only matters while both sides are given, so "on `insulted`, during the feast" follows from `Dining` being given for the `feast` and is never written.
- Inside one Plot, relations combine: `A OVER B` and `B OVER C` put A above C. A cycle among them is an error, and the message prints it.
- There are no numbers. An order is always a relation, written by someone who can see both sides.
- A relation names Playbooks, never Agents or Roles. The comment says "a knight", but the line holds for anyone who holds both, the duel's winner included, who is given `Keeping_watch` as a guard of honour.
- A relation whose two sides share no Trigger orders nothing, and gets a warning: it catches a typo, or a line left behind after a Playbook changed.

```regia
PRECEDENCE:
    Hosting OVER Serving                 # warning: no Trigger in common
    Wagering OVER NobleSocializing       # error: RoyalBanquet never gives Wagering
```

**Checks**

- A cycle in one Plot's written relations → `R13_01-precedence-cycle`
- A relation naming a Playbook the Plot never gives, a Plot it never starts, or a Phase it doesn't have → `R13_03-relation-to-absent-item`
- A relation whose two sides share no Trigger → `R13_06-relation-without-shared-trigger` (warning)

Spec: chapter 13, *Who orders what*, *`PRECEDENCE`*. Why the order is written in the Plot: ADR 0008.

### The most recent wins

Two of a Plot's Playbooks that share a Trigger and that nothing orders are **unordered**. If a candidate of either carries `SUITS`, the Selection function chooses (*Unordered Playbooks with Labels*, below). Otherwise the Playbook the Agent received most recently runs. Without the first line above, a knight on duty would follow whichever it got last: `Keeping_watch` comes with the Guard Role when the banquet starts, `NobleSocializing` in `reception`, so the gossip would go to `NobleSocializing` first. The written line makes the order the Plot's decision.

What makes a candidate recent:

- A Giving's age is the order the Agent received it in, counted per Agent. Givings arrive one at a time, in the order they are made.
- The `ASSIGN`s of one Body, and of a Role's or a Phase's setup, arrive in text order, so **the last one is the newest**. This is the surprise of the rule: in a setup, the Playbook written last wins every competition with the others that no relation or `SUITS` decides.

  ```regia
  ROLE Guest:
      ASSIGN NobleSocializing, MAPPING Guest AS peer
      ASSIGN Dining, MAPPING Servant AS waiter    # the newest: wins wherever nothing else decides
  ```

  The banquet gives the two in different Phases, `Dining` the later, so the outcome is the same there.

- Giving a Playbook again makes it the most recent: a Playbook given several times by one Staging takes the age of its newest Giving.
- An Agent joining a Role receives the Role's standing Givings in the order they were made, so it ranks them as the Role's other members do.
- Between Plots, the Staging its parent started most recently wins: two sibling Subplots, or two Stagings of one Subplot (*A Plot and its Subplots*, below).

Recency is decided among the candidates, never over a whole Plot. With `C OVER A` and B ordered against neither, A never runs while C is a candidate, however recent A is: the choice is between B and C.

The most recent is the Agent's newest situation, the last thing the writer did to it. It doesn't change when a Playbook is renamed or a file moves, and it never draws: given the same Givings in the same order, it makes the same choice. So an unordered pair gets no warning. It is a line of the conflict report (*Reading the order*), and the Trace says when recency decided.

Spec: chapter 13, *Order*, *Defaults*. Why the most recent: ADR 0056.

## A Plot and its Subplots

[`plots/royal_banquet.regia`](../showcase/plots/royal_banquet.regia)
```regia
PRECEDENCE:
    SELF OVER HonorDuel ON scandal                   # gossip and guard duty come before hushing
    HonorDuel OVER Poisoning
```

A Plot orders its own Playbooks and its direct Subplots together, as one set of members. With nothing written, a Subplot ranks above each of its parent's own Playbooks: it is the more specific part of the story. So the Poisoner's `idle` goes to `Scheming` before `NobleSocializing` with no line saying so, and once the poison is poured it falls through to small talk:

[`playbooks/scheming.regia`](../showcase/playbooks/scheming.regia)
```regia
WHEN idle:
    GIVEN NOT poured AND grudge(?mark, ?size), LOWEST ?size:
        DO pour_poison(?mark), WITHOUT WAITING    # we don't stand there while it dissolves
        RECORD poured
        DO slip_away
    # no ELSE: once the poison is poured, idle falls through to small talk
```

The same default would put `Wagering`, which `HonorDuel` gives every Spectator, above the banquet's own Playbooks. Its `scandal` Plan has no Context, so for as long as a duel lasts it would take every piece of gossip in the hall. The banquet is the one author that sees both sides, so it writes the order: `SELF OVER HonorDuel ON scandal` puts each of its own Playbooks before the duel, on that one item.

Who names what:

- A Plot names a Subplot by its Plot name, the one it writes in `START SUBPLOT`. It never names a Subplot's Playbooks.
- `SELF` is each of the Plot's own Playbooks and its Director's own Plans, one by one, never its Subplots. `SELF OVER HonorDuel` says what one line per own Playbook would.
- Any two members can share a relation, a Playbook and a Subplot as well as two of either. `Keeping_watch OVER HonorDuel ON scandal` would put guard duty before the duel and leave `NobleSocializing` below it.
- A Subplot counts together with everything it starts. `HonorDuel OVER Poisoning` ranks every Playbook given by `HonorDuel`, or by a Plot it starts, above every Playbook given by `Poisoning` or its Subplots. Nobody names a grandchild.
- Only the Plot that starts a Subplot orders it. A Subplot never orders itself against its parent: a reusable Subplot meant to give way says so in its documentation, and each parent writes the line. `PARENT` in a relation is a retired spelling:

```regia
PLOT HonorDuel(offender):
    PRECEDENCE:
        PARENT OVER SELF ON scandal      # error: retired; write SELF OVER HonorDuel ON scandal in RoyalBanquet
```

A default gives way to what is written. The written relations of a Plot are placed first, and each default, one pair at a time, is added only where it contradicts nothing they imply, directly or through a chain. On `scandal` the banquet writes:

- `SELF OVER HonorDuel ON scandal`: each of its own Playbooks above `HonorDuel`;
- `HonorDuel OVER Poisoning`: `HonorDuel` above `Poisoning`.

Together they put each of the banquet's own Playbooks above `Poisoning` on `scandal`. The defaults "`Poisoning` above `Keeping_watch`", and the same for every other own Playbook, would close a cycle, so on `scandal` they are left out, and the conflict report says so (*Reading the order*). On every other item they stand. A cycle made only of written relations is still an error.

The defaults that stay chain like written relations, and there is one per pair. So a relation about one Playbook can reorder others. With only `Keeping_watch OVER HonorDuel ON scandal`, the default `HonorDuel OVER NobleSocializing` still stands, and through it `Keeping_watch` ranks above `NobleSocializing` on `scandal`, even while no duel runs. The banquet writes `SELF OVER HonorDuel` instead, which leaves its own two Playbooks unordered, so it orders them with a line of their own.

For a Guest who holds everything, the two shared Triggers come out like this:

| Trigger | Order | Decided by |
|---|---|---|
| `idle` | `Duelling`, `Scheming`, `NobleSocializing` | `HonorDuel OVER Poisoning`; both Subplots above the banquet's Playbooks by default |
| `scandal` | `Keeping_watch`, `NobleSocializing`, `Wagering` | `Keeping_watch OVER NobleSocializing ON scandal`; `SELF OVER HonorDuel ON scandal`; the `Poisoning` defaults left out |

`Duelling`'s `idle` Plan has no Context, so a Poisoner who is also duelling limbers up, and pours only once the duel is over.

- The order is a hierarchy. Two candidates are compared in the one Plot where their places split: two of its Playbooks, a Playbook and a Subplot, or two Subplots.
- Relations don't carry across Plots. Each Plot's lines order only what that Plot names.
- Each Giving is its own place. A Playbook given by two Plots is one Playbook with one set of Trigger Blocks, and it competes from each place it holds: the best one counts. The Guards hold `Keeping_watch` from the banquet and again from `Poisoning`; on `scandal` the banquet's place is the better one.
- A Playbook given by a Plot and by one of its Subplots holds two places too. While the Subplot runs, its Giving ranks above the parent's own Playbooks by default, whatever the parent wrote about its own Giving.
- Two Stagings of one Subplot are siblings like two Subplots. A Guest in two duels holds `Duelling` from each: the two are unordered, and the duel started more recently comes first.
- Two sibling Subplots with no relation go to the Selection function if a candidate carries `SUITS`, and otherwise to the one started most recently. `HonorDuel OVER Poisoning` puts the duel first whichever started last.
- There are no independent Plots. Every Plot is the Root Plot or below it, so any two Plots have a common ancestor that orders them. Instancing orders nothing: a Program has one Root Plot, and stories that run side by side are its Subplots.

**Checks**

- A cycle in one Plot's written relations → `R13_01-precedence-cycle`
- A relation naming a Plot the Plot never starts → `R13_03-relation-to-absent-item`
- `PARENT` in a relation → `R13_14-retired-parent-relation` (hint: write the relation in each parent, naming the Subplot)

Spec: chapter 13, *Who orders what*, *Defaults*, *Instancing*. Why a default gives way: ADR 0032. Why a Plot orders its Playbooks and Subplots together: ADR 0057. For Stagings, chapter 17.

## A Director's own Plans

A Director has the same question on a smaller scale. Its candidates for a Trigger are the Trigger Blocks of the current Phase's `DURING` Block and of `DURING PLOT`. Inside one Block the first in the text wins. Between the two, the Phase's Plan ranks first, as the more specific state.

The banquet has no Trigger that both a Phase and `DURING PLOT` handle. `DURING PLOT` sounds the alarm on any Guard's report, in every Phase:

[`plots/royal_banquet.regia`](../showcase/plots/royal_banquet.regia)
```regia
WHEN culprit_seized(?):              # any Guard's report: sound the alarm
    DO ring_bell
```

A Plan for the same Cue in `feast` would take a Guard's report over for that Phase. `DURING PLOT` would still ring in the other Phases, and in `feast` for a report from the duel's winner, who isn't a Guard:

```regia
DURING feast:
    WHEN culprit_seized(?), FROM Guard:
        DO play_music                    # during dinner, drown out the commotion
```

The `PRECEDENCE` Block can turn the default round, for one item or for all:

```regia
PRECEDENCE:
    DURING PLOT OVER DURING feast ON culprit_seized
```

- Falling through works as in a Playbook: a Phase's Trigger Block whose `GIVEN`s all fail, with no `ELSE`, passes the Trigger on to `DURING PLOT`.
- A Plot's `WHEN ENTERED` in `DURING PLOT` and a Phase's `WHEN ENTERED` are two different Triggers, and both run (*Plots and Directors*). The same holds for `FINISHED` and `ENDED` on one Subplot: the specific one fires first, then `ENDED`.
- A Director has no Propensities. No Label goes on its Plans and `SHIFT` isn't one of its Statements. Its order is always written or a default, never the most recent.
- A Director's Plans compete only with each other. They run on the Director and Playbooks run on Agents, so a relation between a `DURING` Block and a Playbook or a Subplot orders nothing.

**Checks**

- A `DURING PLOT` Plan fully shadowed by a Phase's → `R13_07-unreachable-trigger-block` (warning)
- A relation between a `DURING` Block and a Playbook or a Subplot → `R13_06-relation-without-shared-trigger` (warning)
- A Label on a Director's Plan, `SHIFT` in a Director → `R14_06-label-in-director`
- `DURING <phase>` naming a Phase the Plot doesn't have → `R13_03-relation-to-absent-item`

Spec: chapter 13, *Defaults*, *`PRECEDENCE`*; chapter 20.

## Propensities

[`vocabulary.regia`](../showcase/vocabulary.regia)
```regia
TRAIT bravery
MOOD sympathy, aggressiveness
```

A Propensity is a named disposition of an Agent, used to choose between Plans. A Trait never changes during a run; a Mood changes as the Agent runs Plans, through `SHIFT`. Where they are declared and what names they may take is in *Vocabulary and files*. Their starting values come from Instancing:

[`banquet.regin`](../showcase/banquet.regin)
```regia
KIND hothead, LIKE noble:
    COUNT 2
    bravery AT 0.8
    sympathy AT -0.4
    aggressiveness AT RANDOM(0.6, 1)
```

- Every Propensity, Trait or Mood, is a two-sided scale over [-1, 1]: -1 one extreme, 0 ordinary, 1 the other. For `bravery`, -1 is as cowardly as an Agent gets and 1 as brave, so a hothead's 0.8 is very brave. For `sympathy`, -1 is hostile and 1 warm.
- A value can be written as a percentage too: `bravery AT 80%` is `bravery AT 0.8` (*Placeholders and Expressions*).
- A Propensity an Agent is given no value for is neutral: 0, for a Trait and a Mood alike. The `king` and the Servants are given none, and that is no warning: an ordinary Agent is something a writer can mean.
- A Propensity belongs to the whole Agent, never to one Playbook. A Mood that `Dining` lowers is the Mood `NobleSocializing` reads at the next insult.
- Propensities are not Facts. No Context can test one. `SUITS` names them, and `SHIFT` changes a Mood.

**Checks**

- `TRAIT` or `MOOD` declared inside a `PLAYBOOK` or `PLOT` → `R14_07-local-propensity`
- A declared Propensity that no Label and no `SHIFT` names → `R14_09-unused-propensity` (warning)

Spec: chapter 14, *Propensities*. For values, chapter 21. Why one range for both kinds: ADR 0054.

## Labels

[`playbooks/noble_socializing.regia`](../showcase/playbooks/noble_socializing.regia)
```regia
WHEN insulted, FROM peer ?who, SUITS sympathy AT -0.5:
    GIVEN grudge(?who, ?):
        SHIFT aggressiveness BY 0.3
        DO scowl_at(?who)
        PURSUE resent(?who)
```

A Label is a clause of a Trigger's header, after its core, written `, KEYWORD`. The set is fixed by the language, and 1.5 has one:

| Label | Form | Names | Meaning |
|---|---|---|---|
| Suits | `SUITS p AT n, …`, `SUITS p ABOVE n, …`, `SUITS p BELOW n, …` | Traits and Moods | The Plan best fits an Agent whose `p` is close to `n` (`AT`), at or above `n` (`ABOVE`), or at or below `n` (`BELOW`). The Selection function chooses by it. |

- A Label stands in any order with `FROM`; tools write it last. A header carries `SUITS` at most once.
- A Label naming several Propensities lists them with `,`: `SUITS aggressiveness AT 0.8, bravery AT 0.6`. After a `,`, a Propensity name continues the list, and a keyword starts the next clause.
- Each Propensity is named once per Label, with one form: a point (`AT n`) or a bound (`ABOVE n`, `BELOW n`). The forms mix: `SUITS bravery BELOW -0.2, sympathy AT 0.7`. A band, `bravery ABOVE 0.2, bravery BELOW 0.6`, names `bravery` twice and is an error.
- A bound scores, it doesn't filter. An Agent inside the range, the bound included, fits that Propensity perfectly; outside, it fits worse the farther it is from the bound, as it would from an `AT` value. `AT n` is a range of one point. A bound never makes a Plan unreachable: which alternative runs is still the Selection function's choice.
- The values are Number literals in [-1, 1], for a Trait and a Mood alike, after any of the three words. A percentage works too: `SUITS bravery AT 30%`, `BELOW -20%`, within [-100%, 100%]. An Expression or a Placeholder is an error. A Label is fixed when the Program is written and can be read without running anything.
- A comparison sign is not a bound. `SUITS bravery < 0` is an error that suggests `BELOW`. In a Context a sign is a test that holds or doesn't; a bound is a fit, and its edge belongs to the range.
- A Label never changes a Mood. Only `SHIFT` does (*Shifts*, below).
- A long header wraps after any `,` (*Syntax*).

Where `SUITS` can go:

| Header | `SUITS` |
|---|---|
| `WHEN …`, `TO …` in a Playbook | yes |
| `GIVEN …`, `ELSE` under a Trigger | error |
| any Plan of a Director | error |

A Label on a Trigger applies to every Plan under it. `SUITS` never goes on a `GIVEN`: `GIVEN` siblings never compete, so there is nothing for it to choose between.

A Pick on a `GIVEN` uses the same comma (`GIVEN grudge(?foe, ?size) AND ?foe PLAYS peer, WEIGHT ?size:`); so does `, WITHOUT WAITING` on a Statement. Neither is a Label (*Matching*, *Actions and time*).

**Checks**

- An unknown Label keyword, or a Label twice on one header → `R14_01-unknown-or-repeated-label`
- A Propensity named twice in one Label, a band included → `R14_02-repeated-propensity`
- A name in `SUITS` that isn't a declared Propensity → `R14_03-undeclared-label-name`
- A Label value that isn't a Number literal or a percentage, or lies outside [-1, 1] → `R14_04-wrong-label-value` (the message keeps the writer's spelling: `110%` lies outside [-100%, 100%])
- `SUITS` on a `GIVEN` or `ELSE` → `R14_05-misplaced-suits`
- A Label on a Director's Plan → `R14_06-label-in-director`
- A comparison sign after a Propensity in `SUITS` (`SUITS bravery < 0`) → `R14_14-comparison-in-suits` (hint: write `BELOW n`, `ABOVE n` or `AT n`)
- Propensities joined with `AND` (`SUITS sympathy AT -0.5 AND bravery AT 0.8`) → `R14_12-retired-and-in-label` (hint: list them with `,`)

Spec: chapter 14, *Writing Labels*, *The Labels*, *Where Labels go*. Why a bound scores and never filters: ADR 0055.

## Suits alternatives

[`playbooks/noble_socializing.regia`](../showcase/playbooks/noble_socializing.regia)
```regia
# Three ways to take an insult. The Selection function picks the one that suits us.
WHEN insulted, FROM peer ?who, SUITS aggressiveness AT 0.8, bravery AT 0.6:
    DO stand_up
    SIGNAL insult_thrown(?who)

#@desc: Scowl, and remember it. Only at someone we already resent.
WHEN insulted, FROM peer ?who, SUITS sympathy AT -0.5:
    GIVEN grudge(?who, ?):
        SHIFT aggressiveness BY 0.3
        DO scowl_at(?who)
        PURSUE resent(?who)

# `?_who` names who we ignore, so that the three ways read alike.
WHEN insulted, FROM peer ?_who, SUITS sympathy AT 0.7:
    SHIFT aggressiveness BY -0.1
    DO laugh
```

By the rule for a Playbook the first Block would always win, and the Transpiler would warn that the third can never run. The `SUITS` Labels change that. When one Trigger Block for a Trigger in a Playbook carries `SUITS`, every Trigger Block for that Trigger in the Playbook is a Suits alternative. None shadows another. Every alternative whose Context holds goes to the Selection function, which picks one.

The scowl has a Context: it is an alternative only when the Guest already holds a grudge against whoever insulted it. Otherwise two alternatives are left. A hothead, brave and aggressive, fits the first and stands up, which Signals the insult and starts a duel. A noble high in sympathy laughs it off.

The second pair is in the duel:

[`playbooks/duelling.regia`](../showcase/playbooks/duelling.regia)
```regia
# Two ways to answer a challenge: the brave stand, the timid slip away.
WHEN challenged, FROM opponent, SUITS bravery ABOVE 0.4:
    DO stand_up
    DO pick_up_glove
    SIGNAL duel_accepted

WHEN challenged, FROM opponent, SUITS bravery BELOW -0.8:
    SHIFT sympathy BY -0.3
    DO walk_to(door)
    DO leave_hall                        # out of the banquet, and out of the Program
```

Both name one Trait with a bound, so the outcome can be read off the values. A Defender whose bravery is 0.4 or more fits the first perfectly, one at -0.8 or less the second. Between them the nearer bound wins, so the line falls at -0.2: a braver Defender accepts, a more timid one walks out. A Trait never changes, so a Guest answers every challenge of the evening the same way.

- An unlabelled alternative is neutral. It competes as if it suited every Propensity the labelled ones name at the neutral value, 0, as `AT 0`, whether they name it with `AT` or with a bound: the Plan for an Agent with nothing particular about it. Labelled and unlabelled Blocks may be mixed.
- With no `SUITS` on any of them, Trigger Blocks for one Trigger are not alternatives, and the first in the text wins.
- Alternatives are always separate Trigger Blocks, never `GIVEN` siblings.

What the language promises about the Selection function:

- It picks exactly one of the candidates it is given.
- It is only given candidates that nothing ranks above: Propensities never override precedence. A Suits alternative in a Playbook ranked lower than another candidate never reaches it.
- Where it leaves a tie, candidates that fit equally, the most recent wins. Among one Playbook's alternatives, which share its age, the first in the text wins.
- How it scores belongs to the Target: how Traits and current Moods are weighed, and how a fit over two Propensities compares with a fit over one. The three ways to take an insult name different sets of Propensities, and on VEsNA-Pro's `most_similar` strategy the score is the sum of the distances over the Propensities a Plan names, a bound counting the distance to its range. A run that uses the Selection function plays the same again only given the same Mood history.
- A Target with no Selection function takes alternatives in text order and unordered candidates by recency, and the Program gets one warning.
- A Program with no `SUITS` Label never calls it.

**Checks**

- `SUITS` on a Target with no Selection function → `R13_10-suits-without-selection-function` (warning, once per Program)
- A Label the Target doesn't support → `R14_08-unsupported-label` (warning, once per Program per Label)

Spec: chapter 13, *Suits alternatives inside a Playbook*, *What the language promises*; chapter 14, *Suits alternatives*, *Targets without Labels*. Why an unlabelled alternative is neutral: ADR 0033, and why at 0: ADR 0054.

## Shifts

[`playbooks/dining.regia`](../showcase/playbooks/dining.regia)
```regia
WHEN have_dinner FAILED:
    SHIFT sympathy BY -0.3
    DO complain
```

A Guest whose dinner failed comes out of it less sympathetic, and complains. `SHIFT` is the only way to change a Mood. A change that belongs to the whole Plan is written as its first Statement: it runs right after the Plan is chosen, before anything in the Body can fail.

Under a `GIVEN` chain, the Mood change goes in the Body of each `GIVEN` it belongs to:

[`playbooks/noble_socializing.regia`](../showcase/playbooks/noble_socializing.regia)
```regia
WHEN scandal(?victim), FROM peer ?speaker:
    GIVEN grudge(?victim, ?):
        DO snigger
    GIVEN grudge(?speaker, ?):
        SHIFT sympathy BY -0.1
        DO roll_eyes
```

Sniggering changes nothing; rolling our eyes at a speaker we resent costs a little sympathy. A `SHIFT` further down a Body runs only if the Body gets there:

[`playbooks/noble_socializing.regia`](../showcase/playbooks/noble_socializing.regia)
```regia
WHEN scandal(ME), FROM peer ?speaker:
    SHIFT sympathy BY -20%
    TELL 50% OF peer wronged(ME, ?speaker)
    PURSUE resent(?speaker)
```

- `SHIFT` is a Basic Action. It names Moods only, several with `,`: `SHIFT sympathy BY -0.2, aggressiveness BY 0.1`.
- Its amount is any Number Expression, Placeholders included, worked out when the Statement runs: `SHIFT sympathy BY ?size * -0.1`.
- The amount can be a percentage, with the `%` after the whole amount: `BY -20%`, `BY ?x%`, `BY (?n * 2)%`. A `%` inside it (`BY ?x * 10%`, `BY RANDOM(10%, 20%)`) is misplaced, and `BY RANDOM(10, 20)%` is a whole roll, one of 10%, 11%, … 20%. There is no leading `+`: `BY 10%`, never `BY +10%`.
- It applies at once, before the next Statement, whatever happens to the Plan afterwards. A Mood is kept within [-1, 1]: a shift that would take it past a bound leaves it at the bound.
- It is a Playbook Statement only.
- The `BY` of `SHIFT` is an amount. Everywhere else in Regia `BY` names who did something; this is the one exception (*Syntax*).

The header once carried Mood changes too, as a `SHIFTS` Label. That spelling is retired, so a Plan's header says only how it is chosen:

```regia
WHEN have_dinner FAILED, SHIFTS sympathy BY -0.3:   # error: retired; the hint moves it into the Body
    DO complain
```

The hint writes `SHIFT sympathy BY -0.3` as the Plan's first Statement. A `SHIFTS` on a Trigger over a `GIVEN` chain becomes a `SHIFT` first in every `GIVEN` and in the `ELSE`.

Shifts and Suits work on each other. A Guest who scowls at an insult gains 0.3 of aggressiveness, and one that laughs loses 0.1, so the way it takes the next insult has moved. Every hit taken in `Duelling` adds 0.1 to the aggressiveness the Guest carries back to the table. Two Playbooks that never name each other act on each other through a Mood.

Every Mood change is in the Trace (*Reading the order*).

**Checks**

- A name in `SHIFT` that isn't a declared Mood → `R14_03-undeclared-label-name`
- The same Mood twice in one `SHIFT` → `R14_11-repeated-mood-in-shift`
- Moods in a `SHIFT` joined with `AND` → `R14_12-retired-and-in-label`
- `SHIFT` in a Director → `R14_06-label-in-director`
- A `%` inside the amount → `R15_17-misplaced-percent-sign`
- A leading `+` (`BY +10%`) → `R04_09-unary-plus` (hint: drop the `+`)
- The retired `SHIFTS` Label → `R14_13-retired-shifts-label` (hint: write `SHIFT m BY n` as the Plan's first Statement)

Spec: chapter 14, *The `SHIFT` Statement*, *The retired `SHIFTS` Label*. Why only `SHIFT` changes a Mood: ADR 0053.

## Unordered Playbooks with Labels

[`plots/royal_banquet.regia`](../showcase/plots/royal_banquet.regia)
```regia
# Dining and NobleSocializing stay unordered on insulted: over dinner, temper decides
```

[`playbooks/dining.regia`](../showcase/playbooks/dining.regia)
```regia
# An insult over dinner. RoyalBanquet leaves this unordered with NobleSocializing: a mild Guest may just keep eating.
WHEN insulted, SUITS aggressiveness AT -0.5:
    GIVEN PURSUING have_dinner:
        DO sip_wine
```

During the feast a Guest holds two Playbooks with a Plan for `insulted`, and the banquet orders neither against the other. Candidates the relations leave unordered go to one Selection: each Playbook's Suits alternatives that can run, and each other Playbook's winning Trigger Block. An insulted Guest at dinner has three or four choices: stand up, scowl if it holds a grudge, laugh, or keep sipping its wine. A mild one is likely to keep eating. Once its dinner is over, the `Dining` Block has no Context that holds, and the choice is `NobleSocializing`'s alone.

- If any candidate carries `SUITS`, the unlabelled ones are neutral, as inside a Playbook. A Label in one Playbook is enough to bring its unordered rivals into the Selection.
- It makes no difference whether the candidates come from one Plot, from sibling Subplots or from two Stagings of one Subplot.
- Where the Selection function leaves a tie, the most recent wins: here `Dining`, given in `feast`, over `NobleSocializing`, given in `reception`.
- A Plot can't write Labels for the Playbooks it gives: only a Playbook's author can say what its Plans suit. The Plot still decides with `OVER`, which the Selection function never overrides.
- Fits written by authors who never saw each other's Playbooks can be compared, because every Propensity lies on the same scale, from -1 to 1.

A Plot once pooled two Playbooks with `A TIES B`. Unordered candidates now pool on their own, so the line says nothing that leaving it out doesn't. `TIES` is a retired spelling, and the word stays reserved so that its error can name the rewrite: delete the line, or write `OVER` where one side should win.

```regia
PRECEDENCE:
    Dining TIES NobleSocializing ON insulted     # error: retired; delete the line
```

A `TIES` gets only that error: no other check runs on what it names.

**Checks**

- `TIES` in a relation → `R13_13-retired-ties` (hint: delete it, or write `OVER`)
- `SUITS` on a Target with no Selection function → `R13_10-suits-without-selection-function` (warning)

Spec: chapter 13, *Candidates the relations leave unordered*, *The retired `TIES`*; chapter 14, *Suits alternatives*. Why: ADR 0056.

## Reading the order

With nothing written, each competition has a default:

| Competition | Winner | We hear |
|---|---|---|
| Two Trigger Blocks in one Playbook | the first in the text | a warning only if one can never run |
| Suits alternatives | the Selection function's pick | nothing |
| A Subplot and one of its parent's own Playbooks | the Subplot | a line in the conflict report |
| A Phase's Plan and a `DURING PLOT` Plan | the Phase's | a warning only if the Phase's always catches the Trigger |
| One Playbook given by two Plots | no competition: its best place counts | nothing |
| Two Playbooks given by the same Plot | the Selection function if either carries `SUITS`, else the most recently given | a line in the conflict report |
| Two sibling Subplots, or two Stagings of one Subplot | the Selection function if either carries `SUITS`, else the most recently started | a line in the conflict report |

In the source, the order on `scandal` is spread over two lines of `RoyalBanquet`, a default, and the missing `ELSE`s of two Playbooks. The conflict report puts it in one place. `regia explain <entry> precedence` lists, per Role and Trigger, every candidate, numbered by depth: 1 when nothing ranks above it, otherwise one more than the deepest candidate above it. Each line names the Plot that gives the Playbook, then the Plot whose relation or default puts it below, with that relation or default. Candidates that nothing orders against each other share an `unordered:` line that says how they are decided. Part of the banquet's reads:

```
Guest, scandal:
  1. Keeping_watch      (given by RoyalBanquet)
  2. NobleSocializing   (given by RoyalBanquet; RoyalBanquet: Keeping_watch OVER NobleSocializing ON scandal)
  3. Wagering           (given by HonorDuel; RoyalBanquet: SELF OVER HonorDuel ON scandal)
  default left out in RoyalBanquet: Poisoning over Keeping_watch (contradicts SELF OVER HonorDuel ON scandal, HonorDuel OVER Poisoning)
  default left out in RoyalBanquet: Poisoning over NobleSocializing (contradicts SELF OVER HonorDuel ON scandal, HonorDuel OVER Poisoning)
Guest, insulted:
  1. Dining             (given by RoyalBanquet)
  1. NobleSocializing   (given by RoyalBanquet)
  unordered: Dining, NobleSocializing   (SUITS -> Selection function, then most recent)
```

- A Playbook that holds two places, given by two Plots or under two parents, has one line per place.
- With no `SUITS` among them, an `unordered:` line ends `(most recent)`.
- A list alone couldn't show what is unordered: with `C OVER A` and B ordered against neither, B is unordered with A too, on another level.

A Trigger Block that always applies, with an `ELSE` or no Context, is marked as a full stop. The candidates it ranks above are marked unreachable, and those it is unordered against "may be shadowed": the Selection function or recency decides at runtime whether they run. Whether a Playbook stops a Trigger or lets it pass is written in that Playbook, by an author who can't see what comes after it. Adding `ELSE: DO sip_wine` to `NobleSocializing`'s gossip Plan would make `Wagering` unreachable and end the hushing in every duel, and the report is where that shows. There is no warning: stopping the Trigger is often what a Playbook means.

In a run, the Trace says which mechanism decided. A Plan's `plan` entry, when it had rivals, names them with `OVER` and says how it won with `BY`: `SUITS`, `PRECEDENCE`, `RECENCY`, or `DEFAULT` for a default that gave way. An Agent's Plan also says with `IN` which Staging's Giving it ran from, and so does each rival. A `SUITS` choice records the fit the Target reported for each candidate. A Guest that scowls at `noble_3`, once its dinner is over:

```
PLAN NobleSocializing: WHEN insulted GIVEN grudge(noble_3, ?) IN director:RoyalBanquet OVER NobleSocializing: WHEN insulted IN director:RoyalBanquet, NobleSocializing: WHEN insulted IN director:RoyalBanquet BY SUITS
MOOD aggressiveness 0.2 -> 0.5 BY SHIFT
```

- The three Blocks read alike, and the entry's `at` field, the source location, tells them apart.
- The scowl's `SHIFT` is its first Statement, so its `mood` entry, `MOOD <mood> <old> -> <new> BY SHIFT`, comes right after the `plan` entry.
- `RECENCY` appears only when no candidate carried `SUITS`. When the best fits are equal and recency breaks the tie, the entry still says `SUITS`, and the equal fits show the tie.
- A `RECENCY` choice can be read back from the Trace alone: within one Staging by the order of the Agent's `GIVE` lines, between Stagings by their `STAGING … STARTED … BY <parent> #<start>` lines.
- A Block that fell through was never a candidate, so it is not a rival. The knight who hushes a speaker writes a `plan` entry for `Wagering` with no `OVER`.
- `GIVEN` siblings are not rivals either: the entry shows the `GIVEN` that ran.

Spec: chapter 13, *Defaults*, *Transpiler checks* (the conflict report); chapter 34, *Why a Plan ran*; chapter 23, for `regia explain`.

## How this combines with…

### Plans

Falling through is the mechanism precedence works with. A Playbook that should give way is written with a Context and no `ELSE`; one with an `ELSE` stops the Trigger for everything ranked below it. `GIVEN` siblings are tried before any other Trigger Block is looked at. (*Plans*)

### Matching

A Pick is looked at only after its `GIVEN` holds, and the Plan is already chosen. `LOWEST ?size` in `Scheming` decides whose cup is poisoned, never whether `Scheming` or `NobleSocializing` runs. A `WEIGHT` on a `GIVEN` or an `OPTION` is not a Label and has nothing to do with Propensities. (*Matching*)

### Randomness

The Selection function is not one of the language's draws. A Guest whose Moods don't move takes every insult the same way; the chance is one step earlier, in the `RANDOM` values that made one noble braver than another. Variety by temperament is a `SUITS` Label, variety by chance is `RANDOMLY`. (*Randomness*)

### Goals and Failure

Recipes compete like any other Plan, and `ON have_dinner` names them in a relation. Only the end of the order differs: a Cue nobody takes is dropped, a Goal nobody takes fails. A recipe that falls through doesn't fail the Goal while a recipe in another Playbook the Agent holds is still to come. Regia never retries: a chosen Plan that fails doesn't pass the Trigger on. (*Goals and Failure*)

### Playbooks and Roles

A relation says nothing about when. `farewell` takes `NobleSocializing` away from the Guests, and from then on a knight's `scandal` has one candidate fewer and the relation orders nothing. A Playbook held through several Givings competes from each, and its best place counts. Given again by the same Staging, it becomes the most recent. (*Playbooks and Roles*)

### Subplots and Stagings

Every Guest in the hall when a duel starts is one of its Spectators, so while a duel is on nearly the whole hall holds `Wagering`, and gossip about strangers is hushed. When the duel ends its Givings go, and the same gossip is dropped again. (*Subplots and Stagings*)

### When an Agent leaves

A Suits alternative can end in an Agent leaving. A Defender with low bravery walks out on the challenge, `Defender EMPTIED` ends the duel with `duel_abandoned`, and the banquet has one Guest fewer to count. A Trait set in Instancing decides whether a duel ever reaches `betting`. (*When an Agent leaves*)

### Messages

A Message is delivered to an Agent, whichever Playbooks it holds. `scandal`, told to `EVERYONE`, reaches Plans in three Playbooks, and the Plots that gave them decide which one runs. (*Messages*)

### Instancing

`noble` and `hothead` play the same Role and hold the same Playbooks. They differ only in Propensity values, so Suits alternatives are where two kinds of one Role behave differently. The Jason Target's `strategy` setting chooses how VEsNA-Pro's Selection function picks. (*Instancing*)

### The Transpiler

Precedence is worked out at build time: cycles, relations that name nothing or order nothing, and the conflict report all come from the build. What the relations leave open is decided at runtime, by Propensities and recency, so a rename never changes behaviour. (*The Transpiler*, *The Visual Editor*)

### Jason: Givings and Precedence

Jason would take the first applicable plan in the order its files were loaded. The Build never relies on that. Each Giving carries its place in the tree of Plots, with what ranks above it at each step, and a number for its age; each plan carries an annotation with its Playbook and item. The Agent's `selectOption` keeps the candidates nothing ranks above, puts the most recent first, and hands them to VEsNA-Pro's temper selection if any carries `temper`, or else takes the first. `SUITS` becomes a `temper` annotation, a bound a `below` or `above` term inside it, and `SHIFT` a call to `regia.shift`. (*Jason: Givings and Precedence*)
