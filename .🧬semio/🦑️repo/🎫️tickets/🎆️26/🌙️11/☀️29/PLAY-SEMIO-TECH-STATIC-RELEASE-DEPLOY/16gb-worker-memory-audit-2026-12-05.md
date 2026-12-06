# 16 GB Worker Memory Audit (2026-12-05)

Read-only audit of compile and link units whose observed or predicted peak memory exceeds 2.5 GiB (2560 MiB). PROBLEM means above 4 GiB (4096 MiB), the fleet worker limit for a single rustc or link unit. WARNING means above 2.5 GiB. No builds, no `repo` commands and no git writes were run.

## Method

- Observed peaks: `peakRssBytes` in `.cache/b/r/m/components/build-telemetry/units.jsonl` and `units-darwin-arm64.jsonl`, the ticket file `🗑️generated/wpF63d4-compiler-observations.jsonl` (keys carry crate, target, profile, kind), and unit-cache records `.cache/b/r/m/u/x/*.jsonl` (crate only, hashed keys, no target or profile).
- Unit-cache records have no target, so their crate-level maximum is applied conservatively to every target of that crate. Profiles are shown as recorded (`n/r` = not recorded).
- Ticket-measured peaks: `energy-snapshot-peak.md`, `puzzle-component-carve-2026-12-04.md`.
- Predicted peaks: `measuredMegabytes` of `unitCeiling.carving` and `finalLinks` in the admission policy (see Ceiling configuration).
- Class uses the larger of observed and policy-measured values. Wall seconds are from the record holding the observed peak (`units` wallMs, unit-cache `milliseconds`, or ticket value); blank where not recorded.
- Profiles differ between runs (LTO off vs ThinLTO, cgu 16 vs 256), so one crate can have several peaks; the table keeps the highest.

## Units over 2.5 GiB (52 rows, 31 over 4 GiB), sorted by peak

