# 🗃️ c-2: keep by content and revision (patch only)

`c-2-keep-by-revision.patch`, `patch -p1 -F0` at the root, after stack B, flow 05–07, `c-1`, `c-3`, `c-4`, `b2`. Before `c-5`. **Nothing compiled or run**; applies with `-F0` on copies, edited Rust parses with `rustfmt`. No file is shared with `generation3d-next/4*.patch`.

`apply-c.sh` lists `2d:c-2-revision-caches?`, not this file name: the optional entry skips it silently until the list is renamed.

## Kept

| what | key | where |
|---|---|---|
|preview layers JSON (edit and generate preview)|evaluation text, wire boxes, read state of every drawing in it; one entry per canvas prefix|`kept_drawing_picture`, `🌊️flow/🖼️preview/✏️drawing`|
|graph payload: nodes, edges, operators, `host_snapshot_json`, capabilities, LOD|committed content revision, registry generation, language|`render_revisioned`, flow window; a provisional or history view is built every time|
|operator catalogue|registry generation|flow window|

Not kept: `eval_json` copy, `status_json`, selection, camera. The scene is still serialised and hashed by the framework to decide what to send.

## Counters and laws

- `drawing_picture_builds()`: fixture `🗃️kept-picture` (first 1, unchanged 0, one change 1, unchanged 0, undo 1), Rust law in the preview unit tests, `lodash` memoize oracle `🗃️kept-picture.test.ts`.
- `graph_build_counts()`: `one_revision_builds_one_graph_payload` in the flow window tests (1, 0, 1, 0). No language-neutral fixture or oracle for this one.

## Run

`semio-os-flow-preview`, the generation2d edit-mode and editor tests, `bun test` on the preview unit folder.

## Review 2026-12-23

Read against the stack up to `b2`; nothing compiled or run. Fixed in the patch:

- The graph payload key missed the text surfaces: `set_neuron_kind_infos` payloads hand translations (`present_flow_translations`) and rename nodes without moving the registry generation. The payload is now also held by the identity of `flow_text_surfaces()`.
- The picture stamped its drawing reads after building: a scene page arriving in between left an older picture under the newer stamp. Reads are now stamped before the layers are built.

Checked: the content revision covers document id, schema, initial content and both history stacks; only the committed render view passes it, so provisional and time-travel views are rebuilt. `apply-c.sh` lists the current file name (the line above about it is outdated).

Open: no law for a presented-words change. A cache hit still clones every held drawing text to stamp it (`drawing_scene_read`).
