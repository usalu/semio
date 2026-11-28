# Warden SIGTERMs plain-cargo rustc (stdio binary mutations, sourcing editor/viewer apps)

## Findings
1. Warden: `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/` (pure law `🟦️.ts` `decideHostWardenV1`, loop `🔁️loop/🟦️.ts`), state under `~/Library/Caches/semio/host-capacity/warden/` (`warden.log`, `alarms.jsonl`, `cancelled/*.json`, `state.json`; not `.cache`). It watches every `rustc` (kind `local-unit`, any parent, plain cargo included). Per-unit ceiling = `runtimeCeilingOfCommandV1` over the admission policy `Policy.unitCeiling` (`🎟️admission/🧬️schema/🔣️.json`): library 1536 MB, final 4096 MB (class 16g), plus a hand-measured carving list (75 crates, 4 families). Unlisted crate above 1536 MB = "not on the carving list".
2. Cause of the kills (cancel records and warden.log): (a) the law cancelled an over-ceiling unit whenever the host *level* was `danger`; level is also `danger` for OS pressure critical or compressed memory at danger depth, with 3-4 GB available, swap 0 MB/s (every cancel logged "host 2.7-3.8 GB available", pressure normal/warn). The ceiling is a guessed budget (a carving signal), yet it was a kill rule. (b) Plain cargo compiles with the authored `-Z threads=0` (all cores; only the admission scheduler bounds it): stdio_binary_mutations peaks 1538-2000 MB plain vs about 600 MB in the repo's unit ledger (`units.jsonl`), hub_sourcing_editor/viewer_app 1.8-2.6 GB. The crate itself did not change (last commit 2026-11-26).
3. Fixes (root cause, both):
   - Warden law: a ceiling overrun is cancelled only when the host really lacks memory (`mayCancel` = available below the guard line or swap busy, the same gate every other victim cancel already had); otherwise it is only reported. File: `🛡️warden/🟦️.ts` (2 lines moved/changed). The running warden restarted itself on the code digest change.
   - Plain cargo front end: new `🎟️admission/🧵️plain-cargo/⚙️.toml` appends `-Z threads=2` after the authored flags; `native-wasm-build.sh` (NATIVE=1) passes it with `--config`. Needs a rebuild of the dep graph in `/Users/ueli/t/src-wasm` (rustflags are part of the fingerprint).
## Tests
- `🛡️warden/🧪️tests/🟦️.ts`: new assertions in the ceiling test (critical pressure with 9000 MB available: report only, no signal, no cancel record); file 63 pass, 0 fail.
- `🎟️admission/🧪️tests/🧵️plain-cargo/🟦️.ts`: bound is the last `-Z threads`, 1..4, authored link args kept; `cargo config get` as oracle; 2 pass.
## Verification
`cargo build -j 2 --manifest-path 🌎️hub/Cargo.toml -p semio-s-artifact-stdio-binary-mutations --target wasm32-wasip2 --profile prototype` with the native profile and the plain-cargo bound (`warden-verify.sh`, cold target `/Users/ueli/t/src-warden`): exit 0, no warden cancel. Sampled peak rss of the crate's rustc 1094 MB (before: 1538 to 2000 MB, killed). Note: the crate is in the hub workspace, so `--manifest-path 🌎️hub/Cargo.toml` is required from the root.
Correction: the warden itself measured 1547 to 1597 MB for this rustc (its accounting is higher than my 1094 MB `ps` rss sample; thread bound did not bring it under 1536 MB), and it only logged "reported" (3 lines), never cancelled. So the warden-law fix is what unblocks the build; the thread bound lowers peaks of other units but this crate stays slightly above its 1536 MB library ceiling and should still be carved or listed (carving entry with measured 1597 MB) by whoever owns the policy.

## Carving list
Entries added to `unitCeiling.carving` in `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🧬️schema/🔣️.json` (all `wasm32-wasip2`, the same shape as the existing entries):

| crate | measuredMegabytes | budgetMegabytes | action |
|---|---|---|---|
| `semio_s_artifact_stdio_binary_mutations` | 1597 | 1757 | split-families |
| `semio_hub_sourcing_editor_app` | 2600 | 2860 | split-app-fleet |
| `semio_hub_sourcing_viewer_app` | 2600 | 2860 | split-app-fleet |

Budget rule deviation: the request asked for peak x 1.25 rounded up to 64 MB. The test `🧪️tests/🧢️unit-ceiling/🟦️.ts` (line 31) requires every entry at most `ceil(measured x 1.1)`, and every existing entry follows that, so the budgets use the 10 percent cap, not 1.25 and not 64 MB rounding. The 64 MB rounding would also breach the cap (1597 x 1.1 = 1757, rounding to 1792 is over it).

Measured figures: stdio_binary_mutations 1597 MB is today's peak with the thread bound (the warden log also holds a pre-bound 2000 MB peak, not used). The sourcing apps use the 2.6 GB upper figure for both; the warden log maxima are 2267 MB (editor) and 2585 MB (viewer), so 2600 is the conservative choice (a budget below a real peak would cancel the unit).

Placement: stdio_binary_mutations after `semio_s_artifact_stdio_binary_io_registry`; the two apps after `semio_hub_process_viewer_app`.

## Test result
`repo test-file 🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🧪️tests/🧢️unit-ceiling/🟦️.ts` (bun is not on PATH, so `repo test-file` was used): 13 pass, 0 fail (final run).

Pre-existing failures, fixed:
- "the policy and the verdict are closed by the schema": `semio_s_artifact_energy_model_mutations|wasm32-wasip2` budget was 7800 against a measured 7089 (cap ceil(7089 x 1.1) = 7798). Budget set to 7798; measured unchanged.
- "Law: no unit of this machine's real ledger exceeds its compile-memory budget without being on the carving list": in the earlier run it listed about 90 unlisted units from `.cache/b/r/m/components/build-telemetry/units.jsonl` (for example `semio_s_artifact_bim_model_schema` 2455 MB, `semio_s_artifact_stdio_pdf_model_object` 1782 MB). Re-run against the current sources, the same ledger gives 0 exceeded: the verdict only counts rows whose source size matches the current source (`freshUnitObservationsV1`), so the earlier rows were fresh for the sources of that moment and are stale now. No entries were added for them: a carving entry needs a current measurement, and the ledger rows are not one. The test was not weakened and reads the same machine-local ledger. If the rows become fresh again (the crates change back or are rebuilt) the test will report them again and they must be carved or listed with their measured peaks.

The three new entries pass the minimum, the 10 percent cap and the uniqueness checks.
Schema file: the working tree diff against HEAD is limited to the three carving entries and the energy budget (an accidental reformat of `RefusalV1` was reverted).
No warden logic changed. No git commands that modify the repository were run.
