# Editor ownership audit

The scan traced editor view resolution, command admission and transient publication. These two concrete paths need independent regression cases with two windows. Reading `active_utility_id` alone is not evidence of a defect because the runtime projects the addressed window into that field.

## Puzzle 5D fill overrides a window utility

The [`puzzle5d_scene_active_utility`](../../../../../../../../✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/🖐️5d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧭️view/🦀️.rs) helper returns the app-wide `fill` tool before reading `active_utility_by_window_id`. Its comment assumes tools and utilities are mutually exclusive. That assumption no longer matches the shell. Both the scene publication and [`dispatch_puzzle5d_action`](../../../../../../../../✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/🖐️5d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎬️dispatch/🦀️.rs) use the helper. An armed fill tool therefore masks a utility selected in another window, and that window publishes and processes fill interaction instead of its own utility. Compare the shared selection rule already used by Puzzle 3D.

[`engagement_abort`](../../../../../../../../✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/🖐️5d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/🛑️engagement-abort/🦀️.rs) separately tests the app-wide fill bit. Escape from a utility-owning sibling aborts the active fill run and clears the app tool. Resolve the addressed gesture consistently at both call sites, preserving explicit null and the app-wide fill register.

## DWG shares canvas sessions across windows

[`DwgCanvasTransient`](../../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🖊️dwg/🏅️standards/🔟ac1024/🪆️subsets/✳️any/✏️editor/🫧️transient/🦀️.rs) registers a window owner but also declares the editor-wide transient root. [`DwgCommandWork::step`](../../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🖊️dwg/🏅️standards/🔟ac1024/🪆️subsets/✳️any/✏️editor/🎮️commands/🦀️.rs) decodes `context.transient.session` and publishes `EphemeralEmit.transient`, the app transient channel. The framework context stores that channel separately from `window_transient`. The render route decodes `transient_view.snapshot.session` as well. Despite the registered owner, no DWG call site reads or writes its addressed window transient.

Each window selects a utility, but the next command runs `DwgSession::adopt_tool` on the single shared session. A different tool calls `cancel()` and discards an unfinished sibling gesture. The session also carries camera, viewport, input and transient choices, so those values and previews can leak between split windows. Capture and publish through the addressed window transient, and test two distinct canvas instances with alternating commands and independent in-flight strokes.

The `active_tool` helper first flattens the selected window utility and then falls back to `active_utility_id`. An explicit null in the addressed canvas register is therefore indistinguishable from an absent entry, allowing a projected utility from a different target to reappear. A fixture should distinguish a missing entry from explicit clearing when the caller window is not the canvas.

DWG registers every drawing and modification mode in `utilities()` and never reads the app `active_tool_id`. The manifest taxonomy should be reviewed alongside the per-window gesture repair. The current naming alone does not establish that every mode belongs in the shared tool catalog.

## Scope

These findings follow the actual code paths and have not yet been executed as failing native end-to-end tests. Other similarly named lookups may be correct because they consume the addressed view projected by the host. The audit did not establish full monorepo coverage.
