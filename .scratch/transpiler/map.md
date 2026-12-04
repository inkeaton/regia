# Map: The Regia 1.5 Transpiler

Label: wayfinder:map

## Destination

A Regia 1.5 Transpiler in `transpiler/` that runs `check`, `build`, `explain`, and `test` for check cases, built by the user as a way of learning Rust. The architecture of chapter 23 is first revised together, so that it is clear before it is built.

Charted with the user on 2026-11-25.

## Notes

- **This map carries execution.** Decision tickets and build tickets share one numbering and one frontier (open, unblocked, unclaimed, lowest number first). Tickets are cut **one milestone ahead**; later milestones stay below as fog.
- **Types.** Decisions: `grilling`, `prototype`, `research`, `task`. Build: `implementation`, and `exercise` for a drill large enough for its own ticket.
- **Size.** A build ticket is one sitting of 1–3 hours, with at most one new Rust concept and one construct, check or rule. Its sections are *Goal*, *Spec*, *Rust*, *Test first*, *Done when*, *Not here*.
- **Testable.** A build ticket closes on one named test, red first, plus something visible when run: token dumps (lexer), tree dumps and "prints back the same bytes" (parser), Conformance cases (Model, Validate), ASL snapshots (emit).
- **Closing** needs the checks of `CLAUDE.md` step 5, a review against `CODING_STANDARDS.md`, the 2–3 understanding questions, and the `docs/.dev/LEARNING_LOG.md` entry. The user writes the Rust (`docs/.dev/CLAUDE.md`) and decides when to commit.
- **Review tickets** work one concrete example by hand. The user explains the boundary back at the end. What changes goes into chapter 23.
- **Emit is judged** against ASL taken by hand from the chapter's own example before the code. Accepted risk: no emitted ASL is executed until the `regia-jason` effort.
- Skills: `grilling` and `domain-modeling` for grilling tickets; `tdd` and the `rust-*` skills for build tickets.
- `.scratch/implementation/continuous-integration.md` can be taken up once M0 is done.
- The ticket that adds rowan also adds the `wasm32-unknown-unknown` build of `regia-core` to the step 5 checks and CI (*Review: how we test*).

## Milestones

| # | Milestone | You can see | State |
|---|---|---|---|
| M0 | Workspace and CLI printing a file | `regia` echoes a file | done (tickets 08–11) |
| M1 | Lexer, then its move into `regia-core` | a token dump of the showcase, printed back byte for byte | cut: tickets 14–34, and 36 (the amended reserved words, `TIES` retired) |
| M2 | Thin path: `CUE`, `ACTION`, `PLAYBOOK`, `WHEN`, `DO` through every pass | one name error; `regia build` on a one-Playbook `.regia` file (ADR 0049) writes its `.asl` | cut by ticket 35 |
| M3 | Case runner and pending list | check cases run under `cargo test` | fog |
| M4 | Whole parser, 2.0 constructs included | every showcase file parses; `R0109` | fog |
| M5 | Files, imports and names in the Model | `regia check` finds unresolved names | fog |
| M6 | Checks, chapter by chapter | the pending list empties | fog |
| M7 | Emit, chapters 28–40, and the whole `regia build` | a full Build of the banquet | fog |
| M8 | `explain`, `test`, command line options | chapter 23's CLI, minus `run` | fog |
| M9 | Measure and optimize | a benchmark report | fog |

## Decisions so far

<!-- one line per resolved ticket: [title](issues/NN-slug.md): gist -->

