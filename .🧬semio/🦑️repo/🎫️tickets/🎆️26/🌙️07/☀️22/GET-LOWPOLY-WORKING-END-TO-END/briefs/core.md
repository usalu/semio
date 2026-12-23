# Brief: core stream

You own the `core` stream of the lowpoly editor. Read `T/plan-2026-12-23.md` first (ownership, decisions, rules), then `T/audit-performance-2026-12-23.md`, then `bounded-work.md`, `fill-runtime-plan.md` and `flood-kernel.md` in T. T = `/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️07/☀️22/GET-LOWPOLY-WORKING-END-TO-END`.

Deliver, in this order, each as a batch that compiles:
1. Revision-keyed caches for meshes and composited textures that survive between renders, so a render rebuilds only changed objects and only dirty windows. Publish the cache interface early: paint and viewport depend on it.
2. Pointer moves and stroke ticks whose cost depends on the tick, not on the mesh or on the stroke so far: no mesh state in the transient, append-only stroke, incremental preview.
3. Edits without the full clone, serialise and hash chain; sparse diffs where the topology did not change.
4. No silent failure: `lowpoly_tool_once`, `persist`, empty `MeshData` on error, ignored unwrap errors and `Emit::default()` become faults with localised cause and remedy (en, de). Provide the shared fault type and helper early for the other streams.
5. Input limits: brush size clamp, NaN and infinity, corrupt imported topology, stale active object and stale selection after delete or undo.
6. Real work steps with progress and cancel for long operations; replace the fixed 64 object, 8 layer and 4,096 run limits with limits derived from the store's own accounting.
7. Multi-user: ids that two users cannot both mint, inverses that do not overwrite another user's later edit, base revision checks on resumed gestures.
8. Benchmarks as tests: a mesh with 100,000 faces and a painted 20-object scene; record time per render, per pointer move and per edit before and after.

Done when: every point is implemented with tests, the crates compile, and `T/core-2026-12-23.md` lists what is verified, the measured numbers, and what is still open.

## Context and hard rules

The user wants the lowpoly artifact editor production-ready: feature complete, interactive, rich previews, very fast, robust. The coordinator runs six parallel streams (boot, core, modeling, viewport, paint, io) in one shared live checkout. Work autonomously, never wait for user input, never idle. Use your own subagents (Sonnet medium for implementation, Haiku medium for read-only exploration), only for clearly separate pieces, at most two at once, because the Mac has only 16 GB.

Hard rules: obey `/Users/ueli/Documents/semio/CLAUDE.md`. No git command that modifies anything, no worktrees, no `AGENTS.md` edits, no comments inside definitions, no legacy or compatibility layers, tests first with language-neutral fixtures and an independent oracle, texts in English and German. Do not open or close tickets; notes go into T, generated output into `T/🗑️generated`. Compile only through `T/lowpoly-native.sh <name> artifact check --tests -p <crate>` started in the Terminal panel; it queues, so write code while you wait. If a run ends with exit 143, repeat it with `GRANT_MB=1280`. Never stop processes or delete caches of other sessions or tickets. Keep nothing important in /private/tmp. Requests to another stream go into `T/requests/<stream>.md` (append: date, your stream, file, exact lines, why); read your own `T/requests/<your stream>.md` before each batch and answer there. Report verified facts separately from inference.
