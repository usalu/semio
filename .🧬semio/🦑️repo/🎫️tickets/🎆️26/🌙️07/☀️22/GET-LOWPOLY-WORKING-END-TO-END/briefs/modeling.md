# Brief: modeling stream

You own the `modeling` stream of the lowpoly editor. Read `T/plan-2026-12-23.md` first (ownership, decisions, rules), then `T/audit-modeling-2026-12-23.md`. T = `/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️07/☀️22/GET-LOWPOLY-WORKING-END-TO-END`.

Deliver, in this order, each as a batch that compiles:
1. First, within your first batch: one pure function per operation (mesh, selection, parameters) returning mesh or fault, with a typed parameter struct, so the viewport stream can build live previews on it. Tell `lowpoly-viewport` the signatures as soon as they exist.
2. Defects: delete vertices, edges and faces in place, keeping seams, UVs, attributes, materials, shading and paint of untouched faces; flip faces and mark seam must never read ids of another granularity; shading persisted for flag and faces together; mirror on a centred mesh (bisect, or mirrored copy with weld, whole mesh or selection); operations on meshes that carry normals (imports) must work; nothing succeeds silently without a change.
3. Quality: decimate with a quadric error metric, borders and seams kept; bevel on open and concave meshes; subdivide with edge midpoints plus a smooth option; inset per region and per face; extrude along normals, per region or per face; merge at centre, first, last or by distance; dissolve vertices and faces too; snap in world space.
4. Wire the kernel operations the editor never calls: knife, fill hole, bridge, recalculate normals.
5. Selection: all, none, invert, grow, shrink, loop, ring, linked, by angle or same normal; several objects in one edit.
6. Objects: rename, hide, lock, reorder, group, join, separate, delete the last object, duplicate with offset, copy and paste, align and distribute, set origin, apply transform. An object transform must change the transform, not bake vertices, in object mode.
7. Primitives with parameters (size, segments, sphere, torus, pyramid, wedge, stairs, tube), editable right after adding.
8. Inspector: numeric position, rotation, scale, dimensions; counts, area, volume and bounds; object list with icons for hide and lock, rename in place, drag order.

Each operation: schema and mutation with inverse, command with localised label and description, args bridge, unit test and language-neutral fixture checked by an independent oracle (for example trimesh or Three.js, as existing oracles do). Property tests: manifold and Euler characteristic, no NaN, undo restores exactly.

Done when: every point is implemented with tests, the crates compile, and `T/modeling-2026-12-23.md` lists each operation with its verified state and what is open.

## Context and hard rules

The user wants the lowpoly artifact editor production-ready: feature complete, interactive, rich previews, very fast, robust. The coordinator runs six parallel streams (boot, core, modeling, viewport, paint, io) in one shared live checkout. Work autonomously, never wait for user input, never idle. Use your own subagents (Sonnet medium for implementation, Haiku medium for read-only exploration), only for clearly separate pieces, at most two at once, because the Mac has only 16 GB.

Hard rules: obey `/Users/ueli/Documents/semio/CLAUDE.md`. No git command that modifies anything, no worktrees, no `AGENTS.md` edits, no comments inside definitions, no legacy or compatibility layers, tests first with language-neutral fixtures and an independent oracle, texts in English and German. Do not open or close tickets; notes go into T, generated output into `T/🗑️generated`. Compile only through `T/lowpoly-native.sh <name> artifact check --tests -p <crate>` started in the Terminal panel; it queues, so write code while you wait. If a run ends with exit 143, repeat it with `GRANT_MB=1280`. Never stop processes or delete caches of other sessions or tickets. Keep nothing important in /private/tmp. Requests to another stream go into `T/requests/<stream>.md` (append: date, your stream, file, exact lines, why); read your own `T/requests/<your stream>.md` before each batch and answer there. Report verified facts separately from inference.
