# Live and 1223e (2026-12-23, 13:45)

## Carried over to live at 13:38 (51 files, sources only, not compiled)
Backup of the files before: `~/.frz/lv0/a`.
- `host-input-group-label-empty-state-1223.patch`: framework (`group_label` of a utility, empty state of a canvas) and BIM (start of an empty model, names of the tool groups). The framework half was missing in live as well.
- `1223d-presence-overtaken.patch`: framework and BIM (workset rule).
- `opening-first-picture-1223-corrected.patch`, `opening-followup-1223.patch` and the changed law of the surface poll, which needs them.
- From the merge: `PlacedViewport::drawn_view`, `Viewport::draws` (linework, markers, cascade), picking schedules first, both fixes in `step_background`, the refresh table test, three tests, a placed schedule in the sqlite witnesses, `floatRoles` 238 -> 244.
- 13:55: the message of a refused export (`bim.export.outdated`), 7 files, backup `~/.frz/lv1/a`.
- 13:59: `gestures-typed-line-1223.patch` and `views-1223.patch`, 42 files, backup `~/.frz/lv2/a`.
- 14:00: `-bim` had grown to 264,033 bytes (limit 262,144; the new `import-model` and the carry-over). The crate `semio-s-artifact-bim-model-shell` is split off as in 1223e (fault notices, pick lists, canvas pointer commands); `-bim` is 237,551 now. 16 files, backup `~/.frz/lv/a`. **The lock files of live are not touched:** they lack `…-shell` and, from others, `…-hubs` and `…-tests-5`; publish them again in one go once all manifests exist.

## Only in 1223e, not in live
- `inference-rehash`, `edit-hash`, `pending-kept`, `regions-turns-1223-live-corrected`: tried in this order on copies of the live files, all apply. They wait for the review of `pending-kept`.
- Underlays with drawing parsers (1 to 4), `hole-bridge`, `hole-exact`, `bodies`, `history-id-check`, the crate `…-graph-plan`. Large and never compiled; they go to live once 1223e has compiled.

## Only in live (from 12:46 on, left out of 1223e)
| What | Files |
| --- | --- |
| `SolidShape::Mesh`, triangle meshes as family bodies | schema, sqlite, family window, `🧊️solids`, formula, family rules, python oracle |
| File formats as separate serializers; new XLSX, DXF, DWG and JSON; crates `…-gltf`, `…-energy`, `…-hubs` (`🚪️io/🔀️hubs`) | `🚪️io` as a whole, `Cargo.toml`, manifests, `📋️manifest`, mirrors |
| IFC export split (`🧰️writer`, `🧱️codec`, `🧊️brep`), completeness tests | `🏗️ifc`, `✏️editor/🧪️tests/⌨️completeness` |

## Broken in live, not by the carry-over
1. `🗄️schema/🟦️.ts` lacks `bim_solid_mesh_point` and `bim_solid_mesh_index`, which `.sql` and `🟦️.ts` have: 6 sqlite tests fail with "missing table". It must be written again from `.sql`; then 132 tables, 247 float columns, and a mesh in the witnesses.
2. Three manifests name `…-model-gltf` or `…-model-energy`, whose `Cargo.toml` is not there (`family-tests`, `families-tests`, `utilities-tests`). Cargo cannot load the workspace like this.
