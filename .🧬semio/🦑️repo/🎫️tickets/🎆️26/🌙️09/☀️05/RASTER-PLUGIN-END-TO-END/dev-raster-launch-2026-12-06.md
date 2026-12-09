# Raster dev launch, 2026-12-06

Launcher: `SEMIO_LANGUAGE=en repo run @semio-tech/framework-os-dev:dev-raster-react-prototype --exclude-dependencies --output=stream`

## Root cause
- `ServeScript.serve` reused an existing activation receipt without comparing it with the built module bytes; it only activated when the receipt or the host row was missing.
- With `--exclude-dependencies` nothing upstream re-activates, so the shared Raster receipt digest (verified stale with `activation-digest-probe.ts`) failed in `seedServeInstanceV1` with `Activation artifact differs: raster`.
- Behind the stale digest the built Raster module was also `incompatible` (5 host-guest contract files changed since the build, first `framework/modules/actor/retained-turn/context/.rs`), so re-activation alone is refused: the component must be rebuilt first. Activating first also closes the process admission, so the rebuild must precede activation.

## Fix
- New `activation/refresh` module: `staleActivationComponentsV1` (digest comparison of module, support and font bytes) and `currentActivationReceiptV1` (one re-activation, then refuse if still different; never serves a mismatch).
- `activation/serve`: before seeding (non-received, non-existing-only path) the receipt is checked; if stale, unprepared boot components are rebuilt via the now exported `preparePlaygroundModels`, then activated.
- Not covered: the source-cut (received) path still refuses a mismatched receipt.

## Tests
`activation/refresh/tests/stale-receipt.test.ts` + `stale-receipt.json` + Python `hashlib` oracle `stale-receipt.py`: digest parity, current receipt served without activation, stale receipt re-activated once, still-different receipt refused. 4 pass (`repo tools exec bun -- test ./stale-receipt.test.ts`).

## Launch attempts (logs in `generated/`)
- 5a: receipt check fired, activate-first failed `incompatible` (admission closed). Led to rebuild-first ordering.
- 5b: cancelled by the host warden (memory pressure). 5c: process vanished.
- 5: rebuild of raster started (603+ units compiled), slowed by warden guard level and other agents' builds.

## Status (2026-12-07 08:15)
No URL. Two full attempts (logs 5d and 5) ran the six-hour original native build deadline out in the Raster component rebuild: 986 and 525 wasm32-wasip2 units compiled at 8-14 % mean CPU (0.64 CPU-h in 22055 s, swap peak 4.4 GiB), held back by the host warden guard level and other agents' builds; 0 failed units, 0 components staged, so no compile error in anyone's files. Each attempt used a fresh lane, so compiled units were not reused across attempts. The receipt check and rebuild-first path ran as designed; re-activation, seed and serve were never reached. Needs a quiet host (or a cap on concurrent agent builds), then rerun the launcher; the fix needs no further change unless the post-rebuild steps fail.
