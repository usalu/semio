# GIS native load harness

Status: written, NOT yet compiled or run. At write time `df` showed 4.5 GiB free on `/System/Volumes/Data` (gate: 8 GiB), so no cargo was started. The language-agnostic fixture and its Ajv/independent-reducer oracle did run and pass (`repo test-file`, 2 pass). First measured numbers: none yet (see the last section for the command).

## What it does
A Rust integration test in `semio-os-mcp-workspace` (target `gis_native_load`) opens the real `gis` component through `open_plugin_artifact_channel_scoped` (the gateway's own channel constructor, production `🎚️config` host driver and operation policies, not the test fixtures). It creates the genesis document of one GIS app exactly as `artifact_create` does (`activate`, `ReadArtifact`), then loads that pack/spr into a fresh guest instance through `PluginArtifactChannel::load_document_measured`. That is the same stepped `DocumentArchiveLoadHost` archive load, `exchange_sequenced`, guest poll, maintenance ladder and hydration as `load_archive_carrier`, but stopped by a turn limit instead of the wall clock. An unfinished load discards its instance and still reports.

Reported: finished, turns (polls), steps (`completed` of the last status), total, guest drive steps, execution fuel, guest slices by exit kind (host call, pending, other, error, each with instructions), retained items and copy bytes booked, completed-by-turn series, wall time (informational only, never asserted).

## Budgets (fixture `🧫️fixtures/gis-native-load.json`)
Per load, all deterministic counts: finished within `turnLimit`; steps per pack byte <= 0.1 (3 KB terrain: <= about 290 steps); turns per KiB <= 10; slices per step <= 12; drive steps per step <= 12; fuel per pack byte <= 8000 (about 23 M fuel for the terrain, i.e. about 1 s at the roughly 30 M fuel/s seen in the 16.5 M-fuel-per-0.55 s poll trace). Today's known numbers (2690 steps, 264 polls, about 100 round trips per step) break all of them, so the two document tests fail until the defect is fixed.

## Files
- Test: `🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/🏠️workspace/🧪️tests/⏱️gis-native-load/🦀️.rs` (3 tests: `the_load_budget_verdicts_follow_the_fixture` pure, `a_gis_terrain_genesis_document_loads_within_the_native_load_budget`, `a_gis_map_genesis_document_loads_within_the_native_load_budget`)
- Fixture, schema, TS oracle: same dir, `🧫️fixtures/gis-native-load.json`, `gis-native-load.schema.json`, `gis-native-load.test.ts`
- Registered in `🌉️mcp/🪟️workspace-host/📦️packages/🦀️rust/Cargo.toml` (`[[test]] gis_native_load`, dev-deps `semio-plugin-interpreter`, `semio-plugin-interpreter-instance`; `Cargo.lock` entry updated by hand)
- New driver: `🌉️mcp/🏠️workspace/📨️plugin-artifact-channel/📏️document-load-report/🦀️.rs` (`DocumentLoadReport`, `load_document_measured`), mounted in the channel `🦀️.rs`
- Counters: `🌉️mcp/🏠️workspace/📨️plugin-artifact-channel/🔁️native-poll/🦀️.rs` (thread-local drive-step count); `🔌️plugin/🖥️host/🔁️poll/🎛️session/🦀️.rs` (`execution_fuel_spent`); `🔌️plugin/🧠️interpreter/🏗️instance/▶️invocation/🦀️.rs` + instance `🦀️.rs` (slice exit counters always on, `SliceExits`, `slice_exits`, `reset_slice_exits`; a thread-local cell bump per slice, `SEMIO_GUEST_PROFILE` printing unchanged)

## How to run
Needs the retained `gis` component model (the launcher publication, as the `note` long test needs); otherwise the document tests print `skipped:` and return. Gate: no `cargo build|rustc` running and at least 8 GiB free.
`repo test-rust semio-os-mcp-workspace::gis_native_load::a_gis_terrain_genesis_document_loads_within_the_native_load_budget` (parallelism 1), with `--nocapture` semantics for the `[gis-native-load] {json}` line, or `SEMIO_GIS_NATIVE_LOAD_REPORT=<path>` to write the JSON measurement. Pure law: `repo test-file .../gis-native-load.test.ts`.

## Caveats
- Written blind: first compile may need small fixes (import paths, `Debug` bounds).
- Counters are thread-local; the test asserts they are nonzero, so a guest running off-thread fails loudly instead of passing.
- Component-model compile of the 138 MB wasm dominates the first run; the load itself is capped at 80 (terrain) or 120 (map) turns, about 45 to 65 s at today's 0.55 s per poll.

## Live owner preflight

Restored the live workspace lib `gis_native_load` test module and interpreter dev dependencies; restored the measured channel owner, native drive-step counter, original execution receipt observation, and per-thread interpreter slice exit counters. The fuel report subtracts the instance total at the start of loading. Five changed Rust sources passed tree-sitter parsing; no Rust compiler or runtime verdict was obtained. The selectors and required prototype model environment are recorded in `gis-projection-real-guest-law.md`. A successful native load assertion without a `[gis-native-load]` measurement can be a model-discovery skip and is not load evidence.
