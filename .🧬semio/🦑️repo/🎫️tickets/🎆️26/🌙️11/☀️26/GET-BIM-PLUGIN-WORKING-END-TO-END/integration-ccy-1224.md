# 🧩️ Integration of the lanes in `~/.frz/ccy` (2026-12-24)

**Nothing compiled.** Lock and size runs are pending: the coordinator asked for no long or lock runs for the moment.

## 1. Workspace (done)

- The BIM model is excluded from the root `Cargo.toml`; its crates are members of `M/Cargo.toml` only (`M` = `✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model`). The root `Cargo.toml` needs no change.
- Eight crates were added to `M/Cargo.toml` members, `M/📦️packages/🦀️rust/{Cargo.toml, 📜️script.ts}` and `📋️build-owners.json`: `project-commands`, `gestures-temporary-dimensions`, `gestures-wall-profile`, `raster`, `dxf-import`, `type-loading`, `legends`, `set-wall-profile`. The five split crates of lane 0 were already there.
- Fixed: `gestures/📦️packages/🦀️rust/Cargo.toml` pointed at `gestures-wall-profile` one folder too high (cargo could not have loaded the workspace).
- Fixed: `entities-core` used `units` (`🧩️entities/🤝️coordination`) without declaring it; dependency and `testkit` forward added.
- `testkit` forwards added for the new edges (28 entries in 11 manifests).
- `legends` already declares `units` and `semio-ui-locale`; all its `semio_*` uses are declared.
- Checked over 360 BIM packages (`integration-manifests-ccy-1224.py`, `integration-uses-ccy-1224.py`): every package is a member, every path and workspace dependency resolves to the right package, every feature entry names a declared dependency, no normal-dependency cycle, every `semio_*::` use is declared. The missing `testkit` forwards left are the same set as in `ccx`.
- These manifest edits were made by small scripts, not the Edit tool.

## 2. Registries (done)

- `feature-loss-check.py ccx ccy` (run before the pause): 175 commands before, 179 after, **0 missing**.
- Literal strings and label uses lost against `ccx` in the registry files: only the three sun measure ids (now built from `bim.measure.{window}.sun.*`) and the old fillet notice text (lane B added the unit).
- New commands `armWallProfile`, `importDxfModel`, `newFromTemplate`, `loadTypes`: registry, args bridge, manifest, labels, shortcut and completeness rows present. 31 bindings, no duplicate key; no duplicate label; every raised fault code has a notice.
- Added (Edit): `armWallProfile` in the refresh-scope table; the three wall-profile codes in the fault-notice fixture. Its Python check passes.
- Added (Edit): 21 commands the refresh-scope table already lacked in `ccx` (12 dimension, spot and detail arm commands with `args`, 9 view-graphic and pin commands without). The test demands every registered command; none of the new rows has run.
- EN and DE: the label block takes pairs and the fault-notice check confirms both for every editor code; no label was found with one language.

## 3. Lock and crate limits: PENDING

- Not run: `lock-fill-1224.py`, `lock-strict-1224.py`, `crate-sizes-ccy.mjs`, `crate-entries-ccy.sh`. No `Cargo.lock` was touched by this pass.
- To run on `ccy` only, for `M` and every other lock holding BIM crates (`Cargo.lock`, `✏️s`, `🌎️hub`, bridges). `lock-fill` has no donor for a new workspace package: the 13 new `[[package]]` entries (the eight above plus `gestures-snap`, `gestures-reshape`, `ifc-units`, `hidden-lines`, `annotation-layout`) must be written first.
- New edges besides the new packages (prefix `semio-s-artifact-bim-model-`):
  - facade: the 13 new crates; `bim`: project-commands
  - `commands-core`, `entities-core`, `window-plan`: units; `dispatch-context`: gestures-snap, type-loading, units
  - `entities`, `mut-any-190`: set-wall-profile; `mut-any-162`, `mut-any-177`: formula
  - `export-commands`: raster; `io`: raster, units, `semio-s-artifact-stdio-zip`
  - `gestures`: gestures-wall-profile, sun; `move-storey`: gestures-reshape, gestures-temporary-dimensions, units
  - `ifc-2`: ifc-units; `inferences-core`: legends; `quantities`: annotation-layout, calculated-columns
  - `sheets`: underlay-kit; `spaces`: hidden-lines; `window-world`: graphics
  - removed: `calculated-columns` drops quantities, schema, snapshot

## ⚠️ `ccx` moved after `ccy` was cloned (not carried over)

- Framework UI tree windows (about 40 files, 14:23), outliner and classification panels, generated manifest types.
- Stdio split of the PDF and DXF drawing readers into two new crates, with `underlay-import` following (14:55); `ccy` still has the old layout.
- SQLite snapshot tests and count fixtures (14:57).
- Changed on **both** sides, so the carry-over must merge, not copy: the DXF drawing reader `🦀️.rs` and `🧱️blocks/🦀️.rs` (lane E added bounds), the world window and its test, library and families panels, play-app, two label files, gestures and its test, the SQLite count test and fixture, `📋️build-owners.json`.

## Open from the lane notes

Compile, tests and browser for every row. Room SVG/PDF fixtures need blessing (north arrow). The GEOS sheet oracle cannot run (no `shapely`). The viewpoint distance in `🧩️entities/🤝️coordination` formats with `Locale::En` fixed.
