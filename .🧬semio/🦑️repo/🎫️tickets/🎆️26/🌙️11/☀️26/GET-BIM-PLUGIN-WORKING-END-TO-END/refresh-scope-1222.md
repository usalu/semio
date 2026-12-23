# refresh-scope

## Result
Every BIM command now returns the narrowest refresh scope derived from what it emitted. Nothing in Rust has been compiled or run (central build). The TypeScript part is tested.

No framework patch: `UiDirtyScope::Partial` and `ArtifactEditor::interaction_scope` already cover it.

## Scope rules (one place: `E/🖥️play-app/🔄️refresh-scope/🦀️.rs`)

| the command emitted | refreshed |
|---|---|
| document, draft, child or event changes; an unknown effect | everything |
| app config (tool preferences) | measures, engagements |
| a window's config | that window's bodies, measures, engagements (camera: the bodies only) |
| a changed preview in the window transient | the addressed window |
| another changed transient field | engagements |
| `SetActiveUtility` | all window bodies, utilities, tools, measures, engagements |
| interaction select (also clear, select all) | all window bodies; outliner, properties, library, families, classification; engagements, measures |
| download, open window, nothing | nothing |

A pointer move therefore refreshes the window under the pointer, plus engagements only when the gesture stage changes.

The language-neutral table `E/🧪️tests/🎯️refresh-scope/🗂️fixtures/🔣️.json` classes all 140 registered commands. Its test fails when a command is missing. The law there renders 7 window bodies, 10 panel bodies, engagements and measures before and after each row that has arguments, fails on a changed body outside the scope, and on a scope wider than the row's class allows.

Framework verbs: cut and paste keep the framework's full refresh (model edits); copy is handled by the framework.

## Hidden panels
Found: the React shell asked the guest for all 10 BIM panel bodies on every full refresh, open or not. Windows were already limited to mounted ones (a background tab of a stack counts as mounted).

Fixed: only panels on screen are requested, plus the framework tool-run panel, which the shell reads while closed. A skipped panel is remembered and fetched when shown. Files under `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine`: `🧱️elements/🛠️ShellHelpers/🔄️ui-refresh/🟦️.ts`, `🧱️elements/🏛️ShellHost/🔁️contributions-refresh/🟦️.ts`, `🧱️elements/🏛️ShellHost/📋️panel-hosting/🔶️brand/🟦️.tsx`, fixture `🧱️elements/🛠️ShellHelpers/🧪️tests/🧫️fixtures/🙈️hidden-panel-fetch.json`, test `🧪️tests/🙈️hidden-panel-fetch/🟦️.ts`. The wgpu shell was not checked.

## Caching (item 2)
Not built. The interaction topology is already memoised by the framework (keyed by store and config generation), and inference is memoised. After the narrowing, panel bodies are rebuilt only on document edits (a revision cache would miss anyway) and on selection changes. A body cache for the latter needs `BuiltNode` to be cloneable (framework) and a slot in a retained owner; if selection still feels slow on large models, that is the next step, mainly for library and schedule.

## Other changes
- `E/🖥️play-app/🦀️.rs`: `handle` wraps the emit; `interaction_scope` added.
- `E/🗃️io-and-retained-commands/🦀️.rs`: the retained route wraps the emit.
- Export commands (schedule CSV, model, sheets): download emits with no refresh.
- `E/🧪️tests/🧰️fixture/🦀️.rs`: `dispatch_scoped`.
- Mirror crate mounts `refresh_scope_tests`.

## Tests run
- `🙈️hidden-panel-fetch`: 10 pass.
- `🪟️mounted-window-fetch`: 16 pass; `🔁️refresh-coalescing`: 49 pass (`repo test-file`).
- `repo typecheck` on the four TypeScript files was aborted by host memory pressure (exit 130): no type check.

## Unverified, likely to fail first
- The Rust compile: window kind ids used as match patterns, `INTERACTION_SELECT_ACTION_ID` comparison, `mutation.window_kind_id`, the law's use of `window_engagements`/`window_measures` and `Debug` on measures.
- The law's row arguments: a command that faults on the demo model panics with its id. New rows assume the demo's storeys `st-first`, `st-ground` and wall `w-south`.
- The hidden-panel behaviour has not been seen in a browser.

## Later additions
- `toggleSnap` writes the app config: measures, status line and the addressed window (current preview). `setToolOption` is in the table with class `preference` (measures and status line, no window, no panel).
- `OpenWindow` and `Notify` effects refresh nothing.
- Section window: the column base/top handles (`overlay::section_column_records`) are appended to the overlay, which is part of the section scene key.
- Outliner: view rows of a kind with a window kind offer "Open view"/"Ansicht öffnen" (`setView`, with the window ids when one is open); sheet rows read number and paper from the snapshot. `outliner::render` and `views::views_row` take the view state.
