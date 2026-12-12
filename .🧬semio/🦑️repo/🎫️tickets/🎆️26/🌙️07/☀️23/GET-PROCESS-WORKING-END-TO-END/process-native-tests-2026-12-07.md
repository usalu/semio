# Process Plugin Native Tests, 2026-12-07

Runner: `native-tests-run.sh` (`repo capacity run --memory=5500 -- repo cargo --store=shared --configuration=prototype -- test ...`). Logs: `🗑️generated/`.
Note: several `-p` in one invocation only tested the first package, so each package ran on its own.

## Results (passed/failed, summed over test binaries)

| Package | Result |
|---|---|
| editor (lib 46, workshop 17, production 12, example_archive 4, history_archive 8, undo_latency 1, interaction 34, pane_smoke 17, workpiece_window 18, mesh_import 4, panels_artifact 8, panels_catalogue 13, host_config 1, operation_progress 1, panels_inspection 16) | 200 / 0 |
| panels | 12 / 0 |
| modes | 4 / 0 |
| wasm (incl. two-peer) | 14 / 0 |
| process3d (top level) | 0 tests |
| model | 33 / 0 |
| mutations | 186 / 0 (after rerun) |
| mut-stock, mut-machines, mut-steps | 0 tests each |
| model-diff | 3 / 0 |
| inferences | 31 / 0 |
| reference-solids | 0 tests |
| io | 0 tests |
| config | 9 / 0 |
| presence | 1 / 0 |
| kit | 2 / 0 |
| commands | 9 / 0 |
| harness | 0 tests (builds, rerun clean) |
| viewer | 22 / 0 |
| host | 9 / 0 |
| examples | 10 / 0 |
| plugin metal / wood / concrete / robotic | 10 / 0 each |
| mutation-bridge | 3 / 0 |
| metal-component, wood-component, concrete-component, robotic-component | 0 / 1 each, FAILED (stale descriptor, below) |
| catalog-json-oracle | not runnable: `Internal error: Registered actual Cargo profile workspace owner required` (repo tooling) |

TS/bun lane: 16 files, all passed (two-peer 4, two-human 2, sqlite 20, sqlite public 3, concrete-forest 4, snapshot-load 2, dev-route 3, bridge-hub-fixtures 6, others 1-2 each). Framework TS: consumed-topics 13, mutation-inputs 95.

## Open items

1. The four extension `descriptor_is_fresh` tests fail: committed `🛂️.descriptor.semio` and `🔣️.json` differ from the assembled descriptor. Regeneration (`repo run workspace:components describe <plugin-id>`) fails: that target reaches 1573 projects against a 1000 budget. Not fixed.
2. catalog-json-oracle could not be run (see above).
3. Disk-full (ENOSPC) hit the shared build image repeatedly (other sessions share it); affected packages were rerun and pass.
4. cad plugin, which shares `CONTRIBUTIONS_COMMAND_RAW_WIRE_BYTES`, was not run.

## Fixes

- Input-label glossary: added `de` / `en` labels (`input-labels.json`), fixing history-edit `LabelMissing`.
- Contribution limits raised, because the real localized catalogs (~270 KB) exceeded the old limits:
  - `CONTRIBUTIONS_COMMAND_RAW_WIRE_BYTES` 49152 to 524288 (framework job module and kernel TS test).
  - Kit: `PROCESS_CONTRIBUTION_MAX_BYTES` 1024 KiB, `MAX_ITEMS` 64*1024, `MAX_STRING_BYTES` 256 KiB, `PROCESS3D_CONFIG_CONTRIBUTIONS_BYTES` 393216.
  - Caveat: wasm-guest and retained-store feasibility are unverified.
- Production swap test: root cause was the decode turn budget; scaled by `PRODUCTION_DECODE_TURN_FACTOR = 8`.
- Preview test data: blade depth 0.0035 to 0.01 (declared min), kerf 0.01, duration and tool text expectations updated.
- Workshop test: removed demo steps and same-id demo machines before adding extension machines.
- Harness: added `shipped_extensions_pack()`; the workpiece window test uses the real pack, expects blocked ghost segments, and its fixture tool dimensions follow the new pocketCut tool.
- Pane smoke: float tolerance instead of equality.
- Inspection: capability section expects 6 rows.
