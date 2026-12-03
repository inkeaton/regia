# Retiring the `SHIFTS` Label

Type: grilling
Status: closed
Assignee: claude (session 2026-12-03)
Blocked by:

## Question

With the `SHIFTS` Label removed so that only the `SHIFT` Statement changes a Mood, what changes?

- Its retired-spelling code and hint (`SHIFT` as the first Statement of the Body).
- What is lost: a `SHIFTS` applied when the Plan was chosen, before its first Statement, even if the Plan then failed; and the header being readable without running the Body (chapter 14's reason for keeping it). Confirm the user accepts the difference, and how a `GIVEN`'s `SHIFTS` is rewritten.
- Chapter 14 rules that go: the Label table row, `SHIFTS` on `GIVEN`/`ELSE`, `R14_02`'s second half, `R14_03`/`R14_04`/`R14_12` wording, the retired `R14_10`, "a `SHIFTS` Label doesn't make a Block labelled" (chapters 13, 14).
- Trace: the `mood` entry is written only by `SHIFT` (chapters 34, 35).
- The bridge: `RegiaAgent.selectOption` no longer applies `effects`; update `.scratch/implementation/vesna-pro-for-regia.md` change 3 and chapters 32, 36.
- ADR 0033 or the *Moods and Labels on VEsNA-Pro* decision: superseded by a new ADR, or only a spec note?

When it closes: chapters 01, 13, 14, 32, 34, 35, 36, cases, `GLOSSARY.md`, the bridge doc.

## Resolution

Grilled with the user on 2026-12-03.

- **Only `SHIFT` changes a Mood.** `SUITS` is the only Label; the term *Label* stays, with one member, since *`SUITS` with a bound* and the post-2.0 ideas still use it.
- **What's lost, accepted:** reading a Plan's Mood change on its header, and one `SHIFTS` on a Trigger covering its whole `GIVEN` chain. The timing barely changes: a Plan is chosen only once its Context holds, so a `SHIFT` written first runs at the point a `SHIFTS` applied, before anything in the Body can fail, and its `mood` entry still follows the `plan` entry.
- **Rewrite:** `SHIFT m BY n` first in the Body of every Plan the Label applied to: a `WHEN`/`TO`'s Body, every `GIVEN` and the `ELSE` under a labelled Trigger, and a labelled `GIVEN`/`ELSE` after the Trigger's `SHIFT`.
- **Error:** `R14_13-retired-shifts-label` (hint: retired: write `SHIFT m BY n` as the Plan's first Statement). `SHIFTS` stays reserved. A retired `SHIFTS` gets this error only: no `R14_02`/`R14_03`/`R14_04`/`R14_12` on what it names.
- **Jason:** no `effects` is emitted. `RegiaAgent.selectOption` changes no Mood (step 5 of chapter 32 is now *Fits*), and every `mood` entry comes from `regia.shift`. The `mood` entry keeps `by: shift`, and its Label form (`plan: <seq>`) is gone. Bridge change 3 (`Temper.shift`) stays, called by `regia.shift` alone.
- **ADR 0053** *Only `SHIFT` changes a Mood*. ADRs 0033 and 0044 are not edited.

Edits made: chapter 14 (intro, *Writing Labels* examples, *The Labels* table, *Where Labels go*, *Suits alternatives*, *The `SHIFT` Statement*, new section *The retired `SHIFTS` Label*, *Targets without Labels*, checks `R14_02`–`R14_04`, `R14_10`, `R14_12`, new `R14_13`, ASL notes, 1.5 section); 01 (two examples, the `BY` exception, *Reserved words*, *Retired spellings*, *A word of Regia 2.0*); 06 (`GIVEN` chains); 13 (intro, neutral alternatives, what the Target decides, ASL note); 26 (two Pick examples); 28 (*Temper only chooses…*); 32 (`temper` emission, step 5, step 6); 34 (`mood` entry rows, `plan` entry); 35 (`mood` writer, *The `plan` entry*); `GLOSSARY.md` (*Mood*, *Label*, *Shift*; *Shifts Label* removed); `.scratch/implementation/vesna-pro-for-regia.md` (change 3, *Dropped*, *Not a change*); new ADR 0053. New cases in `cases/14-labels/`: `retired-shifts-label.regia`, `retired-shifts-label-gets-no-other-check.regia`. The showcase's five `SHIFTS` (`dining`, `noble_socializing`, `duelling`) and the guide are left to *The guide and showcase, after the changes*.
