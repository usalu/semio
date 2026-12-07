# 🩹️ Churn Exit 75 for Owner Failures on Moved Inputs

## Problem

A graph read that fails on a source snapshot caught in a peer's half-finished multi-file edit ended with exit 1. `🐚️run-until-settled.sh` retries only exit 75.

## Design

The owner retry already judges the rows an owner consumed with `hold` (the snapshot-digest check against the live tree). Two changes make the verdict general:

- `firstChangedRowPathV1` finds the first consumed row that no longer holds by halving with that same `hold` (O(log n) checks, failure path only).
- `churnOfFailureV1` turns a failure with a changed input into the typed concurrent edit of the `build` layer (reason `input`, bilingual en/de text naming the file, the failure as cause). The existing refusal machinery ends it with exit 75. No changed input leaves the failure as it is (exit 1).

Wired at both places a failure leaves the graph read: `observeOwnerWithRetryV1` (rows kept moving through every round) and the repair walk in the loader (`bound==="fail"`, first stale row).

## Files

Apply from the repo root with `patch -p0 < FILE`, in any order:

1. `1-owner-isolation.diff` helpers and the unsettled branch.
2. `2-schema.diff` bilingual text `churned`.
3. `3-load.diff` repair-walk site.
4. `4-test.diff` test of the fixture, equal to the Python oracle.
5. `5-fixture.diff` language-agnostic `churnCases`.
6. `6-oracle.diff` independent Python reading.

All six pass `patch -p0 --dry-run`. Not applied, not run: editing tooling restarts every running graph read.
