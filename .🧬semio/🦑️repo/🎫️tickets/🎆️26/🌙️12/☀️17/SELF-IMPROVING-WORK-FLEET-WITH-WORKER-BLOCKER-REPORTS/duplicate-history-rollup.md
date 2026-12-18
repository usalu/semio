# Duplicate History Roll-Up

## Problem

Triaging blocker B as `duplicate` of A only redirected later reports and confirmations to A. B's own
occurrences, origins and reporters stayed on B, so folding many auto-filed duplicates made A look like
a 1x single-origin blocker and its score vanished from the ranking.

## Design (also in `design.md`, "Duplicate roll-up", and the `Blocker` description in the schema)

A projection-only step between the event fold and scoring.

- For every row D with status `duplicate`, C is the end of its `duplicateOf` chain (existing cycle-safe `canonical`).
- If C is not D and not itself a duplicate, C takes D's own history:
  - `confirmations += 1 + D.confirmations`
  - `reporters` and `origins` gain D's (union; own first, then in id byte order)
  - `lastAt = max(C.lastAt, D.lastAt)`
- Shares come from the own counts before the roll-up, so a chain B to C to A adds B and C once each to A.
  C keeps its own counts.
- B stays listed with status `duplicate` and its own counts. `firstAt`, score formula, ranking and
  stored events are unchanged.
- Re-triage of B (any other decision, clearing `duplicateOf`) removes B from A on the next fold.
- Resolved targets roll up as well.

## Files changed

- `🧬️schema/🔣️.json`: `Blocker` description defines the roll-up.
- `📈️projection/🦀️.rs`: `roll_up`, called in `fold` before scoring.
- `📈️projection/🟦️.ts`: `rollUp`, same.
- `🔮️oracles/🐍️.py`: `roll_up`, same (independent restatement).
- `🧪️tests/🧫️fixtures/📥️scenarios.json` and `🔬️expected.json`: regenerated; the existing dedupe,
  lifecycle and replay rows change accordingly.
- Ticket: `design.md`, `blockers-scenarios-source.py` (new scenario `rollup`).

## New scenario `rollup`

- Fold of 3 duplicates from 3 origins (m02, m03, m04, some with confirmations) into g1-m01-1:
  5 confirmations, 4 origins, 5 reporters.
- Chain g1-m05-1 to g1-m06-1 to g1-m07-1: the target shows 3 confirmations and 3 origins, the middle
  row keeps its own 1.
- g1-m09-1 duplicate of g1-m08-1, then re-triaged `accepted`: g1-m08-1 is not inflated by it, while
  g1-m10-1 (still a duplicate) is included (1 confirmation, 2 origins).

## Results

- Oracle verify (`.venv/bin/python 🔮️oracles/🐍️.py`): exit 0 after `--write`.
- Rust crate `semio-framework-repo-blockers`: 13 passed, 0 failed.
- TS unit test file: 8 pass, 5 skip, 0 fail (skips as before).
- Feature cases (all five): ranking 2/2 parity 1/1, schema-conformance 4/4 parity 2/2,
  triage-resolve-lifecycle 2/2 parity 1/1, report-confirm-dedupe 4/4 parity 2/2, replay-validation 2/2
  parity 1/1. Each run still ends FAILED with "Compiler partition custody refused" (known host problem).
- Real log, TS entry `list`: `g1-m11-1` shows 68x, 2 origins, score 1823.6 (was a single report).
  Independent count from the raw JSONL: 39 duplicates fold into it; 68 occurrences from the origins
  g1-m07 (35) and g1-m11 (33). So the occurrence count is about 68, not about 40, and only two
  origins exist because the auto-filed duplicates came from just those two machines.
