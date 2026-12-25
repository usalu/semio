# 🔌️ Wiring of built parts (2026-12-24, `~/.frz/ccx` only, uncompiled)

`A` = `✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any`. No cargo and no git changes. No workspace member was added (all were already listed) and no crate folder was copied.

## 1 Hatch: already wired
`bim-model-hatch` is a workspace member, a dependency of `drawing-rules`, `graphics`, `detailing` and `gestures`, and used by the first three and by the properties graphics panel. Nothing changed.

## 3 Sheet DXF export: wired
- `export-sheets`: format `dxf` (one sheet, the first when `sheet` is absent); the dependency is in the `export-model` package, which mounts the command.
- Manifest format choices, chrome export button, labels `export_sheet_dxf` (en, de), command description, completeness test loop.
- `the_committed_room_sheets_are_reproduced` of `sheets-dxf` still needs one `BIM_BLESS=1` run, then the Python oracle.

## 4 IFC colours and quantities: wired
- Export `finish` applies `ifc-styles`; import reads the style colours when the `Semio_Authoring` channels are missing; the streaming reader keeps the style records (`UNREAD` 18 to 11).
- Import runs `check_quantities` with the `ifc-quantity-check` crate.
- Differs from the registry rows: `Import::notes` holds `Note`, not strings, so there is a new coded note `quantity-mismatch` (en, de, in the notes table and its fixture). The diagnostic code `bim.ifc.import.quantity-mismatch` is chosen by that code. `Mismatch::message` is now used only by its own tests.
- To check after the first build: golden `.ifc` bytes and entity counts change, and round-trip tests that assert empty import notes may now see quantity notes.

## 2 Schedule calculated columns: NOT wired
Left out because of the 25-minute limit while cargo was running: a new `ScheduleKey` variant breaks exhaustive matches in about 20 files (snapshot, schedule kit, SQLite, schedules table and rows, graphics, schedule window, CSV, mirrors), so a partial change would stop the build. `calculated-columns` stays a member that no user path reaches. The plan is in `schema-design-rows-1223-schedules.md`.

## Checks
The three edited `Cargo.toml` files parse and their path dependencies exist, the notes fixture is valid JSON, and `rustfmt --check` reported no parse error for `export-sheets` and the IFC import entry. Nothing was type-checked.

`Cargo.lock` (model workspace, and `✏️s`/`🌎️hub` if they reach these crates) lacks the new dependency edges: a `--locked` build fails until the repo lock stage runs.
