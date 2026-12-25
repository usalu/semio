# Performance and import identity, 24 December 2026

E = `✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly/🏅️standards/🔖️1/🪆️subsets/✳️any`

The counts below are read from the source and asserted by the named tests; see the last section for what has run.

| Area | Before | After | Test |
|---|---|---|---|
| Import ids | `obj-{next}` in scene and document-file imports | every imported id is `new_object_id("<authoring seed>/<index>")`; an empty seed is refused | `🚪️io/🧪️tests` `imports_mint_ids_from_the_authoring_seed` |
| Paint tick, PNG | the whole composite cloned, deflated and base64-encoded (256²: 256 KiB read, 1024²: 4 MiB) | stored-block PNG patched in place: only the touched 64 px row tiles are checksummed and encoded (< 16 KiB for a 4 px brush; a 16×16 rect differs by at most 64 bytes between 256² and 1024²) | `⚙️engine/🗃️cache` `a_later_tick_encodes_only_around_the_brush`, `🖼️live-png` (bytes equal the Python `zlib`/`base64` oracle `T/live-png-oracle.py`) |
| Paint tick, surface chart | rebuilt from the mesh every tick | one build per mesh revision (`cached_chart`, `chart_builds`) | |
| Paint tick, stroke points | copied whole into the cache | appended | |
| Apply of a patch | whole snapshot cloned, then every row again by `commit_onto` | only the patched objects are cloned (`stage_modifications`); insert, remove and move still copy the object list | `🧬️schema/🔺️diff` `apply_copies_only_the_patched_object` (1 of 3 pixel buffers changes) |
| Render, compute session | every object's mesh state cloned per Model/UV/Artifact render | `LowpolyDocument::view`: cached meshes, no mesh state; UV builds none | `a_view_session_copies_no_geometry` |
| Render, UV body | half-edge mesh cloned per render | shared `Arc` | |
| Render, seams | every edge of every object walked per render | segments kept per object, mesh revision and placement | `🎮️commands/🧵️uv` `unchanged_seams_are_not_rebuilt` |
| Render, textures | every base64 string copied into the scratch | shared `Arc<str>` | |

## Still proportional to size

- The World3d host takes a texture only as `paintTextureBase64` (a PNG or JPEG data URL; `🌐️World3dHost/🎨️mesh-render`), so the string handed over per tick is still as large as the texture, and larger than before because it is uncompressed (256²: about 350 KiB). Removing that needs raw pixels or dirty rectangles in the host and the mesh wire (framework).
- The open stroke's leaf is decoded, extended, re-encoded and published whole per tick: linear in stroke length. The transient has one mutation (`snapshot`); an append mutation in the framework's transient publication is needed.
- `world_meshes_json` joins the cached mesh JSON into one new string per render; `visible_snapshot` clones the visible objects while any object is hidden.
- `slot.layers == object.paint_layers` compares the layer pixels per tick (memory compare, no encoding).

## Import merge

The peer exchange file of `peer-io-2026-12-24.md` had arrived and called `objects_from_scene` without a seed. Merged: `exchange::{read_import, place_import, import_objects(.., seed)}`, `media` (seed, group deletion on replace, export of visible objects, `parsed_mutations`, crate-visible `media_fault`), the staged import (now also reads JSON and TXT; it still shows no loss notice because `StagedWork::publish` has no view). The `media`, `media` test and io test files of `~/.lp/overlay` are deleted.

## Verification

Nothing above is compiled or run yet: `check-perf` was replaced by the coordinator's combined `check-full` (17:53). Only the Python oracle has run; it wrote `E/✏️editor/⚙️engine/🗃️cache/🖼️live-png/🧪️tests/🔣️.json`. The named tests also need a `test` run, a check does not execute them.
