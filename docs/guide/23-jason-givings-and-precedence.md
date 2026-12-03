# Jason: Givings and Precedence

A knight sits at the banquet holding `Keeping_watch` three times over: from its Guard setup, from `Poisoning` as a Watchman, and once more as the winner of a duel. It holds `NobleSocializing` and `Dining` as a Guest, and `Wagering` while it watches a duel. A noble spreads gossip, and the knight has a Plan for `scandal` in three of those Playbooks. This chapter goes through how the Jason Target keeps track of what an Agent has been given, how giving and taking away travel between Director and Agent, what stops when a Playbook goes, and how `selectOption` picks the one plan that runs.

| We write | The Build gets |
|---|---|
| a Playbook an Agent can be given | its plans in the Agent's files from the start, each behind a guard |
| `ASSIGN`, a Role setup's `ASSIGN` | a `regia_give` message, and a `regia_given` belief on the Agent |
| `REMOVE`, a Phase left, a Staging ending | `regia_take`, `regia_set_aside`, `regia_take_phase` or `regia_end_staging`, and a closing on the Agent |
| a Playbook Role, `PLAYS`, `FROM host` | `regia_plays`, read through every Giving the Agent holds |
| `WHEN ASSIGNED`, `WHEN REMOVED` | plans for `regia_assigned(p)` and `regia_removed(p)` |
| `PRECEDENCE` | tables worked out at build time, a `Rank` and an age on each Giving, an annotation on each plan |
| which plan runs | `selectOption` in `regia.RegiaAgent` and `regia.DirectorAgent` |

No Transpiler exists yet, so every line of ASL below was put together by hand from the spec. Plan labels are `regia_plan__<owner>__<n>`, and their numbers mean nothing here. How a Plan's Body becomes ASL is in *Jason: Plans and Goals*; the Role files and their includes are in *Jason: the Build*; what a Director does with Phases and Stagings is in *Jason: Directors and Stagings*.

## Plans are compiled in

[`plots/royal_banquet.regia`](../showcase/plots/royal_banquet.regia)
```regia
DURING reception:
    WHEN ENTERED:
        ASSIGN NobleSocializing TO Guest, MAPPING Guest AS peer
```

A noble's Role file includes `NobleSocializing.asl` from the start (*Jason: the Build*). When the reception begins, nothing is loaded. The noble gets one belief saying the Playbook is given, and from then on the Playbook's plans pass their guard.

- An Agent's files hold every Playbook it can be given in its lifetime. Giving never adds plans and taking away never removes them.
- The Jason Target never uses `.add_plan`, `.remove_plan`, `tellHow` or an `.include` at runtime. Plans added at runtime would merge with equal plans of other Playbooks, go to the end of the plan library, race with the Director's next message, and pick up values from the Director's variables.
- Compiled-in plans behave the same in every run, and we can read them in the Build's files.
- The cost: a Playbook that isn't given still has its plans looked at for every event that matches their trigger. The guard rejects them with one belief test.

Spec: chapter 29, *Plans are compiled in, Givings switch them on*. For what a Role file includes, chapter 28 and chapter 29, *Which Playbooks a Role file includes*.

## The guard

[`playbooks/keeping_watch.regia`](../showcase/playbooks/keeping_watch.regia)
```regia
WHEN scandal(?), FROM ?speaker:
    GIVEN on_duty AND (NOT seat(?) OR NOT hungry):   # standing guard, or seated and not thinking of food
        DO watch(?speaker)
    # no ELSE: a hungry knight at the table leaves gossip to NobleSocializing
```

```asl
@regia_plan__keeping_watch__2[regia_rank(keeping_watch, when(scandal), 0)]
+scandal(_)[source(Speaker)]
    : regia_is_given(keeping_watch)
      & regia_from_agent(Speaker)
      & on_duty & (not seat(_) | not hungry)
   <- regia.act("watch", watch(Speaker)).
```

Every plan generated from a Playbook starts its context with a test that the Playbook is given, the rule `regia_is_given(p)` of `regia/agent.asl`, which holds when some `regia_given(p, …)` belief exists. It comes first, so our Context is never evaluated for a Playbook the Agent doesn't hold. A servant's files hold this plan too, since `Keeping_watch` reaches every Role, and for a servant who never won a duel the test fails at once.

The guard covers our Plans, their ending Plans and the plans of the Playbook's Local Goals. Three kinds of plan are guarded differently:

| Plan | Its guard |
|---|---|
| `WHEN g DROPPED`, `WHEN g ENDED` in P | `regia_given_or_closing(p, Closing)`: given, or the drops of a closing of P |
| `WHEN REMOVED` in P | none: only a closing of P raises `regia_removed(p)` |
| the generated `-!g` of a Goal | none: it lives in `goals.asl`, belongs to no Playbook, and a `-!g` whose context fails would drop the whole intention |

[`playbooks/dining.regia`](../showcase/playbooks/dining.regia)
```regia
WHEN have_dinner ENDED: SIGNAL finished_eating
```

```asl
regia_is_given(P) :- regia_given(P, _, _, _, _, _, _).                                 // in regia/agent.asl
regia_given_or_closing(P, C) :- regia_is_given(P) | regia_closing(C, P, _, _, _, _, _, _).

@regia_plan__dining__11[regia_rank(dining, ended(have_dinner), 0)]
+!regia_ended(have_dinner, _, _, Regia_closing)
    : regia_given_or_closing(dining, Regia_closing)
   <- ?regia_directors(dining, Regia_to__1); regia.send(Regia_to__1, signal, finished_eating).
```

`Regia_closing` is the ending goal's last argument: `none` for an ordinary ending, the closing's id for an ending a take hands to its closing. A `regia_closing` belief never has `none` as its id, so the second half of `regia_given_or_closing` admits exactly the drops of a closing of `Dining`, and nothing else.

Spec: chapter 29, *The guard*. For the ending goals, chapter 40.

## The Giving record

Each Giving an Agent holds is one belief:

```
regia_given(Playbook, Director, Target, Rank, Bindings, Until, Seq)
```

| Argument | Holds |
|---|---|
| `Playbook` | the Playbook's Jason name: `nobleSocializing` |
| `Director` | the giving Director's Jason agent name, taken from the message's `source`. It is also the Staging's identity: each Staging is a Director agent of its own |
| `Target` | `role(guest)` for a Giving to a Role, whole, counted, with `EXCEPT` or from a Role setup; `role(cast)` for `CAST` in the same forms; `agent(Name)` for a Giving to `?who` |
| `Rank` | where this Giving ranks: a path of steps from the Root Plot down, each naming a member of a Plot and what ranks above it (*The Rank of a Giving*, below) |
| `Bindings` | one `bind(Role, Binding)` per Playbook Role: `live(PlotRole, Except)` for a whole-Role Mapping, `fixed([…])` for a counted pick or `MAPPING ?who` |
| `Until` | `staging` for a Giving that lasts until taken away or the Staging ends; `phase(feast)` for one made for a Phase, by the Phase's setup or with `UNTIL EXITED` |
| `Seq` | the Giving's age: the Agent's own count of the Givings it has received, from `regia_given_seq(N)`, taken when the Giving arrives. A larger `Seq` is more recent |

