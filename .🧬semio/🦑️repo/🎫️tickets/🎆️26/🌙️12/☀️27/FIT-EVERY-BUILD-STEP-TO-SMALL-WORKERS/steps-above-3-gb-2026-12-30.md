# 📏️ Steps above 3 GB, by measured peak (30 December, 05:25)

Script: `steps-above-3-gb.py 3000 10` (unit telemetry and guard alarms of the hub, last 10 days), plus the records named in the table. Largest value seen, not an average.

| # | Step | Peak MB | Source | State of the cut |
|---|---|---|---|---|
| 1 | Tool sealing `🏛️seal` | 13,977 | guard, 24 Dec, 7 times | `sealed-build-memory` live since 28 Dec; no alarm above 3 GB for it since. Peak after it: not measured here |
| 2 | Type check, TypeScript 5.9.3: UI sample in one run | 13,054 | sample run, 28 Dec | `typecheck-native-stage`: 4,088 in one run, split at 96 files in the stage |
| 3 | the same: rest of the framework / plugins / hub | 10,045 / 9,830 / 8,081 | the same | 3,251 / 2,930 / 2,591 |
| 4 | the same: one landing, 23 roots | 6,309 | 27 Dec | 2,053 |
| 5 | `semio_os_mcp_plugin_runtime` (host library) | 9,348 | g1-m20, 28 Dec | read only; stage `plugin-runtime-without-semio-plugin` cuts how often it is built (135 of 540 packages), not the peak |
| 6 | `semio_hub_architect_component` (wasm, final) | 8,131 | g1-m02, 28 Dec | nothing begun |
| 7 | Plain `tsc` started by sessions past our command | 7,384 and 6,356 | guard, 27 Dec, ended by it | not a repo step |
| 8 | Sealed `repo` program (script) | 6,016, 4,172 | guard, 28 and 29 Dec | booking not seen by the guard, see `plan-2026-12-28.md` |
| 9 | `cargo … --configuration=release --parallelism=64` | 4,630 | guard, 26 Dec | the sum of its units, not one step |
| 10 | `🚪️door` | 4,116 | guard, 26 Dec, 6 times | not looked at |
| 11 | `semio_s_artifact_bim_model_snapshot` (wasm) | 4,037 | guard, 23 Dec | not in the unit telemetry above 1.6 GB since |
| 12 | `semio_draw_member_decode` (wasm) | 3,625 | guard, 24 Dec, 9 times | the same |
| 13 | `semio_s_plugin_flow_brep_component` (wasm, cdylib) | 3,067 | unit telemetry, 26 Dec | the only one of 3,569 measured units above 3,000 |
| 14 | `semio_plugin_actor_input_decoder` (wasm) | 3,022 | guard, 26 Dec, 64 times | 2,275 in the telemetry of the same day |

**Order of work:** 2 to 4 (every landing and every health check pays them, one stage cuts them all), then 5, then 6.

Limits: the hub's telemetry ends 29 December, 12:46. Workers' own peaks are only in it where the hub recorded them.
