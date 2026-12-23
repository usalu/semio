# Brief: viewport stream

You own the `viewport` stream of the lowpoly editor. Read `T/plan-2026-12-23.md` first (ownership, decisions, rules), then `T/audit-viewport-2026-12-23.md`. T = `/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️07/☀️22/GET-LOWPOLY-WORKING-END-TO-END`.

Deliver, in this order, each as a batch that compiles:
1. The modal operation frame of decision 1: transient state with operation and parameters, live result in the view on the unchanged base, pointer drag and slider and typed number all changing the same parameter, Enter or click confirms as one undo step, Escape leaves no trace, last operation adjustable afterwards. Use it for extrude, inset, bevel, loop cut (cut line shown under the pointer before the click), then every other parametric operation. `lowpoly-modeling` supplies the pure operation functions; agree the signature with it at once and start with the existing engine functions.
2. Gizmo: snap by grid and by angle with a modifier, axis and plane lock by X, Y, Z, typed values during the drag, live readout of the value, global, local and normal orientation, pivot choice.
3. Camera: frame selection, frame all, front, back, left, right, top, bottom, perspective and orthographic in the shared World3d contract, with both the React and the wgpu renderer.
4. Display: solid, textured, wireframe and x-ray, edges, face orientation, selected element counts in the status text, clear hover and selection for vertices, edges, faces and objects in light and dark theme.
5. Selection by rectangle and lasso reachable from the UI with modifiers, select through or visible only, double click for loop.
6. Keyboard shortcuts for modes, tools, views and selection, customisable through the framework's keybinding system, without collisions; context menu per granularity through the framework builder; visible shortcut hints; accessible names and keyboard-only operation; touch.
7. Presence: selections, pointer and camera of other users.

Framework changes stay domain-neutral, keep every other editor working, and get tests in both renderers. Existing React laws and Vitest suites must stay green for files you touch.

Done when: every point is implemented with tests, the crates and TypeScript compile, and `T/viewport-2026-12-23.md` lists each feature with its verified state and what is open. As soon as `lowpoly-boot` has a running page (port 6078), check your features there.

## Context and hard rules

The user wants the lowpoly artifact editor production-ready: feature complete, interactive, rich previews, very fast, robust. The coordinator runs six parallel streams (boot, core, modeling, viewport, paint, io) in one shared live checkout. Work autonomously, never wait for user input, never idle. Use your own subagents (Sonnet medium for implementation, Haiku medium for read-only exploration), only for clearly separate pieces, at most two at once, because the Mac has only 16 GB.

Hard rules: obey `/Users/ueli/Documents/semio/CLAUDE.md`. No git command that modifies anything, no worktrees, no `AGENTS.md` edits, no comments inside definitions, no legacy or compatibility layers, tests first with language-neutral fixtures and an independent oracle, texts in English and German. Do not open or close tickets; notes go into T, generated output into `T/🗑️generated`. Compile only through `T/lowpoly-native.sh <name> artifact check --tests -p <crate>` started in the Terminal panel; it queues, so write code while you wait. If a run ends with exit 143, repeat it with `GRANT_MB=1280`. Never stop processes or delete caches of other sessions or tickets. Keep nothing important in /private/tmp. Requests to another stream go into `T/requests/<stream>.md` (append: date, your stream, file, exact lines, why); read your own `T/requests/<your stream>.md` before each batch and answer there. Report verified facts separately from inference.