The knight `percival`, late in the feast, with `Poisoning` running and a duel won:

```asl
regia_given(courtesy, regia_director__royalBanquet, role(cast),
            [pb(courtesy, on([honorDuel, poisoning], [when(scandal)-[]]))],
            [bind(host, live(host, []))], staging, 1).
regia_given(keeping_watch, regia_director__royalBanquet, role(guard),
            [pb(keeping_watch, on([honorDuel, poisoning], [when(scandal)-[]]))],
            [], staging, 2).
regia_given(nobleSocializing, regia_director__royalBanquet, role(guest),
            [pb(nobleSocializing, on([honorDuel, poisoning], [when(scandal)-[keeping_watch]]))],
            [bind(peer, live(guest, []))], staging, 3).
regia_given(dining, regia_director__royalBanquet, role(guest),
            [pb(dining, on([honorDuel, poisoning], [when(scandal)-[]]))],
            [bind(waiter, live(servant, []))], phase(feast), 4).
regia_given(keeping_watch, regia_director__poisoning, role(watchman),
            [st(poisoning, 1, on([honorDuel], [when(scandal)-[honorDuel, courtesy, hosting, keeping_watch,
                                                               nobleSocializing, dining, serving]])),
             pb(keeping_watch, [])],
            [], staging, 5).
regia_given(keeping_watch, regia_director__royalBanquet, agent(percival),
            [pb(keeping_watch, on([honorDuel, poisoning], [when(scandal)-[]]))],
            [], staging, 7).
```

- `Courtesy` comes from the `CAST:` setup. Its `host` is filled by the Plot's `Host` by name, which is a whole-Role binding like any `MAPPING Host AS host`.
- `Dining` comes from `feast`'s Guest setup, so it carries `phase(feast)`. `NobleSocializing` was given in a `WHEN ENTERED` of `reception` with no `UNTIL EXITED`, so it carries `staging` and outlasts the reception.
- `Keeping_watch` has no Roles, so its `Bindings` is `[]`.
- The last line is `ASSIGN Keeping_watch TO ?winner`. It sits next to the Guard setup's Giving, same Playbook, same Director, another Target. `REMOVE Keeping_watch FROM Guard` would leave it, and `REMOVE Keeping_watch FROM ?winner` would take only it.
- The `Seq`s follow the order the knight received its Givings: the `CAST` setup, then the Guard setup, at the start; `reception`; `feast`'s setup; `Poisoning`'s Watchman setup. The missing 6 was the duel's `Duelling`, taken when the duel ended.

There is no Giving id. A Giving is told apart by Playbook, Director, Target and `Until`:

- The same `ASSIGN` running again with the same bindings makes the same belief: only its `Seq` changes, so giving a Playbook again makes it the most recent. Givings that differ only in bindings or rank are two beliefs, and add up.
- `Seq` is an age, not an identity. Nothing matches on it: taking away, setting aside and every reader ignore it, and only `selectOption` reads it.
- Taking away matches on Playbook, Director and Target, and removes every match at once. That is what `REMOVE` means.
- `Until` is an argument and not an annotation. Jason merges the annotations of equal literals, so a Plot-long Giving and an identical `UNTIL EXITED` one would become one belief, and leaving the Phase would take both.
- A target "that includes `Guest`" is `role(guest)`, or `role(cast)` while the Agent plays `Guest` in that Director's cast. `agent(Name)` never includes a Role.
- A Role's `EXCEPT` isn't in the record. An Agent left out never gets the Giving, and the Director's standing record keeps the list (*Jason: Directors and Stagings*).

Spec: chapter 29, *The Giving record*. For the cast copy's functor, chapter 28.

### Givings set aside

[`plots/royal_banquet.regia`](../showcase/plots/royal_banquet.regia)
```regia
WHEN Poisoning FINISHED WITH poisoner_caught(?culprit):
    REMOVE NobleSocializing FROM Guest ?culprit
    ASK ?culprit TO take_leave       # led out of the hall
```

`REMOVE … FROM Guest ?who` takes one Agent out of Givings that go on for every other Guest, and `ASSIGN … TO Guest ?who` gives it back with the same bindings. The Director doesn't keep counted Givings or setup Givings, so the Agent keeps what it lost, unchanged, in a second belief:

```
regia_aside(Playbook, Director, Target, Rank, Bindings, Until, Seq)
```

- `regia_set_aside` moves every matching `regia_given` to `regia_aside`, unchanged. `regia_restore` moves them back with a new `Seq`: giving back is an `ASSIGN` made now, so the restored Giving is the most recent.
- The guard and every reader ignore `regia_aside`. The caught Poisoner had one Giving of `NobleSocializing`; with it set aside, the Playbook closes as on any take, and `REMOVED` fires. Restoring it fires `ASSIGNED`.
- A full take clears what was set aside too: `REMOVE … FROM Guest`, `REMOVE … FROM CAST`, the Phase being left, the Staging ending. After those there is nothing left to give back.
- An Agent that leaves is dropped from the `fixed` lists of `regia_aside` as from those of `regia_given`.

Spec: chapter 29, *Givings set aside*. For the language, chapter 15, *Taking a giving from one Agent*, *Giving it back*.

### The cast copy

A whole-Role binding is live: `TELL host greeting` reaches whoever plays `Host` in that Staging when the Statement runs. So every Agent holding a Giving from a Staging keeps a copy of that Staging's cast, as `regia_cast(Director, Role, Agent)`, the functor the Director uses for its own record.

- The Director sends its cast to an Agent before the first Giving it sends that Agent. Jason keeps one sender's messages in order, so the copy is there when the Giving arrives.
- The copies are kept up to date as Agents leave (*Jason: Directors and Stagings*).
- Asking the Director at every send would be slow and would block the Plan. Relaying Messages through the Director would make the Director the Sender, and break `FROM` and the per-sender order of Messages.

Spec: chapter 29, *The cast copy*. For the message that carries it, chapter 30.

## Messages between Director and Agent

The Director gives and takes away with `achieve` messages. The Agent handles each with a fixed `[atomic]` plan in `regia/agent.asl`, so no other event is handled halfway through one.

```asl
// RoyalBanquet's Director, entering reception, for each Agent playing Guest
.send(noble_1, achieve,
      regia_give(nobleSocializing, role(guest),
                 [pb(nobleSocializing, on([honorDuel, poisoning], [when(scandal)-[keeping_watch]]))],
                 [bind(peer, live(guest, []))], staging))

// the Agent, in regia/agent.asl
@regia_give[atomic]
+!regia_give(P, T, R, B, U)[source(D)] : regia_playbook(P)
   <- // S is the next number of regia_given_seq(N)
      // an identical regia_given(P, D, T, R, B, U, _) is replaced: only its Seq changes
      +regia_given(P, D, T, R, B, U, S)
      // if P was neither held nor closing just before: !!regia_assigned(P)
+!regia_give(P, _, _, _, _)[source(D)]
   <- // Trace warning: P isn't in this Agent's files; the Giving is ignored
```

