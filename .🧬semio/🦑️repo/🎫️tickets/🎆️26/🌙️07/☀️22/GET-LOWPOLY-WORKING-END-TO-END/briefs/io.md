# Brief: io stream

You own the `io` stream of the lowpoly editor. Read `T/plan-2026-12-23.md` first (ownership, decisions, rules), then `T/audit-io-2026-12-23.md`. T = `/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️07/☀️22/GET-LOWPOLY-WORKING-END-TO-END`.

Deliver, in this order, each as a batch that compiles:
1. Import as one undoable edit with a choice of Add to scene or Replace; file name kept as object name where the format has none; accurate errors with cause and remedy; the declared size limit enforced at file open and raised to a useful value; progress and cancel; drag and drop of a file if the framework offers it.
2. glTF/GLB in the editor's import and export, with hierarchy, transforms, normals, UVs, smooth shading and the composited paint texture as base colour; import of materials, colours, textures, strips and fans, sparse and quantised accessors where the reader supports them.
3. OBJ with `vt`, `vn`, smoothing groups, MTL and texture (as one archive or several downloads, whichever the host supports); PLY with normals, UVs and vertex colours, ASCII and binary; STL ASCII and binary. N-gons, object names and transforms kept wherever the format allows; the export says what a format cannot carry before saving.
4. Offer PNG picture, DWG and LAS where the serializers are sound; check the suspected mismatch between the declared ac1018 and the called ac1024 DWG writer.
5. Export options: selection or everything, scale and up axis, triangulate, apply transforms.
6. Viewer: the real meshes with textures, orbit, frame all, object list, display modes, read-only by type. No placeholder boxes.
7. Examples: several small, attractive low-poly documents (for example tree, house, vehicle, character, painted crate) that open from the editor, restored through the framework's current mechanism, and an empty document state that offers the first steps.
8. Tests: repair the stale io feature and the equality that cannot hold; round trips per format against independent readers (gltf crate, Three.js loaders, trimesh or numpy, whichever the repo already has); malformed, truncated and very large files.

The paint compositor belongs to `lowpoly-paint`; use its function for exports.

Done when: every point is implemented with tests, the crates compile, and `T/io-2026-12-23.md` lists each format and feature with its verified state and what is open.

## Context and hard rules

The user wants the lowpoly artifact editor production-ready: feature complete, interactive, rich previews, very fast, robust. The coordinator runs six parallel streams (boot, core, modeling, viewport, paint, io) in one shared live checkout. Work autonomously, never wait for user input, never idle. Use your own subagents (Sonnet medium for implementation, Haiku medium for read-only exploration), only for clearly separate pieces, at most two at once, because the Mac has only 16 GB.

Hard rules: obey `/Users/ueli/Documents/semio/CLAUDE.md`. No git command that modifies anything, no worktrees, no `AGENTS.md` edits, no comments inside definitions, no legacy or compatibility layers, tests first with language-neutral fixtures and an independent oracle, texts in English and German. Do not open or close tickets; notes go into T, generated output into `T/🗑️generated`. Compile only through `T/lowpoly-native.sh <name> artifact check --tests -p <crate>` started in the Terminal panel; it queues, so write code while you wait. If a run ends with exit 143, repeat it with `GRANT_MB=1280`. Never stop processes or delete caches of other sessions or tickets. Keep nothing important in /private/tmp. Requests to another stream go into `T/requests/<stream>.md` (append: date, your stream, file, exact lines, why); read your own `T/requests/<your stream>.md` before each batch and answer there. Report verified facts separately from inference.