| # | Crate | Target | Profile | Kind | Observed MiB | Policy measured MiB | Policy budget MiB | Max MiB | Wall s | Class | Source |
|---|---|---|---|---|---:|---:|---:|---:|---:|---|---|
| 1 | `semio_hub_stdio_component` | wasm32-wasip2 | n/r | n/r |  | 9306 | 9820 | 9306 |  | PROBLEM (>4 GiB) | admission policy carving (serial-backend) |
| 2 | `semio_hub_stdio_office` | wasm32-wasip2 | n/r | n/r |  | 9288 | 9820 | 9288 |  | PROBLEM (>4 GiB) | admission policy carving (split-app-fleet) |
| 3 | `semio_hub_stdio` | wasm32-wasip2 | n/r | n/r |  | 8953 | 9450 | 8953 |  | PROBLEM (>4 GiB) | admission policy carving (split-app-fleet) |
| 4 | `semio_hub_process_component` | wasm32-wasip2 | n/r | n/r |  | 8944 | 9800 | 8944 |  | PROBLEM (>4 GiB) | admission policy carving (thin-lto-closure) |
| 5 | `semio_s_artifact_energy_model_initialization` | wasm32-wasip2 | n/r | n/r | 8205 | 5600 | 6160 | 8205 | 317.7 | PROBLEM (>4 GiB) | admission policy carving (split-families); ticket; ticket energy-snapshot-peak.md, status-and-build-speed-2026-12-02.md (8,205 MiB RSS) |
| 6 | `semio_hub_cad_component` | wasm32-wasip2 | n/r | n/r |  | 8036 | 8500 | 8036 |  | PROBLEM (>4 GiB) | admission policy carving (thin-lto-closure) |
| 7 | `curation_unit` | host | n/r | n/r |  | 7737 | 8200 | 7737 |  | PROBLEM (>4 GiB) | admission policy carving (split-tests) |
| 8 | `semio_s_artifact_energy_model_mutations` | wasm32-wasip2 | n/r | n/r | 5103 | 7089 | 7798 | 7089 | 393.4 | PROBLEM (>4 GiB) | admission policy carving (split-families); unit-cache u/x; unit-cache u/x record (crate-level, target unknown) |
| 9 | `semio_hub_puzzle_component` | wasm32-unknown-unknown | release+lto-off+cgu-16 | cdylib | 6536 | 6148 | 6500 | 6536 | 12.0 | PROBLEM (>4 GiB) | admission policy carving (thin-lto-closure); telemetry units.jsonl; ticket; ticket puzzle-component-carve-2026-12-04.md (ThinLTO 6,536 MiB, grant 7,516 MiB) |
| 10 | `semio_s_artifact_process_process3d_editor` | host | n/r | n/r | 4318 | 6231 | 6600 | 6231 | 140.5 | PROBLEM (>4 GiB) | admission policy carving (split-tests); unit-cache u/x; unit-cache u/x record (crate-level, target unknown) |
| 11 | `semio_hub_puzzle_component` | wasm32-wasip2 | n/r | n/r | 3658 | 6148 | 6500 | 6148 | 12.1 | PROBLEM (>4 GiB) | admission policy carving (thin-lto-closure); unit-cache u/x; unit-cache u/x record (crate-level, target unknown) |
| 12 | `semio_hub_raster_component` | wasm32-wasip2 | n/r | n/r |  | 6062 | 6400 | 6062 |  | PROBLEM (>4 GiB) | admission policy carving (serial-backend) |
| 13 | `editor_commands` | host | n/r | n/r |  | 6003 | 6604 | 6003 |  | PROBLEM (>4 GiB) | admission policy carving (split-tests) |
| 14 | `editor_store_slot` | host | n/r | n/r |  | 5496 | 6046 | 5496 |  | PROBLEM (>4 GiB) | admission policy carving (split-tests) |
| 15 | `semio_hub_puzzle` | wasm32-unknown-unknown | release+lto-off+cgu-16 | lib | 3824 | 5274 | 5800 | 5274 | 78.6 | PROBLEM (>4 GiB) | admission policy carving (split-app-fleet); telemetry units.jsonl |
| 16 | `semio_hub_flow_component` | wasm32-wasip2 | n/r | n/r |  | 5105 | 5600 | 5105 |  | PROBLEM (>4 GiB) | admission policy carving (serial-backend) |
| 17 | `semio_hub_space_component` | wasm32-wasip2 | n/r | n/r |  | 5055 | 5300 | 5055 |  | PROBLEM (>4 GiB) | admission policy carving (serial-backend) |
| 18 | `process3d_example_archive_door` | unknown (unit-cache) | n/r | n/r | 4837 |  |  | 4837 | 70.7 | PROBLEM (>4 GiB) | unit-cache u/x; unit-cache u/x record (crate-level, target unknown) |
| 19 | `semio_hub_sourcing_component` | wasm32-wasip2 | n/r | final link |  | 4824 | 5307 | 4824 |  | PROBLEM (>4 GiB) | admission policy finalLinks (split-component) |
| 20 | `semio_hub_note_component` | wasm32-wasip2 | n/r | n/r |  | 4814 | 5290 | 4814 |  | PROBLEM (>4 GiB) | admission policy carving (split-component) |
| 21 | `semio_s_artifact_energy_model_snapshot` | wasm32-wasip2 | n/r | n/r | 4693 | 4464 | 4910 | 4693 | 262.4 | PROBLEM (>4 GiB) | admission policy carving (split-families); ticket; ticket energy-snapshot-peak.md (4,693 MiB) |
| 22 | `semio_s_artifact_gis_gismap` | host | n/r | n/r |  | 4584 | 5043 | 4584 |  | PROBLEM (>4 GiB) | admission policy carving (split-app-fleet) |
| 23 | `semio_hub_procedural_component` | wasm32-wasip2 | n/r | n/r |  | 4553 | 4800 | 4553 |  | PROBLEM (>4 GiB) | admission policy carving (serial-backend) |
| 24 | `semio_os_mcp` | host | n/r | n/r | 4443 | 3819 | 4200 | 4443 | 7.3 | PROBLEM (>4 GiB) | admission policy carving (split-families); unit-cache u/x; unit-cache u/x record (crate-level, target unknown) |
| 25 | `semio_s_artifact_puzzle_2d_retained` | host | n/r | n/r | 661 | 4366 | 4803 | 4366 | 4.1 | PROBLEM (>4 GiB) | admission policy carving (split-app-fleet); unit-cache u/x; unit-cache u/x record (crate-level, target unknown) |
| 26 | `semio_hub_stdio_office_component` | wasm32-wasip2 | n/r | n/r |  | 4231 | 4470 | 4231 |  | PROBLEM (>4 GiB) | admission policy carving (serial-backend) |
| 27 | `semio_s_artifact_puzzle_2d_v1` | host | n/r | n/r | 904 | 4227 | 4650 | 4227 | 18.8 | PROBLEM (>4 GiB) | admission policy carving (split-app-fleet); unit-cache u/x; unit-cache u/x record (crate-level, target unknown) |
| 28 | `semio_s_plugin_sourcing_beams_component` | wasm32-wasip2 | n/r | final link |  | 4221 | 4644 | 4221 |  | PROBLEM (>4 GiB) | admission policy finalLinks (split-component) |
| 29 | `semio_s_plugin_sourcing_slabs_component` | wasm32-wasip2 | n/r | final link |  | 4196 | 4616 | 4196 |  | PROBLEM (>4 GiB) | admission policy finalLinks (split-component) |
| 30 | `semio_s_artifact_sourcing_curation_pane_smoke` | host | n/r | n/r |  | 4116 | 4528 | 4116 |  | PROBLEM (>4 GiB) | admission policy carving (split-tests) |
| 31 | `semio_s_plugin_sourcing_windows_component` | wasm32-wasip2 | n/r | final link |  | 4116 | 4528 | 4116 |  | PROBLEM (>4 GiB) | admission policy finalLinks (split-component) |
| 32 | `semio_s_artifact_flow_flow_unit_tests` | wasm32-wasip2 | n/r | n/r |  | 4010 | 4300 | 4010 |  | WARNING (>2.5 GiB) | admission policy carving (split-tests) |
| 33 | `semio_hub_flow` | wasm32-wasip2 | n/r | n/r |  | 3925 | 4200 | 3925 |  | WARNING (>2.5 GiB) | admission policy carving (split-app-fleet) |
| 34 | `semio_s_artifact_sourcing_curation` | wasm32-wasip2 | n/r | n/r |  | 3653 | 3900 | 3653 |  | WARNING (>2.5 GiB) | admission policy carving (split-families) |
| 35 | `semio_s_artifact_stdio_pdf_model` | wasm32-wasip2 | n/r | n/r | 2882 | 3525 | 3720 | 3525 | 16.4 | WARNING (>2.5 GiB) | admission policy carving (split-families); unit-cache u/x; unit-cache u/x record (crate-level, target unknown) |
| 36 | `semio_s_artifact_process_process3d_harness` | host | n/r | n/r | 3401 | 2256 | 2482 | 3401 | 260.3 | WARNING (>2.5 GiB) | admission policy carving (split-tests); unit-cache u/x; unit-cache u/x record (crate-level, target unknown) |
| 37 | `semio_s_artifact_stdio_binary_io_registry` | wasm32-wasip2 | n/r | n/r | 1255 | 3167 | 3350 | 3167 | 15.0 | WARNING (>2.5 GiB) | admission policy carving (split-app-fleet); unit-cache u/x; unit-cache u/x record (crate-level, target unknown) |
| 38 | `semio_os_mcp_plugin_runtime` | host | n/r | n/r | 1668 | 3127 | 3440 | 3127 | 55.7 | WARNING (>2.5 GiB) | admission policy carving (split-families); unit-cache u/x; unit-cache u/x record (crate-level, target unknown) |
| 39 | `semio_plugin_tests_06` | host | n/r | n/r |  | 3060 | 3360 | 3060 |  | WARNING (>2.5 GiB) | admission policy carving (split-tests) |
| 40 | `semio_s_artifact_bim_model_snapshot` | wasm32-wasip2 | n/r | n/r |  | 3016 | 3190 | 3016 |  | WARNING (>2.5 GiB) | admission policy carving (split-families) |
| 41 | `semio_s_artifact_stdio_pdf_model` | wasm32-unknown-unknown | release+lto-off+cgu-16 | lib | 2882 |  |  | 2882 | 16.4 | WARNING (>2.5 GiB) | telemetry units.jsonl; unit-cache u/x; unit-cache u/x record (crate-level, target unknown) |
| 42 | `semio_s_artifact_puzzle_3d_editor` | wasm32-unknown-unknown | release+lto-off+cgu-16 | lib | 1326 | 2852 | 3138 | 2852 | 102.2 | WARNING (>2.5 GiB) | admission policy carving (split-families); telemetry units.jsonl |
| 43 | `semio_hub_sourcing` | wasm32-wasip2 | n/r | n/r |  | 2824 | 3100 | 2824 |  | WARNING (>2.5 GiB) | admission policy carving (split-app-fleet) |
| 44 | `semio_hub_energy` | unknown (unit-cache) | n/r | n/r | 2790 |  |  | 2790 | 259.4 | WARNING (>2.5 GiB) | unit-cache u/x; unit-cache u/x record (crate-level, target unknown) |
| 45 | `semio_s_artifact_stdio_txt_tests` | wasm32-wasip2 | n/r | n/r | 1985 | 2705 | 2900 | 2705 | 106.6 | WARNING (>2.5 GiB) | admission policy carving (split-app-fleet); unit-cache u/x; unit-cache u/x record (crate-level, target unknown) |
| 46 | `semio_plugin_actor_input` | host | prototype+lto-off+cgu-256 | lib | 2632 |  |  | 2632 | 61.7 | WARNING (>2.5 GiB) | telemetry units.jsonl; ticket wpF63d4 observations; unit-cache u/x; unit-cache u/x record (crate-level, target unknown) |
| 47 | `semio_plugin_actor_input` | wasm32-unknown-unknown | release+lto-off+cgu-16 | lib | 2632 |  |  | 2632 | 61.7 | WARNING (>2.5 GiB) | telemetry units.jsonl; unit-cache u/x; unit-cache u/x record (crate-level, target unknown) |
| 48 | `semio_plugin_actor_input` | wasm32-wasip2 | n/r | n/r | 2632 | 2366 | 2500 | 2632 | 61.7 | WARNING (>2.5 GiB) | admission policy carving (split-families); unit-cache u/x; unit-cache u/x record (crate-level, target unknown) |
| 49 | `semio_s_artifact_sourcing_curation` | host | n/r | n/r |  | 2628 | 2891 | 2628 |  | WARNING (>2.5 GiB) | admission policy carving (split-families) |
| 50 | `semio_s_artifact_puzzle_5d_tests` | wasm32-unknown-unknown | release+lto-off+cgu-16 | lib | 1454 | 2614 | 2876 | 2614 | 57.5 | WARNING (>2.5 GiB) | admission policy carving (split-tests); telemetry units.jsonl |
| 51 | `semio_hub_sourcing_editor_app` | wasm32-wasip2 | n/r | n/r |  | 2600 | 2860 | 2600 |  | WARNING (>2.5 GiB) | admission policy carving (split-app-fleet) |
| 52 | `semio_hub_sourcing_viewer_app` | wasm32-wasip2 | n/r | n/r |  | 2600 | 2860 | 2600 |  | WARNING (>2.5 GiB) | admission policy carving (split-app-fleet) |