- `regia_give` carries the record without the Director. The Agent adds `D` from `source`, so no argument can make a Giving look as if another Director made it.
- `regia_playbook(P)` is the Role file's list of the Playbooks it includes. A `regia_give` for any other Playbook is a Transpiler bug, not our error: the Agent writes a Trace warning and ignores it.
- A Playbook given twice keeps both Givings, and each competes on its own (*Leaves*, below).
- The age follows the order the Givings were made. Jason keeps one sender's messages in order and handles messages and events first in, first out, and `regia_give` is atomic. So the `ASSIGN`s of one Body get their `Seq` in text order, the last one the most recent, with nothing extra sent. An agent class that overrode `selectMessage` or `selectEvent` would break this.

The take-away plans, in outline:

| Message | The Agent |
|---|---|
| `regia_take(P, role(R))` | removes every `regia_given` and `regia_aside` of P from `D` whose Target includes R |
| `regia_take(P, agent)` | removes every `regia_given` of P from `D` with Target `agent(Me)`; nothing matched is a warning |
| `regia_take(P, all)` | removes every Giving of P from `D`, any Target |
| `regia_set_aside(P, R)` | moves every `regia_given` of P from `D` whose Target includes R to `regia_aside`; nothing moved is a warning |
| `regia_restore(P, R, Resent)` | moves those `regia_aside` back; nothing moved, with `Resent` false, is a warning |
| `regia_take_phase(Ph)` | removes every `regia_given` and `regia_aside` from `D` with `Until` `phase(Ph)` |
| `regia_end_staging` | removes every `regia_given` and `regia_aside` from `D`, and `D`'s cast copy |

Each plan that can take an Agent's last Giving of a Playbook goes on into a take step (*Taking a Playbook away*, below).

### What each Director Statement sends

| Statement | Sent to | Message |
|---|---|---|
| `ASSIGN P TO Guest`, whole Role | each Agent playing `Guest` in the Staging | `regia_give(p, role(guest), …)` |
| `ASSIGN P TO Guest EXCEPT Guard, ?who` | each Agent playing `Guest`, not `Guard`, not `?who` | `regia_give(p, role(guest), …)` |
| `ASSIGN P TO CAST`, the `CAST` setup's `ASSIGN P` | each cast Agent, once | `regia_give(p, role(cast), …)` |
| `ASSIGN P TO 2 OF Guest` | each picked Agent | `regia_give(p, role(guest), …)` |
| a Role setup's `ASSIGN P` | the Agent starting in the Role | `regia_give(p, role(guest), …)` |
| `ASSIGN P TO ?who` | that Agent | `regia_give(p, agent(who), …)` |
| a kind's or an individual Agent's `ASSIGN P` | that Agent, from the Root Director | `regia_give(p, agent(a), …, staging)` |
| `REMOVE P FROM Guest` | each Agent in the Staging's cast | `regia_take(p, role(guest))` |
| `REMOVE P FROM CAST` | each Agent in the Staging's cast | `regia_take(p, all)` |
| `REMOVE P FROM ?who` | that Agent | `regia_take(p, agent)` |
| `REMOVE P FROM Guest ?who` | that Agent, if it plays `Guest` | `regia_set_aside(p, guest)` |
| `REMOVE P FROM CAST ?who` | that Agent | `regia_take(p, all)` |
| `ASSIGN P TO Guest ?who` | that Agent, if it plays `Guest` | any resent `regia_give`, then `regia_restore(p, guest, Resent)` |
| leaving a Phase | each Agent in the Staging's cast | `regia_take_phase(feast)` |
| a Staging ending | each Agent in its cast | `regia_end_staging` |

- `Until` is `phase(feast)` for a Giving from `feast`'s setup, or with `UNTIL EXITED` in a `DURING feast` Plan. Everything else is `staging`.
- `REMOVE NobleSocializing FROM Guest` at `farewell` goes to the whole cast, the king and the servants included. The Director doesn't track who holds what, so each Agent removes whatever matches in its own record, and a servant finds nothing. A take to a Role that matches nothing is not a warning.
- `REMOVE P FROM Guest` takes a Guest's `role(guest)` Givings and its `role(cast)` ones: a Giving to `CAST` narrows, and goes on for the others.
- Only the Agent knows what it holds, so the Agent writes the warnings for a `REMOVE … FROM ?who` that takes nothing, a `FROM Guest ?who` with nothing to set aside, and an `ASSIGN … TO Guest ?who` with nothing to give back. When `?who` doesn't play `Guest`, the Director writes them and sends nothing.
- `Resent` is `true` when the Director has just resent a standing Giving whose written `EXCEPT` left `?who` out. That Giving arrived first, by per-sender order, so the Agent has nothing to warn about.
- Every send goes through `regia.send`, which catches a recipient that has left and writes a Trace entry.

> **In 2.0** a standing Giving reaches Agents that join later: the Director replays its setups and its standing record to each joiner in the order the Staging made them, so the joiner ranks them as the members do. Spec chapter 30, *Joining*. In 1.5 nobody joins, and the standing record serves only `REMOVE` and giving back.

**Checks**

- A `regia_give` for a Playbook the Agent's files don't hold → `T29_01-give-of-missing-playbook` (Trace warning, a Transpiler bug)
- A `REMOVE` naming one Agent that takes nothing → `T15_05-remove-takes-nothing` (Trace warning)
- An `ASSIGN P TO <Role> ?who` with nothing to give back → `T15_06-assign-lifts-nothing` (Trace warning)
- An `EXCEPT ?who` whose Placeholder holds no Agent → `T15_04-except-placeholder-not-agent` (Trace warning, on the Director)
- A Giving or Mapping to an Agent who has left → `T20_01-giving-after-leaving` (Trace warning, on the Director)

Spec: chapter 29, *Messages between Director and Agent*, *What each Director Statement sends*. For the standing record and giving back, chapter 30; for a Staging's end, chapter 31.

## Reading the record

Every reader goes through one rule in `regia/agent.asl`, which holds for each Giving in effect:

```asl
regia_holds(P, D, T, R, B, U, S) :- regia_given(P, D, T, R, B, U, S).
regia_holds(P, D, T, R, B, U, S) :- regia_closing(_, P, D, T, R, B, U, S).
```

`regia_closing` is a closing's snapshot of the Givings it took (*The closing*, below). Outside a closing the two are the same. Inside one, a closing Plan speaks through the Givings as they were just before the take. Only the guard reads `regia_given` directly.

### Who plays a Playbook Role

