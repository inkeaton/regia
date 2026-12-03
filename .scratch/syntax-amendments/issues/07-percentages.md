# Percentages for Propensity values

Type: grilling
Status: closed
Assignee: claude (session 2026-12-03, b)
Blocked by: 08-one-range

## Question

May a Propensity value be written as a percentage, `SHIFT bravery BY 10%` alongside `SHIFT bravery BY 0.1`, and `SUITS bravery AT 30%` alongside `AT 0.3`? Both spellings stay valid; Jason always gets the decimal. What does `n%` mean, and where is it allowed?

- **Meaning:** absolute (`10%` is the number 0.1) or relative (10% of the current value, or of the range: a Mood spans [-1, 1], so 10% of the range is 0.2).
- **Where:** only `SUITS` values and `SHIFT` amounts, or a Number literal anywhere. `%` already means "share of a count" in `n% OF Role` (chapter 15, ADR 0045), and `R15_17-misplaced-percent-sign` forbids it elsewhere.
- **In `SHIFT`'s Expression:** `?x%`, `(?n * 2)%`, `?x * 10%`?
- **A leading `+`:** Regia has no unary `+` (chapter 04). Is `BY +10%` allowed, and then `BY +0.1` too?
- **Decimals and range:** `12.5%`, and the range check `R14_04` in percent.
- **Interaction with *`SUITS` with a bound*** (`SUITS bravery < 50%`).

When it closes: chapters 04, 14, 15 (`R15_17`), 01, cases, `GLOSSARY.md`, maybe an ADR.

## Resolution

Decided with the user on 2026-12-03 in two sessions; edits made the same day.

Premise: every Propensity lies in [-1, 1] (*One range for every Propensity*).

- **Q1, meaning: absolute.** `n%` is n/100, everywhere it is allowed: `10%` ≡ `0.1`. `0%` is neutral, `100%` and `-100%` the two extremes, for Traits and Moods alike. Rejected: relative to the current value (a Mood at 0 never moves); relative to the range (`10%` = 0.2); and the slider (`0%` = -1, `50%` = 0, `100%` = 1), which needs one conversion for points (`AT`) and another for amounts (`BY d%` = 2d/100), so `%` and decimals would stop being interchangeable.
- **Q2, where:** only where a Propensity value is written: `SUITS` values, `SHIFT` amounts, Instancing's starting values (`bravery AT 30%`, `AT RANDOM(20%, 80%)`), and the bounds of *`SUITS` with a bound*. Elsewhere `%` stays `R15_17-misplaced-percent-sign`, its hint widened.
- **Q3, in `SHIFT`:** `%` follows the whole amount, as in chapter 15: `BY ?x%`, `BY (?n * 2)%`, `BY -10%`. A `%` inside the Expression (`BY ?x * 10%`) is an error.
- **Q4, no leading `+`:** `BY +10%` is an error with the hint "write `10%`". Regia keeps no unary `+`.
- **Q5:** decimals allowed (`12.5%`). Range [-100%, 100%]. `R14_04` and `R21_07` report a value in the writer's spelling ("`110%` is outside [-100%, 100%]").
- **Q6:** Jason, the Trace and the `.jcm` always get decimals (`10%` → `0.1`, `?x%` → `?X/100`). The Visual Editor and any formatter keep the writer's spelling.
- **No ADR:** it adds a spelling and is easy to reverse.
- **Q7, code for a misplaced `%`:** `R15_17-misplaced-percent-sign` is widened, not moved: a `%` neither directly before `OF` nor directly after a whole Propensity value. Chapter 01's symbol test now says `%` is n/100, as a share or a Propensity value: still one meaning.
- **Q8, a leading `+`:** a new `R04_09-unary-plus` for any `+` where a Value starts (`+3`, `BY +0.1`, `BY +10%`), hint "drop the `+`".
- **Q9, `%` with `RANDOM`:** in Instancing each bound takes its own `%` (`AT RANDOM(20%, 80%)`; a mixed `RANDOM(20%, 0.8)` is legal), and `AT RANDOM(20, 80)%` is misplaced. In `SHIFT`, `BY RANDOM(10, 20)%` is a whole roll (10%, 11%, … 20%), and `BY RANDOM(10%, 20%)` is misplaced.
- **Q10, glossary:** one sentence in *Propensity*, no entry of its own.

Edits made: chapter 04 (new *Percentages* section; no unary `+`; `%` in the remainder paragraph; `R04_09`; 1.5 section); 14 (ticket reference; values as percentages and their range; `SHIFT` amounts with `%`, `RANDOM` and `+`; `R14_04` wording and message spelling; ASL notes: `temper([p(0.3)])` and `regia.shift([m(X/100)])`; 1.5 section); 15 (`%` and `R15_17`); 21 (`AT` values and bounds as percentages; `R21_07`; the `.jcm` gets decimals); 01 (symbol test for `%`); `GLOSSARY.md` (*Propensity*). Chapter 39 needed nothing: the `SHIFT` mapping is in chapter 14. New cases: `04-numbers-and-expressions/unary-plus.regia`, `14-labels/percentages.regia` (ok), `14-labels/misplaced-percent-in-shift.regia`, `14-labels/percent-value-out-of-range.regia`, `21-instancing/percentages/`; `15-roles-and-mappings/percent-only-before-of.regia` got a new `case:` line. The Trace's `mood` entries were already decimals (chapter 34), now stated in chapter 04.
