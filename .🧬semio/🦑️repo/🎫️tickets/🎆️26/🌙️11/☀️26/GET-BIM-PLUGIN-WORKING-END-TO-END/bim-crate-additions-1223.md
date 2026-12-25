# 📏️ What `~/.frz/features1223-r1` adds to `semio-s-artifact-bim-model-bim` compared with `~/.frz/features1223-theirs` (2026-12-23)

For the session that splits `-bim`. Nothing was compiled. Closures: the compiler admission's reader, `wasm32-wasip2`; `default` = default features, `testkit` = all non-component features, `test` = the same plus `cfg(test)`. Bytes/lines include embedded fixtures.

## Totals

| Build kind | theirs B / F / L | r1 B / F / L | difference |
| --- | --- | --- | --- |
| default | 248463 / 15 / 3626 | 169218 / 8 / 2017 | -79245 / -7 / -1609 |
| testkit | 304112 / 18 / 4940 | 178658 / 9 / 2159 | -125454 / -9 / -2781 |
| test | 319436 / 24 / 5169 | 179034 / 10 / 2166 | -140402 / -14 / -3003 |

Overall `-bim` is smaller in r1. What **grows** (all build kinds unless noted):

| File | bytes | lines | What |
| --- | --- | --- | --- |
| `✏️editor/📋️manifest/🦀️.rs` | +1612 | +7 | new command rows and keybindings (`create_view` from `-commands-core`) |
| `✏️editor/🔀️args-bridge/🦀️.rs` | +2274 | +17 | argument bridging of the new commands |
| `✏️editor/🖥️play-app/🦀️.rs` | +1499 | +6 | play-app changes (`shown_model` and naming imports) |
| `✏️editor/🦀️.rs` | +4669 | +64 | imports from `-commands`, `-gestures`, `-commands-core`, `-export-commands`; `ExportCommands` accessors (`command_tool_id`, `export_model`, `export_sheets`, `export_schedule_csv`, `analyse_model`); `pinned_target` |

## Gone or smaller in r1

| File | bytes | lines |
| --- | --- | --- |
| `✏️editor/🎮️commands/↔️canvas-pointer-move/🧪️tests/🔬️unit/🦀️.rs` | -1491 | -22 |
| `✏️editor/🎮️commands/⬆️canvas-pointer-up/🧪️tests/🔬️unit/🦀️.rs` | -1173 | -20 |
| `✏️editor/🎮️commands/👆️canvas-double-click/🧪️tests/🔬️unit/🦀️.rs` | -1185 | -20 |
| `✏️editor/🎮️commands/📄️export-sheets/🦀️.rs` | -16938 | -307 |
| `✏️editor/🎮️commands/📊️export-schedule-csv/🦀️.rs` | -7984 | -151 |
| `✏️editor/🎮️commands/📊️export-schedule-csv/🧵️.rs` | -15210 | -299 |
| `✏️editor/🎮️commands/📤️export-model/🌿️gbxml/🦀️.rs` | -12127 | -230 |
| `✏️editor/🎮️commands/📤️export-model/🦀️.rs` | -26664 | -501 |
| `✏️editor/🎮️commands/📥️import-model/🦀️.rs` | -3265 | -53 |
| `✏️editor/🎮️commands/🔎️analyse-model/🦀️.rs` | -5498 | -99 |
| `✏️editor/📌️panels/🔍️properties/🏷️data/🧪️tests/🔬️unit/🦀️.rs` | -6619 | -83 |
| `✏️editor/📦️packages/🦀️rust/🪞️mirror/🦀️.rs` | -660 | -47 |
| `✏️editor/🖥️play-app/🔄️refresh-scope/🦀️.rs` | -953 | -16 |
| `✏️editor/🧪️tests/🖇️underlays/🧫️fixtures/🔣️.json` | -8707 | -148 |
| `✏️editor/🧪️tests/🧰️fixture/🦀️.rs` | -23494 | -367 |
| `✏️editor/🧵️gestures/🔪️split/🧪️tests/🔬️unit/🦀️.rs` | -4480 | -77 |
| `🧪️tests/🧫️fixtures/💡️inferences/🧬️families/🪑️table/📸️snapshot/🔣️.json` | -14008 | -657 |

## Mounts (`📦️packages/🦀️rust/🪞️mirror/🦀️.rs`)

- Added (re-exports, no new source file): `commands::import_model`; `commands::{analyse_model, export_model, export_schedule_csv, export_sheets}` re-export `-export-commands` and define `AnalyseWork`, `ModelExportWork`, `GbxmlExportWork`, `ScheduleCsvWork`, `SheetsExportWork` for `BimModelApp`.
- Removed: the `#[path]` mounts of the five command folders above; the test mounts of `gestures::split`, `panels::properties::data`, `canvas_pointer_move/up/double_click` (now in `-editor-tests`).
- `✏️editor/🦀️.rs` still mounts `fixture` under `cfg(any(test, feature = "testkit"))`; `📦️packages/🦀️rust/🦀️.rs` is unchanged.

## `Cargo.toml`

| Table | Added |
| --- | --- |
| `[dependencies]` | `-commands-core`, `-export-commands`, `-fixture` (`optional = true`) |
| `[features] testkit` | `-commands-core/testkit`, `-export-commands/testkit`, `dep:-fixture` (and the rest of the split patch's line) |
| `[dev-dependencies]` | `-commands-core`, `-export-commands` (both `testkit`), `-fixture` |

The split patch named `dep:…-fixture` in `testkit` without an optional `[dependencies]` row (an invalid manifest); this pass added the row. It is the only line this pass added to `-bim` by hand; the other `-bim` edits are the split patch (test mounts removed, fixture) and earlier work in the copy.