[`playbooks/dining.regia`](../showcase/playbooks/dining.regia)
```regia
WHEN served(?dish), FROM waiter:
    GIVEN sated:
        DO push_away(?dish)
    ELSE:
        RECORD on_plate(?dish)
```

```asl
regia_plays(P, R, A) :-
    regia_holds(P, D, _, _, B, _, _) & .member(bind(R, X), B) &
    ( X = live(cast, Ex) & regia_cast(D, _, A) & not regia_excepted(D, Ex, A)
    | X = live(PR, Ex) & PR \== cast & regia_cast(D, PR, A) & not regia_excepted(D, Ex, A)
    | X = fixed(L) & .member(A, L) ).

regia_excepted(_, Ex, A) :- .member(agent(A), Ex).
regia_excepted(D, Ex, A) :- .member(role(XR), Ex) & regia_cast(D, XR, A).
```

`FROM waiter` is `regia_plays(dining, waiter, S)` on the Sender. The Guest's `Dining` Giving binds `waiter` to `live(servant, [])`, so a servant counts if the banquet's cast copy says it plays `Servant` at the moment the Cue arrives.

- `A` plays `R` if any Giving of P binds `R` to it: the rule is the union over every Giving.
- It leaves the Agent itself in. `TELL` leaves it out where it collects its recipients; `PLAYS` doesn't.
- It can hold for one Agent more than once, through two Givings or a knight's two Roles. Every reader collects with `.setof`, or tests a bound `A`, so nobody is counted twice.
- Generated code never reads `bind` itself. A new kind of binding changes this rule and nothing else.

### `EXCEPT` in a binding

A whole-Role binding always carries a list, `[]` when nobody is left out. In a variation of the reception where the Guards are no one's peers:

```regia
ASSIGN NobleSocializing TO Guest, MAPPING Guest EXCEPT Guard AS peer
```

the binding is `bind(peer, live(guest, [role(guard)]))`, and with `EXCEPT Guard, ?who`, `live(guest, [role(guard), agent(noble_3)])`.

- A `role(guard)` item is read live, from the same cast copy as the Role it narrows.
- An `agent(…)` item is the Agent the Placeholder held when the Statement ran. The Director writes the name in. A Placeholder holding no Agent is left out of the list, with a warning, and the rest of the list still applies.
- A counted Mapping with `EXCEPT` is drawn by the Director from what is left, and arrives as `fixed`.

### What reads it

| We write, in Playbook P | The Infrastructure reads |
|---|---|
| any Plan of P runs | the guard, `regia_is_given(p)` |
| `SIGNAL c` | `regia_directors(p, L)`, each distinct Director in `regia_holds(p, D, …)`, then one `regia.send` to the list |
| `TELL host f` | `regia_audience(p, host, L)`, the Role's union without the Agent itself, then one `regia.send` to the list |
| `TELL 2 OF host f`, `ASK 50% OF host TO g` | the same pool, drawn by the Infrastructure plan `regia_draw` each time the Statement runs |
| `?x PLAYS host`, `ME PLAYS host` | `regia_plays(p, host, X)`, the Agent itself left in |
| `FROM host` | `regia_from_role(p, host, S)`, which is `regia_plays(p, host, S)`, on the Sender |
| `FROM DIRECTOR` | `regia_from_director(p, S)`, which is `regia_holds(p, S, _, _, _, _, _)`, on the Sender |
| precedence | `Rank` and `Seq` from `regia_holds`, each Giving one leaf (*`selectOption` in Agents*, below) |

> **In 2.0** a Quota Trigger over `host` in P counts against `regia_plays(p, host, _)`, and P starts counting as soon as it is given. Spec chapter 18 and chapter 33, *Quota counts*. A 1.5 Build has no Quota Triggers.

Spec: chapter 29, *Reading the record*. For the Body's side of each row, chapter 39.

## Opening: `ASSIGNED`

[`playbooks/dining.regia`](../showcase/playbooks/dining.regia)
```regia
WHEN ASSIGNED:
    IF hungry:
        PURSUE have_dinner, WITHOUT WAITING
    ELSE:
        SIGNAL finished_eating           # not hungry tonight: nothing to count on
```

```asl
@regia_plan__dining__1[regia_rank(dining, assigned, 0)]
+!regia_assigned(dining)
    : regia_is_given(dining)
   <- if (hungry) {
          regia.trace(goal, info, "", [goal(have_dinner), event(pursued)], Regia_pursuit__1); !!have_dinner[regia_pursuit(Regia_pursuit__1)]
      } else {
          ?regia_directors(dining, Regia_to__1); regia.send(Regia_to__1, signal, finished_eating)
      }.
```

`ASSIGNED` fires when the Agent goes from holding no Giving of P to holding one. `regia_give` and `regia_restore` look, before they add, at whether P is held or closing:

| Before the Giving | What happens |
|---|---|
| P was held | nothing fires. `ASSIGN Keeping_watch TO ?winner` for a Guard is one more belief |
| P was neither held nor closing | the atomic plan posts `!!regia_assigned(p)`, which runs on a new intention once the atomic plan ends |
| P was closing | nothing is posted. The closing runs `ASSIGNED` as its last step, after `REMOVED` |

When `feast` begins, `Dining` reaches a Guest, `ASSIGNED` runs on its own intention, and `PURSUE have_dinner, WITHOUT WAITING` starts yet another.

- A Playbook taken and given again by one `ENTER`, because the Phase is entered again, closes and then opens: `REMOVED`, then `ASSIGNED`. Its other Plans run as soon as the new Giving is in, next to the closing Plans. Only `ASSIGNED` waits.
- `agent.asl` holds a `regia_noop` plan for `regia_assigned(_)` and one for `regia_removed(_)`, so a Playbook with neither Plan needs nothing. It also holds a `-!` catcher for each, which writes the failing Plan's cause entry and succeeds.

Spec: chapter 29, *Opening: `ASSIGNED`*. For the `regia_noop` plans, chapter 40.

## Taking a Playbook away

[`plots/royal_banquet.regia`](../showcase/plots/royal_banquet.regia)
```regia
WHEN finished_eating, FROM Guest ?g:
    RECORD finished(?g)
    IF COUNT(finished(?)) * 4 >= COUNT(? PLAYS Guest) * 3:     # three Guests in four
        ENTER farewell
```

Three Guests in four have finished, and the banquet enters `farewell`. The Guests who are still eating lose `Dining`, which was given for `feast`.

Removing a Giving removes its record. If the Agent still holds another Giving of P, nothing else happens: P's Plans go on, with the bindings of the Givings that are left. When the last Giving of P goes, P closes. A Playbook on an Agent is always in one of three states: given, closing, or not given.

### The take step

Each atomic plan that can take a last Giving is a take step. Leaving `feast` takes `Dining` from a Guest, and could take several Playbooks at once from an Agent that had several for the Phase. With `Ps` the Playbooks that lost their last Giving, still inside the atomic plan:

1. Snapshot the Givings. Each removed `regia_given` of a Playbook in `Ps` becomes `regia_closing(C, P, D, T, R, B, U, S)`, keeping its age. Removed `regia_aside` records are not kept: they were not in effect. A Playbook that keeps another Giving isn't in `Ps`, and its removed records are just deleted.
2. Stop the Playbooks' running Plans: `regia.stop_playbook(C, Ps)`.
3. Start the closing: `!!regia_close(C, Ps, Steps)`.

`C`, the closing's id, is the `seq` of the first `giving` entry the step writes, as a Pursuit's id is the `seq` of its `PURSUED` entry.

> **In 2.0** the take step also clears the Playbook's Quota counts, between stopping its Plans and starting its closing. Spec chapter 29, *The take step*, and chapter 33. A 1.5 Agent keeps no counts.

### Stopping the Plans: `regia.stop_playbook`

`regia.stop_playbook` is `regia.drop`'s walker, starting from the Playbook's frames instead of a `+!g` frame:

1. Find every intention holding a frame of a Playbook in `Ps`, by the first argument of its `regia_rank` annotation: running, suspended or waiting. Skip the steps of a closing of the same Playbook: those Plans run to their end, even when the Playbook was given back and is taken again.
2. Take each intention whole, as a `DROP` does. Every goal frame on it is dropped, a still-given Playbook's included, and what waited on a dropped Goal is dropped too. In the intention of another closing, only the frames above its `regia_close` frame are taken, and that closing goes on with its next step.
3. Call off a `DO` the intention is waiting on.
4. Write the Trace: each Pursuit stopped writes `GOAL … DROPPED` `because:` the take's `giving` entry; a `WHEN` Plan at the bottom writes `plan … stopped`, at `info`.
5. Remove the intentions.
6. Hand back the endings: for each removed intention, `regia_dropped` then `regia_ended` per goal frame, innermost first, intentions in the order Jason created them. They go into the closing's `Steps`, not onto new intentions as a `DROP`'s do.

`have_dinner` was started `WITHOUT WAITING` from `ASSIGNED`, so it is the bottom of its own intention, and its recipe is a plan of `Dining`. The walker finds it, while it waits for a plate or while the Guest eats, and stops it. This is also how Local Goals go: their recipes are only in their Playbook, so whatever runs them is found.

### The closing

`regia_close(C, Ps, Steps)` is an Infrastructure plan of `agent.asl`. It runs on one intention, in order:

1. the endings `regia.stop_playbook` handed back;
2. `regia_removed(p)` for each P in `Ps`, in name order;
3. removing every `regia_closing(C, …)`;
4. `regia_assigned(p)` for each P in `Ps` that is held again, in name order.

```mermaid
sequenceDiagram
    participant D as RoyalBanquet's Director
    participant A as noble_1, take step [atomic]
    participant C as noble_1, closing intention
    D->>A: regia_take_phase(feast)
    Note over A: regia_given(dining, …, phase(feast)) → regia_closing(C, dining, …)<br/>regia.stop_playbook: have_dinner's intention removed
    A->>C: !!regia_close(C, [dining], Steps)
    Note over C: regia_dropped(have_dinner, …, C): push the plate away
    Note over C: regia_ended(have_dinner, …, C): SIGNAL finished_eating
    C->>D: finished_eating (unheard in farewell)
    Note over C: regia_removed(dining): no Plan, regia_noop
    Note over C: remove regia_closing(C, …)
```

The closing is that intention, and the Playbook is closing from the take step until it ends. Running the steps one after the other is what keeps the language's order, each drop's `DROPPED` and `ENDED`, then `REMOVED`. A `WAIT` in one closing Plan delays the steps after it.

[`playbooks/dining.regia`](../showcase/playbooks/dining.regia)
```regia
# Full before the plate is empty: push away what is left.
WHEN have_dinner DROPPED:
    FOR EACH on_plate(?dish):
        DO push_away(?dish)
        FORGET on_plate(?dish)
```

- The endings in `Steps` carry `C`, so `Dining`'s `DROPPED` and `ENDED` plans pass their guard through `regia_closing(C, dining, …)`. Any other ending of `Dining`'s Goals while it closes carries `none` and finds no plan of `Dining`.
- A closing Plan is an ordinary Plan. A `PURSUE` in it of a Goal whose only recipe is in the closing Playbook finds no plan, and the Pursuit's endings carry `none`, so the Playbook's own `FAILED` Plan for it doesn't run.
- A closing Plan speaks through `regia_holds`, snapshot included. `SIGNAL finished_eating` reaches the banquet's Director, now in `farewell`, which has no Plan for it.
- A failing step is caught by its kind's `-!` catcher, and the closing goes on.
- The Playbook's Local Facts stay unless a closing Plan forgets them. The guard hides the Plans that read them, and they are there again if the Playbook is given back.
- Messages already queued for the Playbook's Triggers find no applicable plan. A queued Goal fails like any Goal with no recipe.

### A Staging that has ended

[`plots/royal_banquet.regia`](../showcase/plots/royal_banquet.regia)
```regia
DURING farewell:
    WHEN ENTERED:
        DROP SUBPLOT HonorDuel(?)
        REMOVE NobleSocializing FROM Guest
        ASK Guest TO take_leave
```

[`playbooks/duelling.regia`](../showcase/playbooks/duelling.regia)
```regia
WHEN REMOVED:
    FORGET ALL stamina(?)
```

```asl
@regia_plan__duelling__14[regia_rank(duelling, removed, 0)]
+!regia_removed(duelling)
   <- for (regia_each(m(Left), regia_local__duelling__stamina(Left))) {
          .abolish(regia_local__duelling__stamina(Left))
      }.
```

A duel still running at `farewell` ends, and its Director sends `regia_end_staging` to each Agent of its cast. A duellist's only Giving of `Duelling` goes, the walker stops its `strike` lunges, and the closing runs `REMOVED`, which forgets `stamina`.

- `regia_end_staging` also removes that Staging's cast copy, and its Director is gone. A `live` binding through it reaches nobody; a `fixed` one still reaches its Agents.
- A `SIGNAL` from a closing Plan to a Director that has ended is caught by `regia.send`. It is not a warning: the Director hears nothing, as the language promises. The `message` entry lists that Director as ended, at `info`.
- The `REMOVED` plan has no guard. `Duelling` is closing, so only its snapshot holds it, and nothing but a closing posts `regia_removed(duelling)`.
- Its annotation carries the Item `removed`, so `selectOption` can rank it like any plan of the Playbook (*The plan annotation*, below).

**Checks**

- A `PURSUE` in a closing Plan of a Goal whose only recipe is in the closing Playbook → `T11_04-goal-found-no-plan` (Trace, Failure)
- A Signal from a closing Plan with no Plan in the Director's current Phase → `T38_01-signal-found-no-plan` (Trace, `unheard`)

Spec: chapter 29, *Taking a Playbook away*. For the walker, chapter 40; for `regia_end_staging`, chapter 31; for the `giving` entry, chapter 34.

