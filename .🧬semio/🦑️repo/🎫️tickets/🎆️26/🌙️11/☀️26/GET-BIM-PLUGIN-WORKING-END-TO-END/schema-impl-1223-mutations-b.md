# 🧬️ BIM schema 1223: mutations 217–239 and cascade restore (part mutations-b)

Written in `~/.frz/features1223` only. **Not compiled, no Rust test written or run.** `M` = `…/✳️any/🧬️schema/🧬️mutations`.

## Done
- 23 leaves with their own crates `mut-any-217`…`239`, in the design order: scope box (3), revision cloud (3), keynote (4), foundation type (3), foundation (3), terrain (create, set, delete, edit points), building pad (3). Each: descriptor `🔣️.json` (binary tags 26023–26045), mount, `🦠️mutation`, `🔺️diff`, `↩️inverse`, packages. Payload schemas existed already.
- `🔙️cascade-restore`: rows for `terrains, building_pads, scope_boxes, foundations, details, spots, revision_clouds, pins, element/category/filter overrides, keynote_assignments`; a script check finds no `Removal` set without a row. `data_inverse` restores keynote assignments.
- Registry rows: `M/🦀️.rs` (leaves, derive list, variants, `KINDS`), workspace members, the unit (`mut-any-190`), model and viewer `Cargo.toml`, `📜️script.ts` package list, binary protocol, text grammar, the mutate test's `KINDS`. `Cargo.lock` not updated.
- `delete-material`: refuses materials named by a foundation type, terrain or pad; removes and restores the material's keynote assignment (`create-material` crate now depends on `site-rules`).
- Fixtures 10, 15, 16, 19, 20 rewritten to wire notation (generator `schema-fixtures-1223.py`, only those five functions plus helpers); fixture 20 got `author`; 15/16 got their materials; 10 got a refused `delete-keynote`, 16 two `edit-terrain-points` steps. `python3 -I schema-mutations-1223-b-fixtures.py`: all five pass the JSON mirrors.
- Checks: every new `.rs` parses (`rustfmt`); path dependencies of my crates resolve to the named packages; no dependency cycle from the registry crate.

## Deviations
- **New trait method** `RemovalInverse::library_inverse(base, id)` (cascade): gives `delete-keynote` and `delete-foundation-type` their create row, because a create leaf depends on its delete leaf and the reverse dependency would be a cycle. `delete-scope-box` gets its create row from a `Removal` of one scope box.
- **Terrain points are stored in plan order** (`site_rules::canonical_points`, by x then y) by create, set and edit; otherwise undoing a removal cannot restore the list exactly. Fixture 16 expects that order.
- `set-terrain` asks the pin guard (`boundary` is a pinned field), although §3.1 does not list it.
- `set-view` got `top, bottom, section_box, scope_box` (needed to undo `delete-scope-box`). `template` and `callout` are still missing from `set-view`; `delete-view-template` needs `template` for its inverse.
- `set-scope-box` refuses a change of building while views of the old one use the box.

## Open
- **`KINDS` order**: at the time of writing the aggregate has 267 variants and 244 `KINDS`: the 23 kinds of 194–216 are not listed yet (`M/🦀️.rs` and the mutate test). They belong **between** `delete-group` and `create-scope-box`, in variant order.
- No leaf `🧫️fixtures`, unit tests, oracle catalog rows (`🔮️oracles/🔣️.json`) or `.feature` rows for the new kinds, so no third-party comparison exists yet.
- `set-material` still has no hatch fields and does not call `material_hatch_fault`; `create-material` does not call it either. `set-project-info`, `set-site`, `set-viewport`, `set-stair` payload additions, `create-dimension` kinds, `split-wall` and `set-element-storey` for foundations are open.
- Pin refusals have no `bim.pin.pinned` fault code and are English only; rule faults are English only, as the rule crates state them.
- Crate size limits were not measured with `readRustSourceClosureV1` (additions are small: cascade-restore source 17 KB, registry `M/🦀️.rs` 71 KB).

## Scripts
`schema-mutations-1223-b.py` (leaf scaffold; rerunning overwrites later hand edits), `-registry.py` (idempotent), `-fixtures.py` (check). The edits to cascade, cascade-restore, site-rules, set-view, delete-material and `📜️script.ts` were made directly.