## Non-compiler item: graph-read slice worker

- Peaks of 4.8 to 5.5 GB in the graph-read slice worker. `graph-slice-resume-2026-12-04.md` (line 7): worker over its 3,944 MB reservation at 4,780 MB; `status-and-build-speed-2026-12-02.md` (line 194): a slice worker cancelled at 5,173 MiB against a 3,999 MiB grant under critical pressure.
- Class: PROBLEM (above 4 GiB). It is not a rustc unit, so `unitCeiling` does not govern it; its reservation and growth path belongs to the host capacity gate.

## Ceiling configuration

- Policy file: `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🧬️schema/🔣️.json`, `definitions.Policy.const.unitCeiling` (source of truth; ADMISSION_POLICY_V1 spreads it in `.../admission/🟦️.ts`).
- Class `16g`: hostMegabytes 16384, libraryMegabytes 1536, finalMegabytes 4096, finalBackend serial. workerClass 16g. enforcement `report` (over-budget units are reported, not refused, until flipped to `fail`).
- Carving: 124 entries (each budget at least measured peak, at most +10 %). finalLinks: 4 (semio_hub_sourcing_component 4824 MiB, semio_s_plugin_sourcing_beams/slabs/windows_component 4116-4221 MiB, grant 4528-5307 MiB).
- Families: regex shard families with class measurement and budget (e.g. cad_editor test links 7082 MB; ifc2x3 3440 MB).
- Budget helpers: `.../admission/🏔️ceiling/🟦️.ts` (`unitBudgetMegabytesV1`, `unitCeilingVerdictV1`, `unitCeilingAlarmV1`). Enforcement wiring: `🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/📜️script.ts` lines 151-156 and 413.
- Other memory knobs in the same schema: maximumReserveBytes 6442450944 (6 GiB), reserveBasisPoints 2500, componentFinalBytes 6442450944, componentLeanFinalBytes 3221225472, floorBytes 268435456, available.marginBasisPoints 1500.
- Host floor per `📓️build-guide.md` line 34: 12.5 % of RAM clamped to 1536-4096 MB (2048 MB on 16 GB). Bazel workers: heap 1536 MB each (build-guide line 48).
- Test fixtures pin libraryMegabytes 1536 and a 2000+ MB unit as over budget (`unit-cache/🧪️tests/🧠️preflight/`).

## Caveats

- Policy budgets for `cdylib` finals are 4096 MiB (finalMegabytes), so every row above 4096 MiB that is a final link is over its own budget, not only over the 4 GiB threshold.
- Telemetry rows for components were recorded with LTO off; ThinLTO runs (release recipe) peak higher (puzzle component 6,536 MiB measured).
- Several policy carving targets have no telemetry in this checkout; their numbers are the policy measurements only.