## Tables

[`plots/royal_banquet.regia`](../showcase/plots/royal_banquet.regia)
```regia
PRECEDENCE:
    Keeping_watch OVER NobleSocializing ON scandal   # a knight on duty is a Guard first
    SELF OVER HonorDuel ON scandal                   # gossip and guard duty come before hushing
    HonorDuel OVER Poisoning
    # Dining and NobleSocializing stay unordered on insulted: over dinner, temper decides
```

At runtime the Infrastructure only looks members up in lists. The Transpiler turns each Plot's relations into a table that says, for every member, which members rank above it. The members are the Playbooks the Plot gives and its direct Subplots, by Plot name. `SELF` stands for each of the Plot's own Playbooks. A Director's own Plans get a table of their own (*Directors*, below).

Each table is worked out once for every item named in an `ON` relation, and once for every other item:

1. Collect the relations that apply: those without `ON`, and those `ON` the item.
2. Add the defaults, each Subplot over each of the Plot's own Playbooks, one pair at a time, each only if what is already placed doesn't put that Playbook above that Subplot, directly or through a chain.
3. Chain them: for each member, the set of members above it through any chain, members with no candidate included.

Nothing is sorted. Two members neither of which is in the other's set are unordered, and the choice between their candidates is made at runtime, by Propensities and recency.

`RoyalBanquet`'s table:

| Member | Every other item | `scandal` |
|---|---|---|
| `HonorDuel` | none | each own Playbook |
| `Poisoning` | `HonorDuel` | `HonorDuel` and each own Playbook |
| `NobleSocializing` | `HonorDuel`, `Poisoning` | `Keeping_watch` |
| `Courtesy`, `Hosting`, `Keeping_watch`, `Dining`, `Serving` | `HonorDuel`, `Poisoning` | none |

On most items only the defaults and `HonorDuel OVER Poisoning` apply, and both Subplots come before every own Playbook. On `scandal`, `SELF OVER HonorDuel` and `HonorDuel OVER Poisoning` put each own Playbook above `Poisoning` as well, so the `Poisoning` defaults are left out for that item. `Dining` and `NobleSocializing` are in neither one's set, on `insulted` or anywhere else: they are unordered.

`HonorDuel` and `Poisoning` start no Subplots and write no relations, so every set in their tables is empty.

- The conflict report prints what these same tables say, so what `regia explain … precedence` shows and what runs can't disagree.
- A Plot started from two parents has a place in each parent's table, worked out with each parent's relations.
- The sets travel inside the Ranks (below), so no Agent's files hold a table, and nothing about the tables is kept in Java.

**Checks**

- A cycle among the relations collected for an item → `R13_01-precedence-cycle`

Spec: chapter 32, *Tables: the relations are worked out at compile time*. For the relations and defaults, chapter 13.

## The Rank of a Giving

A Giving's `Rank` is its place in the tree: a path of steps from the Root Plot down, one per table it passes through. For a Giving of Playbook P by Staging G:

```
Rank = Prefix ++ [pb(P, AboveP)]
```

`Prefix` is G's own place in the tree, and `AboveP` what ranks above P in G's table, Subplots included. The steps are:

- `st(Subplot, Start, Above)`: a Staging's place in its parent's table, with its start number, `Start`, counted by the parent.
- `pb(Playbook, Above)`: the last step, the Playbook's place in the table of the Plot that gave it.

`Above` is a list of members, or `on(Default, [Item-List, …])` where the table has `ON` relations: `Default` for every item, except `List` for the listed items.

```mermaid
flowchart TD
    R["RoyalBanquet<br/>prefix []<br/>its Givings: [pb(P, AboveP)]"]
    H["HonorDuel, the Staging started Nth<br/>prefix [st(honorDuel, N, on([], [when(scandal)-[…own Playbooks]]))]<br/>its Givings: […, pb(P, [])]"]
    Po["Poisoning, started first<br/>prefix [st(poisoning, 1, on([honorDuel], …))]<br/>its Givings: […, pb(P, [])]"]
    R --> H
    R --> Po
```

- The Root Director's file holds `regia_rank_prefix([])`.
- When a parent starts a Subplot, it takes the next number `N` of its `regia_start_seq` and sends the child its prefix in `regia_start(Cast, Prefix, Args)`: its own prefix plus the step `st(Child, N, Above)`. The child keeps it as `regia_rank_prefix(Prefix)`. `Poisoning` starts first, on entering `feast`, and the first duel next, with `st(honorDuel, 2, on([], [when(scandal)-[courtesy, hosting, keeping_watch, nobleSocializing, dining, serving]]))`.
- Every `ASSIGN`, Role setup and standing Giving appends a constant step for its Playbook, `[pb(P, AboveP)]`, written inline by the Transpiler. The Director builds the Rank with `.concat(Prefix, Suffix, Rank)`.
- Two Stagings of one Plot under one parent get different start numbers, so they are siblings like any other two. Two duels give `Duelling` two Ranks that differ in the start number.
- A Plot started from two parents gets a different prefix in each Staging. Which of its Givings ranks better is decided per item, at selection time.
- The Giving's age isn't in the Rank: it is the `Seq` the Agent gave the Giving when it arrived.

### Leaves

Each Giving the Agent holds is one leaf: its `Rank`, with its `Seq` as the age of the last step. A closing Playbook's leaves are the Givings in its snapshot, with the ages they had.

Two leaves are compared for one item, the one the competing plans react to, at their first different step. Every path starts at the Root and goes down through the same tables, so the two steps there come from one table: two Subplots, a Subplot and a Playbook, or two Playbooks of one Plot. Two steps are the same when they name the same member with the same number, the start number at an `st` step and the `Seq` at a `pb` step.

- Ranks above. Leaf X ranks above leaf Y when X's member is in the `Above` of Y's step, for the item.
- More recent. Of two leaves neither of which ranks above the other, the one with the larger number at that step is more recent: the start number at an `st` step, the `Seq` at a `pb` step. An `st` step and a `pb` step are never compared by age, since a Subplot is always ordered against each of its parent's own Playbooks.

| Leaf | Rank | Above it on `scandal` | Above it on `idle` |
|---|---|---|---|
| `Keeping_watch`, `RoyalBanquet` | `[pb(keeping_watch, on([honorDuel, poisoning], [when(scandal)-[]]))]` | nothing | `HonorDuel`, `Poisoning` |
| `NobleSocializing`, `RoyalBanquet` | `[pb(nobleSocializing, on([honorDuel, poisoning], [when(scandal)-[keeping_watch]]))]` | `Keeping_watch` | `HonorDuel`, `Poisoning` |
| `Wagering`, `HonorDuel` | `[st(honorDuel, 2, on([], [when(scandal)-[…]])), pb(wagering, [])]` | every own Playbook | nothing |
| `Duelling`, `HonorDuel` | `[st(honorDuel, 2, on([], [when(scandal)-[…]])), pb(duelling, [])]` | every own Playbook | nothing |
| `Scheming`, `Poisoning` | `[st(poisoning, 1, on([honorDuel], [when(scandal)-[…]])), pb(scheming, [])]` | `HonorDuel`, every own Playbook | `HonorDuel` |

