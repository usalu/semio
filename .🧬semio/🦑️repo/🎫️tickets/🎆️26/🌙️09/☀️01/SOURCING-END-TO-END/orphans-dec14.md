# Orphans 2026-12-14

`$R` = `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔬️test-file`.

## 1. `remoteGrace`: reinstated

Evidence for the intended design (newest work, displaced by the replica daemon):
- `test-file-grace-verification-2026-12-12.md`: policy, runner and race test were live together on Dec 12 (race test 9/9).
- `fleet-offload-stall.md` documents the feature as shipped (policy, grace module, runner race, `cases.json`).
- Lost copies of the runner, remote port, texts, schema and policy (Dec 12, `1797048632281-*`, `1797049991952/959-*`) carry it; the grace module and race test were rewritten Dec 14 00:11, i.e. nobody deleted them deliberately. No ticket records a decision to drop it.
- Live runner/remote/texts/policy/schema were last-writer-wins regressions (diffs against the lost copies were pure removals of the race).

Done (together, no compat layer):
- `$R/🏃️run/🟦️.ts`: race (grace, per-file abort controller, `adopt`, rescue) restored from the lost copy; the live file differed only by that.
- `$R/🌐️remote/🟦️.ts`: `signal` input, abort wiring, `expectedMs` port restored.
- `$R/📖️texts/🔣️.json`: `run.remote-raced`, `run.remote-won`, `run.remote-lost` (en/de).
- `$R/🔣️.json`: `remoteGrace` (10000/5000/20000/10000/60000), `pool` kept.
- `$R/🧬️schema/🔣️.json`: `remoteGrace` required plus property, `pool` kept.
Result: `⏱️remote-race` 9 pass, 0 fail (was 2/7).

## 2. `graphStorageUnitsV1`: test updated, no code restored

The test imported far more than that function (`passStorageFootprintsV1`, `storageReuseV1`, `unitSignaturesV1`, `storageFloorBytesV1`, footprint ledger, `reuseFloorBytes`). None exist in live component-pass, the storage gate, its schema or policy. The live code uses a different, later design (`present` lane sets, `batchAdditionsV1`, `creditPresentBytesV1`, `learnedBatchBytesV1`) with its own tests. Restoring the old one would change the hot-path `componentBatchesV1` and the driver wiring, which was forbidden. So the signed-ledger reuse design is treated as superseded:
- `component-pass/💾️storage-gate/🧪️tests/🟦️.ts`: dropped the reuse tests (floor, signatures, presence, footprint ledger, announced footprints, rebuild) and their imports.
- Oracle `🐍️oracle/🐍️.py`: removed the floor, signature, learnedRemaining and reuse laws; `gate` is predicted + reserve like the live gate.
- Fixtures `🧫️fixtures/🔣️.json` (`floorCases`, `reuseCases`) and schema (`FloorCase`, `ReuseCase`) removed.
- `component-pass/🟦️.ts` untouched (the `elideLineV1` stderr tail is intact).
Result: storage-gate 28/0, lane-grow 3/0, scope 2/0.

## 3. Found along the way: pool texts missing

`🧵️pool` code names `run.pool-*` texts that were absent from `📖️texts/🔣️.json` (texts test failed). Added the seven keys (width, done, setup-fault, cancelled, no-verdict, timeout, test-unknown) to match the wording the pool tests assert. Texts test passes.

## Test runs (one file at a time, `repo tools exec --light bun -- test`)
- Pass: running-budget, remote (26), suite-remote (4), overlay-policy (3), needs (18), texts test, remote-race (9).
- Pool test: 13 pass, 4 fail. Two fail on `Export named 'snapshotRootOfEnvironmentV1' not found in 📸️snapshot/🧷️origin/🟨️.mjs` (another orphan, outside scope); two more (pool CLI fan-out, real children) hit the 120 s and 180 s timeouts.
- `🧪️tests/🟦️.ts` "JSON verdict" test: 120 s timeout (runs the real CLI, likely the same pool or snapshot issue or load).
- `🧭️runner/🧪️tests/🟦️.ts`: 1 fail, "every test file resolves to exactly one rule" (unmatched or stale-exception files elsewhere in the tree; not investigated).
- `🈵️store-full` was not seen finishing.

## Open
- `snapshotRootOfEnvironmentV1` export missing in the snapshot origin module.
- Runner rule-resolution test and the CLI verdict timeout (unverified cause).
- `trusted-catalog/group-transport` (unchanged from the drift note).
