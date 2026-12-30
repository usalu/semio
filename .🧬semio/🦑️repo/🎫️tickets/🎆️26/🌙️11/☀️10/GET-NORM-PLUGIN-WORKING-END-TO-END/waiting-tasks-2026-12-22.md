# ⏳️ Two checks for every norm while its build waits

Edit the live folder of your own norm only. No sync to `~/norm-frozen` while your run is queued or running; no cargo. Light Python and TypeScript runs are fine. Your current frozen run keeps testing the older state; the changes go into the next run.

## A. Examples keep the promise of their name

- A document whose name ends in `-pass` has no failing row; a `-fail` document has at least one. Check all examples with your outcome oracle.
- Contradiction: change the example data, never a check, a limit, a tolerance or a derivation. Choose plausible values, not values fitted exactly to a limit.
- A failing case that disappears this way gets its own small case, unless another case already covers that side.
- `unverifiedBasis` rows may stay in a `-pass` document; list them in your report.
- If a user entry replaces a search or a governing value and can therefore hide a failure (as the slip circle in EN 1997 did), both must be computed and the worse one governs. Search your norm for this pattern.
- Add the name rule as a test (Rust, plus the oracle side).

## B. Every check that judges the design has a specification row

- List: `.venv/bin/python -I "✏️s/🔌️plugins/📕️norm/⚖️compliance/🧭️spec-trace/🧰️codegen/🐍️.py" --unnamed` (block of your norm).
- `unnamed`: first ask whether an existing row should name the check (fragment missing or wrong), then whether a new row is needed. New ids continue the numbering of their part and never reuse an old one.
- Name the clause for each new row. A clause nobody read in print is marked unverified, `[V]` in the target specification.
- If a check cites the wrong clause, correct the citation.
- Checks that only judge the input get no row; list them with a one-line reason in your report. A shared place for them follows.
- `open` ids: say for each whether a row really covers it.
- Never call `--write` (it rewrites all 15 norms). Call the generator's `write` function for your own norm only, as EN 1998 did.

Report: contradictions found and fixed, hidden-failure patterns found, counts of unnamed before and after, and what a person must confirm in print.
