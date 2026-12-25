# `repo land batch`: blame and chain rebase (staged, not landed)

Stage: `~/.local/share/semio/batch-blame-stage`

## What the log shows (run `20261224T163037863Z-72053-r5ean3`)

Ten stages, and five were missing from gate run 2, but for two different reasons:

| Left out | Count | Cause |
| --- | --- | --- |
| `bundle-b`, `health-rest`, `agent-mesh-receiver` | 3 | rebase/stale at settlement, before the first gate run (the chain fault below, for the stacked sidecar) |
| `registry-keeps-keys`, `mcp-level` | 2 | blame: their files (`retained-client.test.ts`, `resident-servers/🟦️.ts`) appear only in "on the live tree too" lines of the failed type check |

So blame dropped two stages, not five. The one caused error (`🕸️mesh/🟨️.d.mts`) was in no staged file, so `births-census`, its real cause, was not blamed.
The three settlement drops are only partly the chain fault: `bundle-b` conflicts against the live tree (hand rebase needed either way).

## Changes

1. Blame is typed. A failed gate row has `blame` (files of the caused failures); `landBlameV1` takes those files and reads no detail text.
   - type check: the `refused` files of the live-tree split; without a baseline port, the compiler's diagnostic and drift files; with a baseline whose split cannot be read, none
   - tests and suite law: the failing test files that are not excused as live-red, flaky or load timeouts
   - rust: the error files of failures that are not pre-existing
   - debug lines, dangling imports, limits: the files of their typed findings
   - lock sync and thrown faults: none
   - verdicts and statuses are unchanged; a failure that names no staged file is halved as before
2. Chain rebase: `landSettleBasesV1` gets the earlier stages' bytes (`held`) and `landRebaseV1` merges a stale held path against them. The merged bytes are the changeset that is judged and applied. A conflict or a deletion by the predecessor still refuses; without `--rebase` nothing changes.

Trade-off of 1: a source file that was only mentioned in test output, a lock-sync text or a fleet verdict without a split no longer narrows blame. That costs extra halving runs, never a verdict.

## Tests

- New `🧪️tests/🔣️batch-blame.json` with oracle `🐍️batch-blame.py` (the first case reproduces the run above).
- Four `--rebase` cases added to `🔣️chain-compose.json`; `🐍️chain-compose.py` has its own `difflib` three-way merge as the oracle.
- Passed with `bun test` in a scratch mirror: `🚉️land/🧪️tests/🟦️.ts` (83/83), `⏩️fail-fast`, `🛤️side-by-side`, `🩹️half-edited-gate` (10/10).
- Not run: type check, any Cargo build, the other test folders under `🚉️land`, a red-first run of the new cases against the old code, a real `repo land batch`.

## Landing notes

- `narrow-recheck-stage` also changes `🧭️flow/🟦️.ts` and `🧬️schema/🔣️.json`; a `git merge-file` trial of both merges cleanly.
- The live tree imports `🔬️checkout-test/🧭️replica/🗃️census/🟦️.ts`, which did not exist on this machine while the tests ran (the mirror used a stub). Someone should check that it has landed.
