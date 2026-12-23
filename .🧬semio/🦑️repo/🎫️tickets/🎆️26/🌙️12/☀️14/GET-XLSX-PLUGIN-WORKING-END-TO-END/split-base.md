# Split of xlsx-base, 2026-12-22

Stage `Z/split-base` (`tree/`, `base/`, `registration.md`, `stage.json`, `locks/`), made on integration-7 over live. **Nothing was compiled.** Scripts in `split-base-tools/`: `run.sh` regenerates the stage from the sources and reruns every check, so a compile fix in integration-7 is picked up by rerunning, not by a 3-way merge. `merged.sh` applies the same split on top of `Z/split-mutations` and writes `Z/split-base/merged/` (`tree/`, `base/`, `combined/`); use that for the joint merge. `Z` = `/private/tmp/claude-501/s/738254330466/scratchpad`.

## Crates (`semio-s-artifact-stdio-xlsx-base-…`, default boundary 262144 bytes, 32 files, 4000 lines)

Folders are below `✏️editor`.

| Crate | Folder of the package | Modules | Bytes | Files | Lines |
|---|---|---|---|---|---|
| `cell-value` | `🔡️cell-value` (new) | value spelling and host context (from the root), formula entry, cell appearance, cell selection (new), edit vocabulary (new) | 53663 | 5 | 1116 |
| `cell-entry` | `📝️cell-entry` (new) | data core, table formulas, cell rules, typed entry, written, cell format | 158060 | 12 | 2782 |
| `cell-edit` | `✒️cell-edit` (new) | entry planning (from the root), automatic spill, array creation | 67841 | 6 | 1138 |
| `clipboard` | `📋️clipboard` | | 65887 | 2 | 1003 |
| `fill` | `🖌️fill` | | 48467 | 3 | 925 |
| `delimited` | `📑️delimited` | | 52155 | 3 | 880 |
| `grid-window` | `🪟️grid-window` | grid window, panel sessions, find core, sheet index, selection summary | 51121 | 10 | 1106 |
| `data-panels` | `🗃️data/🎛️panels` (new) | sort, filter, table and find jobs and views | 98948 | 5 | 1742 |
| `annotations` | `📌️annotate` | annotate, sheet view | 56926 | 4 | 1005 |
| `rules` | `🚦️rules` | | 104060 | 6 | 1788 |
| `drawing-panels` | `🖼️drawings` | | 63899 | 4 | 1035 |
| `sheets` | `🗂️sheets` | visibility, names, passwords, duplicate | 46694 | 4 | 898 |
| `print` | `🖨️print` | layout, setup, pictures, charts, PDF, preview | 122736 | 10 | 2415 |
| `sheet-panels` | `🗂️sheets/🎛️panels` (new) | sheet and print job and surface, row, column and worksheet commands | 70146 | 5 | 1114 |
| `base` (root) | | editor, viewer, modes, edit rules, draft reference, activity, window target (new) | 175575 | 17 | 2447 |

Most filled: `cell-entry` 70 % of the lines, root 67 % of the bytes. `drawing-panels` because split-mutations owns `drawings`.

## Dependency graph (crates of this split only; checked acyclic with and without dev edges)

```
cell-value
cell-entry      -> cell-value
grid-window     -> cell-entry, cell-value
cell-edit       -> cell-value, cell-entry, grid-window
clipboard       -> cell-value, cell-entry, cell-edit
fill            -> cell-value, cell-entry, cell-edit, clipboard
delimited       -> cell-value, cell-entry, clipboard
drawing-panels  -> cell-value, clipboard, grid-window
sheets          -> cell-value
data-panels     -> cell-value, cell-entry, clipboard, grid-window
annotations     -> cell-value, cell-entry, cell-edit, clipboard, grid-window, data-panels
rules           -> cell-value, cell-entry, cell-edit, clipboard, grid-window, data-panels
print           -> cell-value, grid-window, sheets, drawing-panels, annotations, rules
sheet-panels    -> cell-value, cell-entry, clipboard, grid-window, sheets, print
base            -> all
```

Module cycles found and how they were cut:

| Cycle | Cut |
|---|---|
| grid window ↔ the jobs of six panels | session records moved down (`session.rs` per feature); `grid_window::target` moved up to the root (`window_target`) |
| data core → cell rules → typed entry → written → data core | one crate (`cell-entry`) |
| cell format ↔ clipboard, cell format ↔ grid | `parse_id`, `cell_id`, cell names, `sheet_extent` moved to `cell-value::selection` |
| features → editor root helpers | value items to `cell-value`, entry planning to `cell-edit`, refusal texts and `finalize_sheet_identities` to `cell-value::edit_vocabulary` |
| print ↔ sheets | `sheets` core below print, job and surface above (`sheet-panels`); `print_host` moved into print |
| annotate ↔ sheet view | one crate |

PDF crates and deflate are only in `print` (`sheets` keeps PDF conformance support for SHA-512). The root drops `framework-hash`, `deflate`, `pdf-conformance-support`, `pdf-tables`, `csv-snapshot`; `framework-pack` becomes a dev-dependency.

## Import changes outside the new crates

Items are imported from their owning crate; no new re-export. The root's older public re-exports (commands, store preparation, number format, `io`, `worksheet_pin`) are unchanged, and consumers of them were left alone.

- Editor root, both edit and view modes, viewer, edit rules, draft reference.
- Strict and Transitional editor and their unit tests (manifest lines in `registration.md`).
- Base performance tests (`incremental`, `typing`), artifact `formula_cache_laws`, demo test, base package `🦀️.rs` (`sheet_index` left it).
- Hub: none.

## Tests

Unit tests moved with their crates. Moved declarations: table-formula laws to `cell-edit`, written-entry laws to `clipboard`, find laws to `data-panels`, sheet laws to `sheet-panels` (each only needed `use` lines). `cell-appearance` test calls `decode_xlsx` instead of `XlsxEditor::decode_natural_file`. A run of `xlsx-base` alone no longer covers them. Integration targets stay with the root.

## Checks

| Check | Result |
|---|---|
| `compile-rules-check.py`, this stage with split-mutations | 0 errors |
| same, this stage alone | only the 4 mutations and vocabulary limit rows |
| rustfmt parses every staged `.rs` | pass |
| `verify.py` (own path, privacy and name resolver) | no finding beyond `thread_local!` `FIGURES`, local variable names and the two orphan `funded-*` test files that name modules which already did not exist |
| `dups.py`, longest path | no name bound twice; 226 characters below the repository root |

## Doubts

- Uncompiled. The checker does not type-check: likely failures are a trait that was in scope through the old root glob, a private method or field across a new border (checked by name only for data, find and sheets), an unused import, a macro expansion needing a dependency not named in the source.
- `commands` (existing, untouched) measures 4041 of 4096 lines and 94 % of the bytes of its override with both splits; no room left.
- `cell-entry` cannot be cut further without moving functions between its files.
- Long chain: `print` and `rules` reach `data-panels` for `date_serial`, `jump_pick`, `pointer`. Moving those three down would shorten it.
- `🔀️xlsx-dependency/🔣️.json` of space home lists XLSX packages per lock, and `📋️build-owners.json` lists projects: neither was regenerated or run.
- `🌎️hub/Cargo.lock` computed here without error although integration-7 and split-mutations reported it failing; verify it before applying.