On `scandal` a knight ranks `Keeping_watch`, `NobleSocializing`, `Wagering`; on `idle` a duelling Poisoner ranks `Duelling`, `Scheming`, `NobleSocializing`. These are the orders *Precedence and Labels* reads off the source.

Both comparisons are made for the leaves at hand, never over a whole table, so recency can't form a cycle with the relations and never re-ranks earlier Givings.

### A Playbook given several times

The Agent keeps every `regia_given` and never stores a merged Rank. Each Giving is its own leaf, read through `regia_holds`, so a closing Playbook's ending plans rank by its snapshot. A Playbook given by two Plots competes from both places, and the best leaf counts. With `ON` relations the best leaf for one item may not be the best for another: the knight's `Keeping_watch` ranks first on `scandal` from the banquet, and from `Poisoning`, above the banquet's own Playbooks, on every other item. A Playbook given several times by one Staging has leaves that differ only in `Seq`, so its newest Giving is the one that counts.

Spec: chapter 32, *The Rank of a Giving*. For the `regia_start` message, chapters 31 and 32, *Messages*.

## The plan annotation

[`playbooks/noble_socializing.regia`](../showcase/playbooks/noble_socializing.regia)
```regia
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

```asl
@regia_plan__nobleSocializing__6[regia_rank(nobleSocializing, when(insulted), 0), temper([aggressiveness(0.8), bravery(0.6)])]
@regia_plan__nobleSocializing__7[regia_rank(nobleSocializing, when(insulted), 0), temper([sympathy(-0.5)])]
@regia_plan__nobleSocializing__8[regia_rank(nobleSocializing, when(insulted), 0), temper([sympathy(0.7)])]
```

Every plan compiled from a Playbook's Trigger Block carries `regia_rank(Playbook, Item, Pos)` in its label, the fixed part of its rank:

| Argument | Holds |
|---|---|
| `Playbook` | the Playbook's Jason name |
| `Item` | the Trigger's item, in Jason names: `when(e)`, `recorded(f)`, `forgotten(f)`, `to(g)`, `reached(g)`, `dropped(g)`, `failed(g)`, `ended(g)`, and `assigned` and `removed` for the Playbook's own two |
| `Pos` | the Trigger Block's place among the Playbook's Trigger Blocks with the same Trigger, from 0, in text order |

- Suits alternatives share one `Pos`, so all three ways of taking an insult reach temper selection.
- `GIVEN` siblings share their Trigger Block's `Pos`. Their negated Contexts already keep them apart.
- `WHEN scandal(ME)` and `WHEN scandal(?victim)` in `NobleSocializing` are two Trigger Blocks on one item, `Pos` 0 and 1.
- Writing the item out means the Java never needs to know how each kind of Trigger is lowered.
- `regia.stop_playbook` finds a Playbook's frames by the first argument.
- An unlabelled Trigger Block carries no `temper`: its neutral one depends on the rivals it meets, and is built by `selectOption` (below).
- `temper` comes from the `SUITS` Label, next to it: a point as its value, a bound as a `below` or `above` term (`SUITS bravery ABOVE 0.4` is `temper([bravery(above(0.4))])`), and a percentage as its decimal. No `effects` annotation is emitted: the `SHIFT`s in the Bodies become `regia.shift` calls (*Jason: Plans and Goals*).

Spec: chapter 32, *The plan annotation*. For `temper`, chapter 14, *ASL mapping notes*.

## `selectOption` in Agents

`regia.RegiaAgent` overrides `selectOption(options)`. Jason hands it only applicable options: the guard has already removed the plans of Playbooks the Agent doesn't hold, and a Trigger Block whose `GIVEN`s all fail isn't there. That is falling through.

0. A catch-all last. An option annotated `regia_unheard` or `regia_noop` is chosen only when it is the only option. Otherwise it is left out.
1. Infrastructure first. If no option carries `regia_rank`, call `super.selectOption` unchanged. Infrastructure triggers start with `regia_`, which our names can't, so an Infrastructure plan never competes with one of ours.
2. First in the text, per Playbook. Among one Playbook's options, keep those with the lowest `Pos`. Suits alternatives share a `Pos`, so they all stay.
3. Keep what nothing ranks above. Each option has one leaf per `regia_holds` of its Playbook. Keep the leaves that no other option's leaf ranks above for the option's `Item`, then the options that still have a leaf. An option with `regia_rank` whose Playbook isn't held at all got past its guard: drop it, with a Trace warning.
4. Most recent first. Sort the options left by their most recent remaining leaf. Options of one Playbook share their leaves, so they keep their text order.
5. Choose. If any option carries `temper`, wrap each in a `TemperSelectable`, in this order, and call VEsNA-Pro's `Temper.select`. For an option with no `temper` the wrapper adds the neutral `temper`: every Propensity a labelled option in the list names, at 0. Temper selection takes the first of the options that fit equally, which is the most recent. With no `temper` at all, take the first, the most recent.
6. Fits. When step 5 used temper selection, compute each option's fit with `Temper.computeWeight` on the wrapper's label, for the winner's `fits`. A bound is scored by the same call once VEsNA-Pro is patched to read it. No Mood changes here: only `SHIFT` changes one.
7. Write the Trace: the chosen plan's `plan` entry, its Block from the label through the source map, its Placeholder values from the unifier, and when options were removed, `over` and `by`. `by` names the step that removed the last rival: `PRECEDENCE` at step 3, `DEFAULT` there when a default gave way, `SUITS` at step 5 with temper selection, `RECENCY` at step 5 without it. The entry and each rival also carry `in`, the Director of their most recent leaf.

A noble tells the hall `scandal(noble_3)`. The knight, not hungry, is on duty, watching a duel, and holds a grudge against `noble_3`:

| Step | Options left |
|---|---|
| applicable | `Keeping_watch` (Pos 0), `NobleSocializing` `GIVEN grudge(?victim, ?)` (Pos 1), `Wagering` (Pos 0) |
| 2 | all three: each is its Playbook's only option |
| 3, on `scandal` | `Keeping_watch`: its banquet leaf has nothing above it; `Keeping_watch` is above `NobleSocializing`, and every own Playbook above `Wagering` |
| 4, 5 | one option, no `temper`: it is taken |
| 7 | `plan` entry for `Keeping_watch`, `in` the banquet, `over` the other two, `by: PRECEDENCE` |

A Guest is insulted over dinner, and holds a grudge against the speaker:

| Step | Options left |
|---|---|
| applicable | `Dining` (Pos 0), the three `NobleSocializing` alternatives (Pos 0) |
| 2 | all four: each Playbook's options share Pos 0 |
| 3, on `insulted` | all four: neither Playbook is in the other's set |
| 4 | `Dining` first, its `Seq` the larger, then `NobleSocializing`'s three in text order |
| 5, 6 | VEsNA-Pro measures each `temper` against the Guest's Propensities and picks; an equal fit goes to `Dining` |
| 7 | `plan` entry `by: SUITS`, with each fit; the scowl's or the laugh's `SHIFT` then writes a `mood` entry as it runs |

The neutral `temper` is built here, at runtime, because which candidates an unlabelled one meets across Playbooks and Plots depends on what is given and which Stagings run. Naming every Propensity that any rival for the item ever names would be wrong, not just larger: under `most_similar` the neutral candidate would pay for Propensities no rival in the list names, and lose for no reason.

- The chosen option is removed from Jason's list, as Jason expects.
- Once `selectOption` is overridden, Jason calls it for every event, even one with a single applicable plan.
- Step 3 compares every pair of leaves. An event has only a handful, so nothing cleverer is needed.

**Checks**

- A ranked option whose Playbook isn't held, so its guard was bypassed → `T32_01-unguarded-ranked-option` (Trace warning; the option is dropped)
- `SUITS` on a Target with no Selection function → `R13_10-suits-without-selection-function` (warning)

Spec: chapter 32, *`selectOption` in Agents*. For the `plan` entry, chapters 34 and 35; for `regia_noop`, chapter 40; for `regia_unheard`, chapter 39.

## Directors

[`plots/royal_banquet.regia`](../showcase/plots/royal_banquet.regia)
```regia
WHEN culprit_seized(?):              # any Guard's report: sound the alarm
    DO ring_bell
