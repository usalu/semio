# Checks of the energy model artifact without a Rust build

Run on 2026-12-23. `A` = `✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any`, `T` = this ticket, `py` = the repo-managed CPython 3.14.4 (`.cache/b/t/m/python/interpreters/…`), run with `-I -B`. No Rust, cargo or wasm build was run.

## TypeScript tests: not run

The coordinator stopped all `repo test-file` runs because they compete with the builds. No TypeScript test or typecheck has a result.

| File | State |
|---|---|
| `A/✏️editor/🎭️modes/✏️edit/🪟️windows/🧊️model/🧵️gestures/🧪️tests/🔮️oracle/🟦️.ts` | started, waited for memory, cancelled (exit 130), no result |
| renderer `🧪️tests/🧭️open-with/🟦️.ts`, `🧪️tests/💾️media-export-and-natural-files/🟦️.ts` | not run |
| `A/✏️editor/📊️results/🧪️tests/🟦️.ts`, `A/🧵️simulation-session/📮️publication/🧪️tests/🟦️.ts` | not run |

The last two are not `test-file` targets: they export `verifyEnergyResultReadOracle` and `verifyEnergyPublicationOracle`, and `repo test-file` refuses them ("no runner"). Run them with `repo run @semio-tech/energy-model-rs:verify-results-source` and `:verify-publication-source` (both typecheck first; neither builds Rust).

## Python oracles

| Check | Result |
|---|---|
| `py T/🧪️drive-mutation-oracle.py` (every scenario of `A/🧪️tests/🏛️mutate-energy-model-1/🐍️.py`, stub harness, no Rust subject) | first run: 310 catalog kinds, 301 Python kinds, 29 failures, 22 coverage problems. Now: 310 kinds, 620 vectors, 1241 handlers, 0 failed, 0 coverage problems |
| `py T/🧪️drive-bestest-oracle.py` (`🏛️simulate-bestest-energyplus`, committed references only) | 29 handlers, 0 failed |
| epJSON importer `🧪️tests/🔬️unit/🐍️.py` | pass |
| gbXML importer `🧪️tests/🔬️unit/🐍️.py --check` | exit 0 |
| `py T/🐍️results-pmv-oracle.py` | 11 of 11 within 0.05 |
| `T/🐍️results-ledger-oracle.py`, `T/🐍️results-tariff-oracle.py` (on copies, they rewrite their input) | 0 differences from the committed fixtures (relative tolerance 1e-9) |
| `T/🧪️weather-summary-oracle.py` on `A/🧪️tests/🧫️fixtures/🌦️denver-tmy/🌦️.epw` | equal to `📈️summary/🔣️.json` with `/usr/bin/python3` 3.9; with 3.14 the means differ by about 1e-14 (compensated `sum`), so a consumer must compare with a tolerance |
| engine `🌡️zone_hvac` and `🌰️kernel/🔋️battery` `🐍️reference.py` (on copies) | equal to the committed fixtures |
| `A/🧪️tests/🏛️export-epjson-runs-in-energyplus/🐍️.py` | not run: needs EnergyPlus, `jsonschema` and the Rust subject's bytes |

`jsonschema` is in no local interpreter or uv cache, so the schema checks use Ajv.

## Fixed

- Python vocabulary: added the nine missing kinds (five glazing optics, four PV thermal) and the missing `import math` in `🔌️power-and-plant/🐍️.py`.
- Vectors: authored 18 cases for the nine kinds and the 8 glazing and gas create/delete cases (from their Rust leaf scenarios) with `T/🐍️author-missing-mutation-vectors.py`. The expected values are stated in that script, not computed by the oracle. The 8 create/delete cases are `include_str!`'d by the Rust mutate case and were missing on disk.
- `🥒️.feature`: rows for the nine kinds in both outlines.
- `change-model-version` refusal outcome: `path` was `["target"]`, the Rust diff and the oracle both give `[""]` (the rejected value).
- Identity round-trip: the oracle's carrier reader and printer expected a quoted child target URI and sorted record members; the committed `.dsl.semio` writes target members unquoted and records in declaration order.

## JSON parse and schema checks

`repo tools exec --light node -- T/🧪️check-energy-json-schemas.mjs`

| Check | Result |
|---|---|
| Parse all JSON of the energy plugin | 4015 files, 0 errors |
| Parse the three framework fixtures changed today (open-with, chart, action address) | pass |
| Compile the artifact's JSON schemas | 349 compiled |
| Applied mutation payloads against their leaf schema and the aggregate union | 311 of 311 both |
| Entity catalogue, publication fixture against their schemas | pass |
| Results window config files present | 4 of 4 (no committed data to validate) |
| Vector snapshots against `A/🧬️schema/📸️snapshot/🔣️.json` | 1240 of 1240 fail |
| Vector diffs against `A/🧬️schema/🔺️diff/🔣️.json` | 620 of 620 fail |
| Duplicate `$id` | viewer config and presence reuse the editor's `$id`; `🔺️diff/🧊️reference` reuses the diff's |

The last three rows were not fixed; neither schema file is among today's changes.

- The snapshot schema forbids `structure` and `zones`, which every committed vector carries. `A/🧬️schema/🔣️.json` lists them but requires `resultsJson`.
- The diff schema requires `model` (a refused diff is `{}`) and lists only part of the model's collections (`run_period`, `pv_systems` and others are refused).

## Open for the Rust owners

- `A/🧪️tests/🏛️mutate-energy-model-1` has no `Vector` entries for the nine new kinds, while the feature now has their rows: add them in `📆️schedules-and-layers/🦀️.rs` (`change-glazing-material-{solar,visible}-reflectance-{front,back}`, `-infrared-transmittance`) and `🔌️power-and-plant/🦀️.rs` (`change-pv-system-{temperature-coefficient,faiman-heat-loss-constant,faiman-heat-loss-wind,mounting}`), same `include_str!` shape as their neighbours.
- The new and re-authored vectors (diffs, outcome paths, member order) have not been compared with Rust output.
- `change-model-version` reports the blank version itself as the refusal path (`[""]`), unlike an address; decide whether the diff should name no path.
- All 3322 `include_str!`/`include_bytes!` paths under the energy plugin now exist.