- [Review: text to tokens](issues/01-text-to-tokens.md): lex is `scan` then `layout`; `layout` owns lines and indentation, the parser owns `:`, `.` and `;`; columns place comments; `R0112`–`R0115` added.
- [Review: tokens to tree to accessors](issues/02-tokens-to-tree.md): the parser writes events, the tree builder owns comments and rowan; soft and hard errors; `Option` accessors; rowan runs in WebAssembly.
- [Review: files to Model](issues/03-files-to-model.md): reach, collect, resolve, whole Program; a reference is an `Option`, `None` already reported; absence checks are silent about what wasn't read.
- [Review: Diagnostics and where checks live](issues/04-diagnostics.md): a check lives in the first pass with all it reads; return values into one `check`; cascades prevented, not filtered; allows marked, `R0205` only without errors; `enum Code`; 30 absence checks listed.
- [Review: Model to Target](issues/05-model-to-target.md): `Target` with `check` and `emit(&Model) -> Vec<OutputFile>`; Jason emit is Program-wide tables, then one writer per file, then the source map; an `AslPlan` struct and text under `Vars`; labels per owner; emit can't fail; generated ASL must read like the Plan (chapter 28).
- [Review: how we test](issues/06-how-we-test.md): a test kind per pass, `insta` snapshots, dumps as core functions; the case runner in `regia-cli`'s library reads `docs/spec/cases/` in place; an exact-path pending list where a passing listed case fails; `ok` cases need no guard (chapter 23, *Tests*).
- [Cut M1 into tickets](issues/07-cut-m1.md): tickets 14–34 in the Rust Book's order, ch 4 to 8; the move into `regia-core` sits mid-milestone (after ch 6); new lexer codes write their case first, which runs from M3.
- [The first crate](issues/08-first-crate.md): `regia-cli` is a workspace member whose `[[bin]]` `regia` points at `src/main.rs`; an integration test runs it via `CARGO_BIN_EXE_regia`.
- [Drill: variables, functions, control flow](issues/09-common-concepts-drill.md): ch. 3 drill done; byte offsets against characters met early, ahead of the lexer.
- [Print a file](issues/10-print-a-file.md): `regia <path>` prints the file byte for byte; paths resolve against the working directory, `CARGO_MANIFEST_DIR` only in tests.
- [A missing file is an error](issues/11-missing-file.md): no argument or an unreadable file writes to standard error and exits 1 via `ExitCode`; a `match` per failure, no `expect` on the path. M0 done.
- [Sweep cases for unsent Cues](issues/12-sweep-unsent-cues.md): 26 cases declare their Cue `GAME CUE`; 3 unused or never-used Placeholders and 2 undeclared setup Facts fixed too; whether `R0901` replaces `R0106` is left open.
- [Readable generated ASL](issues/13-readable-generated-asl.md): Jason first (ADR 0050). Recurring mechanics are rules or Infrastructure plans in `agent.asl`; a `regia.*` action exists only for one of four reasons (chapter 28); 8 actions retired for `.intend`, `.random`, `.create_agent`, `.signal` and new rules/plans; labels unchanged; `-!g` stays written out; the ticket holds `courtesy` and `serving` by hand, the reference for M7.
- [Drill: ownership, borrowing and slices](issues/14-ownership-drill.md): ch. 4 drill done. `indentation` and `first_word` return slices of their line and never allocate; slicing at a space or tab is always on a character boundary; tokens will borrow the source, which must stay unchanged, unmoved and alive.
- [Scan: whitespace and line breaks](issues/15-whitespace-and-line-breaks.md): `scan` is one loop over `pos` with an `if` chain; one whitespace token per run, `\r\n` one line break, a lone `\r` ERROR; the BOM gets its own kind at offset 0; `Range<usize>` ranges; no `text` method until ch 10.
- [Scan: names and every reserved word](issues/16-names-and-reserved-words.md): a flat `SyntaxKind`, `Kw` on all 122 keywords and `Name` for names; a word is read whole, then looked up; names stay ASCII (Unicode names to the post-2.0 backlog); `Option` for `name_length` deferred to ticket 20.
- [Scan: the amended reserved words](issues/36-amended-reserved-words.md): `RECORD`, `RECORDED`, `ABOVE`, `BELOW` get kinds; `LEARN`, `LEARNED`, `SHIFTS`, `TIES` move to the retired family; 126 words, in chapter 01's order.
- [The token dump](issues/17-token-dump.md): `token_dump(text, &[Token])` prints `Kind@start..end "text"` per line, rowan's format, text escaped; `insta` 1.49.0 as a dev-dependency, inline snapshots reviewed with `cargo insta review`.
- [A stray character is R01_12-stray-character](issues/18-stray-character.md): `scan` returns `Lexed { tokens, diagnostics }`; one `R01_12` per `Error` token at its bytes; `enum Code` and `Diagnostic { code, range }`; a lone `\r` and a mid-file BOM stay `R01_12` errors, help to come in the message.