```

A Director's competing plans all come from one Plot, and each has one fixed item, so its rank is resolved at build time:

```asl
@regia_plan__royalBanquet__31[regia_rank(1, 0)]
+culprit_seized(_)[source(_)] : regia_phase(_)
   <- regia.act("ring_bell", ring_bell).
```

`regia_rank(Level, Pos)`:

- `Level` is the plan's level in the Plot's Director table for its item. The table has two members, the Phases together and `DURING PLOT`, since only one Phase is current at a time. By default a Phase's plans are 0 and `DURING PLOT`'s are 1.
- `Pos` is the Trigger Block's place in its `DURING` Block among those with the same Trigger.

The banquet has no Trigger that both a Phase and `DURING PLOT` handle. In a variation that drowns out the alarm over dinner:

```regia
DURING feast:
    WHEN culprit_seized(?), FROM Guard:
        DO play_music
```

the new plan is `[regia_phase(feast), regia_rank(0, 0)]` and wins over `DURING PLOT`'s `regia_rank(1, 0)`. Adding `DURING PLOT OVER DURING feast ON culprit_seized` to `PRECEDENCE` swaps the two levels for that item.

`regia.DirectorAgent.selectOption` leaves out a `regia_unheard` option unless it is alone, calls `super` if no option has `regia_rank`, and otherwise compares `[Level, Pos]` and takes the first best. Either way it writes the chosen plan's `plan` entry, with `by: PRECEDENCE`, or `DEFAULT`, when a lower `Level` lost. There is no prefix and no temper: Directors have no Propensities and no Labels.

The Agents' ranking helper resolves a step's `Above` for an item and compares two leaves. The Director class only compares its `[Level, Pos]` lists of numbers.

Spec: chapter 32, *Directors*. For `regia_phase`, chapter 30.

## Infrastructure state

What this chapter adds to the Agent's and the Director's beliefs:

| What | Held by | Belief |
|---|---|---|
| a Giving | Agent | `regia_given(Playbook, Director, Target, Rank, Bindings, Until, Seq)` |
| a Giving set aside | Agent | `regia_aside(Playbook, Director, Target, Rank, Bindings, Until, Seq)` |
| a Giving kept while its Playbook closes | Agent | `regia_closing(Closing, Playbook, Director, Target, Rank, Bindings, Until, Seq)` |
| a Giving in effect | Agent, a rule | `regia_holds(Playbook, Director, Target, Rank, Bindings, Until, Seq)` |
| the next Giving's age | Agent, initial belief `regia_given_seq(0)` | `regia_given_seq(N)` |
| a Playbook in the Agent's files | Agent, initial beliefs | `regia_playbook(Playbook)` |
| a Role's members | Director, and a copy in each Agent with a Giving from it | `regia_cast(Director, Role, Agent)` |
| who plays a Playbook Role | Agent, a rule | `regia_plays(Playbook, Role, Agent)` |
| an Agent left out by a binding | Agent, a rule | `regia_excepted(Director, Except, Agent)` |
| the Staging's place in the tree | Director | `regia_rank_prefix(Path)` |
| the next Subplot's start number | Director, initial belief `regia_start_seq(0)` | `regia_start_seq(N)` |

Spec: chapter 29, *Infrastructure state*; chapter 32, *Infrastructure state*.

## How this combines with…

### Playbooks and Roles

Every rule of *Playbooks and Roles* is one of these beliefs: several Givings of one Playbook are several `regia_given`, a binding is live because it is read from the cast copy, a Role is the union over every Giving because `regia_plays` is, and `REMOVED` comes after the drops because the closing runs them in that order. (*Playbooks and Roles*)

### Precedence and Labels

The conflict report and `selectOption` read the same tables. A `SUITS` becomes `temper`, and VEsNA-Pro's Selection function sees only what nothing ranks above, most recent first, so its first-on-a-tie is the most recent. (*Precedence and Labels*)

### Jason: Plans and Goals

Every plan of a Playbook starts with the guard and carries `regia_rank`. A take stops Plans with the same walker as `DROP`, and hands the endings to a closing intention instead of starting new ones. The ending goals' `Closing` argument is what lets `DROPPED` and `ENDED` run for a Playbook that is going. (*Jason: Plans and Goals*)

### Jason: Directors and Stagings

The Director keeps `regia_standing` for whole-Role Givings made by its Plans, sends each Agent its cast copy before its first Giving, sends `regia_take_phase` when it leaves a Phase, and `regia_end_staging` when its Staging ends. It passes `regia_rank_prefix` down to each Subplot it starts. (*Jason: Directors and Stagings*)

### Jason: the Build

A Role file includes every Playbook its Role could ever be given, and lists them as `regia_playbook`. The reach is generous: `Keeping_watch` and `Duelling` sit in every Role file, behind a guard that is false for most Agents most of the time. (*Jason: the Build*)

### When an Agent leaves

An Agent that leaves takes its Givings with it, and no closing runs. Everyone else drops it from their cast copies and from the `fixed` lists of their Givings, set aside or not. (*When an Agent leaves*)

### The Trace

Each Giving and each take is a `giving` entry written by the Agent that holds it, since only that Agent knows what it received. A closing's id is the `seq` of its take's first `giving` entry, and every Pursuit the take stops writes `GOAL … DROPPED` `because:` it. (*The Trace*)
