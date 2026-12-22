# Slice 9: find and replace

Stage `Z/find` (scratchpad). Nothing is compiled. `rustfmt --check` parses the engine and tests; `🐍️find-oracle.py` (openpyxl, Python `re`, jsonschema) agrees with every vector.

## Built (`B/✏️editor/🔎️find/`, plus `🎮️commands/find-actions.rs`)
- `🦀️.rs`: wildcard matcher (`*`, `?`, `~`, leftmost-longest), match case, whole cell, by rows/columns, sheet/workbook, values as displayed (number format display) or formulas; slab scan; protection (`sheetProtection` + `locked="0"` styles), array members, formula validation.
- `session.rs`: resumable walk (find all, next, previous with wrap), cancel by generation, per-reason replace report, window transient (`transient_root!`).
- `job.rs`: 12 actions; searches run one slab per turn and resume by `DispatchAction`, listing matches as found; replace all is one multi-turn job (progress and cancel in Activity) ending in one gesture; replace one refuses a cell whose content changed since the search; limit 16384 replaced cells.
- `view.rs`: commands (`mod+f`, `mod+h`), labelled inputs, toggles, buttons, status, result list paged by 8 with jump; en and de.
- Tests: `🧪️tests/🔬️unit/🦀️.rs`, vectors `🧫️fixtures/🔎️find-replace.json`.

## Merge
`Z/find/registration.md` (includes a change to the shared `snapshot_details_editor_support!` macro to allow a second native factory). Shared with stage-full: editor root `🦀️.rs`, `📋️clipboard/🦀️.rs`, Strict and Transitional editor `🦀️.rs`. Grid needs: `Z/find/grid-contract.md`.

## Unverified
- Compilation of everything; `job.rs` and `view.rs` most of all (no test drives the job factory or the rendered tree).
- Window transient capture for a table window, redispatch of `find-continue` from a job, interaction writes from a job, the 1 MiB output contract, the table inside a column.
- Each search turn re-prepares the worksheet (linear in the sheet) and computes slabs of at least 2000 rows; turn time on very large sheets is not measured.
- Shared formulas: replacing one dependent writes its expanded formula; the bulk writer's handling of shared-formula masters is not tested.
- Protection and number-format display have no test vector (the minimal workbook builder has no styles). Defined names are not searched.
- No browser journey, no screen-reader run.

## Cargo targets (for the coordinator)
- `-p semio-s-artifact-stdio-xlsx-base --lib find`
- `-p semio-s-artifact-stdio-xlsx-base --test editor_laws --test mounted_store`
- `-p semio-s-artifact-stdio-xlsx-base-commands`
- `-p semio-s-artifact-stdio-contract`
- `-p semio-s-artifact-stdio-xlsx-strict -p semio-s-artifact-stdio-xlsx-transitional`
