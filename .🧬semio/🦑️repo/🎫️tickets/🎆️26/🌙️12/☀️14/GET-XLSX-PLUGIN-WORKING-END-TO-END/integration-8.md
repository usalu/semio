# Integration 8: integration-7 with the XLSX base, mutations and vocabulary crates split, 2026-12-22

Stage `Z/integration-8` (`tree/`, `base/`, `stage.json`): 616 files, one delete (integration-7's), longest path 162. Carried to the live tree (the clipboard declaration conflict resolved as given; no `conflicts/` left). `Z` = `/private/tmp/claude-501/s/738254330466/scratchpad`. **No Cargo, nothing compiled.**

## Rebuild (one command)

```
sh ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️14/GET-XLSX-PLUGIN-WORKING-END-TO-END/integration-8-tools/assemble.sh"
```

Reads `Z/integration-7` and the live tree; **deletes and rewrites `Z/integration-8` and `Z/integration-8-work`**, so not while a run uses that stage. Steps: mutations split regenerated from integration-7 (`split-mutations-tools`), `fixes.py`, base split (`split-base-tools`), `compose.py`, `rebase-stage.py`, `resolve.py`, `lock.py`, `check.sh`.

A compile fix in a file integration-7 (or live) holds flows through. A compile error in a file only the split creates (crate roots, new manifests, `🔡️cell-value`, `✒️cell-edit`, `session.rs`, …) has its source in `split.py`, `manifests_gen.py` or the mutations `generate.py`: fix it there or in `fixes.py`, never in the stage.

## Taken from the coordinator's integration-7 fixes

- `use semio_framework_pack as pack;` gone and `RAW_BYTES` in `fill/job.rs`: both arrive through the rebuild.
- `semio-framework-pack` has library name `pack`: every manifest whose crate expands `transient_root!` or `window_transient_owners!` now depends on it, and it never leaves a manifest because no identifier spells it. It is the only package in the XLSX dependencies whose library name differs.

## Errors the hunt found, fixed

`hunt.py` (paths, names, private members, traits, macros, orphan rules; candidates relative to integration-7; rerun with `check.sh`).

| Found | Fix |
|---|---|
| First assembly: the mutations crates lacked most dependencies (the generator needs a source copy `eff/` that its `run.sh` does not make) | `assemble.sh` makes it; the output equals the mutations stage |
| `insert-cells` called `canonical_edit::modified_parts`, which lives in `mutation-plan` | `fixes.py` |
| `data-region/table.rs` lost `remove_xml_part_diff`, `xml_part_positions` (came through the aggregate's glob) | `fixes.py` |
| cell-format laws read a private `STYLES_CONTENT_TYPE` across the crate border | `fixes.py` |
| Table-formula and written-entry laws imported `data_region` from the old mutations path | `split.py` derives those imports from the module's own |

## What is left in the hunt

All read and judged not to be errors: names declared by macros (`XlsxXmlPartsDelta`, `XlsxXmlPartModification`), enum variant declarations, `#![allow]`, `protocol::` through the crate root's `extern crate`, `clippy::`, inherent methods that share a trait method's name (`diff`, `advance`, `is_empty`, `text`), `PluginApp as _`, `thread_local!` `FIGURES`, two orphan `funded-*` test files that were already unmounted. Private members across borders: 0 (the check reports a planted fault). Macro dependencies and orphan rules: 0. Duplicate imports: 0. `compile-rules-check.py`: no error. Every split crate is within the default limits with 30 % room or more.

Not covered: type and borrow errors, trait bounds, and methods of types from other crates.

## Locks

The XLSX lock in the stage is reconciled on the stage. Other workspaces: `Z/integration-8-work/locks/*.after`, not in the stage. `🌎️hub/Cargo.lock` cannot be reconciled now: the live `wfc` 3d snapshot manifest names `semio-framework-hash`, for which the script finds no package (`report.txt`); unrelated to XLSX.

## `-p` packages

Old `-p semio-s-artifact-stdio-xlsx-base` is now that package (integration targets, host clock and draft query laws) plus `…-base-{cell-value, cell-entry, cell-edit, clipboard, fill, delimited, grid-window, data-panels, annotations, rules, drawing-panels, print, sheet-panels}`. Old `-p …-base-mutations` is that package plus `…-base-{data-region, sheet-annotations}`; `…-base-formula` took laws from `vocabulary`.

Launcher list for `Z/xlsx-merged-check.sh` (stage `Z/integration-8`), to replace its `-p` arguments:

```
-p semio-s-artifact-stdio-xlsx -p semio-s-artifact-stdio-xlsx-base -p semio-s-artifact-stdio-xlsx-base-calculation -p semio-s-artifact-stdio-xlsx-base-vocabulary -p semio-s-artifact-stdio-xlsx-base-shared-formula -p semio-s-artifact-stdio-xlsx-base-mutations -p semio-s-artifact-stdio-xlsx-base-commands -p semio-s-artifact-stdio-xlsx-strict -p semio-s-artifact-stdio-xlsx-transitional -p semio-s-artifact-stdio-xlsx-base-cell-value -p semio-s-artifact-stdio-xlsx-base-cell-entry -p semio-s-artifact-stdio-xlsx-base-cell-edit -p semio-s-artifact-stdio-xlsx-base-clipboard -p semio-s-artifact-stdio-xlsx-base-fill -p semio-s-artifact-stdio-xlsx-base-delimited -p semio-s-artifact-stdio-xlsx-base-grid-window -p semio-s-artifact-stdio-xlsx-base-data-panels -p semio-s-artifact-stdio-xlsx-base-annotations -p semio-s-artifact-stdio-xlsx-base-rules -p semio-s-artifact-stdio-xlsx-base-drawing-panels -p semio-s-artifact-stdio-xlsx-base-print -p semio-s-artifact-stdio-xlsx-base-sheet-panels -p semio-s-artifact-stdio-xlsx-base-data-region -p semio-s-artifact-stdio-xlsx-base-sheet-annotations -p semio-s-artifact-stdio-xlsx-base-formula
```

The overlay of `xlsx-laws-pinned.sh` must have been synced from integration-8 once (`repo stage cargo Z/integration-8 …`): the workspace gains members.

## `commands` (proposal only)

4041 of 4096 lines. No obvious cut: `worksheet-work` holds the preview engine, and the engine reaches `array_input` internals that are `pub(crate)`. Proposed: `…-base-array-lookup` (`🔎️lookup`, about 830 lines, no reference into the rest) and `…-base-array-preview` (`array-preview`, formula loan, numeric files, range work, `worksheet-work`, about 1950 lines) above `commands`, which keeps the enum, wire, actions and `array_input` (about 1260 lines). It needs `array_input` items made public and new imports in the direct, reference and destination work crates.
