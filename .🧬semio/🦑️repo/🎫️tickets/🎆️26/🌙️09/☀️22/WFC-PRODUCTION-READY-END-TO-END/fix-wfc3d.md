# wfc3d production fixes

Root: `✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any` (`ed` = `✏️editor`, `sch` = `🧬️schema`).

## Status
Edited and Python-oracle checked (fork: 21 mutation vectors replay with 0 problems; one earlier `test --no-run` compile of the fork's mutations passed). The workspace has NOT been compiled or tested since the editor/bridge/preview/fill/config edits: the shared lane pool refuses builds (capacity) and framework crates are mid-replication. A retry runner (`wfc3d-test-retry.sh`, 15 min interval, `--parallelism=1`) is queued; its result lands in `🗑️generated/w3.*`.

## Changes
1. z and depth: graph window forms (`create-slot` x,y,z,width,height,depth; `move-slot` and `resize-slot` take optional z/depth with no default so a move keeps the authored elevation); bridge and commands carry them to the mutations.
2. Tile media: new `ed/🎨️tile-media` (box, wedge, pyramid; size in (0,1]; `#rrggbb[aa]` colour); `change-tile-media` now authors real media; label is "Change Tile Media / Kachelmedium ändern".
3. Example picker: `replace_document_mutations` emits one undoable transaction; no out-of-ledger `LoadDocument`; equal document or empty id yields nothing.
4. `create-rule` has a required `allowed` toggle. New document mutations `change-tile-label`, `change-rule`, `change-edge` (schema, Rust, diff, inverse, io text/binary, oracle, features, fixtures) wired to commands, manifest and retained tools.
5. Bridge: all `unwrap_or_default()` removed; missing or invalid args fault with localized `wfc3d.args.missing` / `wfc3d.args.invalid` (en, de).
6. Config mutation `change-orbit` (target xyz, yaw, pitch, distance) in `ed/🎚️config` across schema, graphql, proto, ts, io, oracle, fixtures; preview camera is an orbit camera; a pick selects a slot (interaction domain "slot").
7. Performance: `Wfc3dDiff::apply` and the transient diff no longer clone the document; fill snapshot/tile ids are `Arc`; `assigned_tile` via map index; mesh catalogue cached by digest; one pass for instance lanes; step-count settle (`FILL_SETTLE_TURNS = 6`) as restart debounce.
8. i18n: singular/plural preview status line; localized unknown-body fallback.

## Not done
True per-tick incremental instance delta (full instance set still published each tick; only meshes cached); M4 (select args from document), M5 (typed payloads), `canonical_insertion_index` cloning, minor m2-m4 and m7-m12.

## Tests
Pending compile; results to be appended.