Settled while charting:

- A `.regia` Entry can be built, without a Root Plot or a cast (ADR 0049, carried into the spec and guide).
- The lexer is built whole, then a thin path through every pass, then each pass is widened; parsing widens first, as a block.

## Not yet specified

- M4: the construct families the parser is cut into. They include the syntax amendments of 2026-12-03 (`.scratch/syntax-amendments/map.md`): `RECORD`/`RECORDED`, `FORGET ALL`, `SUITS p ABOVE n` / `BELOW n`, `%` after a Propensity value, and the retired `LEARN`, `LEARNED` and `SHIFTS`.
- M6–M7, from the same amendments: the codes `R05_14`, `R08_09`–`R08_11`, `R14_13`, `R14_14`, `R04_09` and the widened `R15_17`, already written as cases; emit of `FORGET ALL` (`.abolish`), of `p(above(n))`/`p(below(n))` in `temper([…])` (VEsNA-Pro bridge change 6), and of `n%` as its decimal.
- M4–M8, from Precedence's recency default (`.scratch/priority-recency/map.md`, ADRs 0056 and 0057), all in chapters 13, 14, 29–32 and 34–35 and their cases:
  - **Parse (M4):** a `PRECEDENCE` relation's two sides may mix own Playbooks, direct Subplots and `DURING` Blocks. `A TIES B` is `R13_13-retired-ties` and `PARENT` as a side is `R13_14-retired-parent-relation`; neither gets any other check. `PARENT` stays a keyword for `EXITED, BY PARENT`.
  - **Checks (M5–M6):** one table per Plot (its Playbooks, direct Subplots and `DURING` Blocks), defaults per pair (each Subplot over each own Playbook); `R13_01` over that one table; `R13_03` without its `PARENT` part; `R13_06` also covers a `DURING` Block against a Playbook or Subplot. Retired, with no check: `R13_02`, `R13_05` (name order), `R13_08`, `R13_09`, `R13_11`. Check cases: `13-plan-selection/ties-is-retired`, `retired-ties-gets-no-other-check`, `parent-relation-is-retired`, `playbook-over-subplot`, `precedence-cycle`.
  - **Emit (M7):** no levels. The Rank is the prefix plus the single step `pb(P, AboveP)`. A Subplot's prefix step is `st(Subplot, Start, Above)`, sent in `regia_start(Cast, Prefix, Args)`. Each `Above` is the set of members that rank above, per item, through the relations chained (chapter 32). `regia/agent.asl`'s Giving records gain a `Seq`, and `regia/director.asl` keeps `regia_start_seq`, `regia_phase_seq` and `regia_lines_seq`. A neutral alternative gets no `temper` annotation (chapter 14). Directors keep `regia_rank(Level, Pos)`.
  - **`explain precedence` (M8):** chapter 13's layout: candidates by depth, `unordered:` groups decided by the Selection function or "most recent", full stops, unreachable versus "may be shadowed", defaults left out, and the deciding Plot named.
- M5–M6: the order of the chapters, and placing each of about 230 checks by the rule of *Where a check lives* (chapter 23).
- M6: how Conformance cases are written to reach chapter 27's coverage, and who writes them.
- M7: what stands in for Infrastructure ASL that isn't written. *Readable generated ASL* named every rule and Infrastructure plan generated code calls (chapters 28, 39, 40), so emit snapshots can be judged without them; whether `regia-core` ships a stub `agent.asl` is open.
- M9: the performance budget (chapter 22 gives an example, not a number).

## Out of scope

- `regia-jason`, the Infrastructure ASL, `run` and behaviour cases: a later effort, since none can be tested alone. This includes the ten recency behaviour cases of `13-plan-selection/`, `selectOption`'s steps (chapter 32), and the Trace's `by: RECENCY`, `in`, and a Subplot `STARTED` entry's `parent` and `start` (chapters 34, 35), which the runtime writes.
- `edit` and `regia-wasm`: the Visual Editor's effort.
- Creating joiners with `.create_agent` in place of `regia.spawn_agent` (chapter 33): joining is later than 1.5. Raised in [Readable generated ASL](issues/13-readable-generated-asl.md).
