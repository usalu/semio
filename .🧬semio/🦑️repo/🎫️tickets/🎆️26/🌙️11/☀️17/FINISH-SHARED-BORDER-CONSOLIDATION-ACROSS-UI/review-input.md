# Review controls and keyboard ownership

## What changed

The [editor menu key](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/⌨️editor-input/menu.ts) now has one interpretation across diff, timeline, event feed, tree, canvas, outline, node graph and 3D suggestions. The menu key and Shift+F10 work once per press. Composition, repetition, previously handled input and Ctrl, Alt or Meta combinations stay with their existing owners.

The [review hosts](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🗣️Interpreter/🖱️surface-menu/review.ts) use the shared scroll surface and localized region names. Pointer requests preserve their point. Keyboard requests target the focused element. The originating window and surface own the reply. A keyboard request expires on blur even if focus returns before the reply. The [tree](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🗣️Interpreter/🖱️tree-menu/🟦️.tsx) uses the same lifetime and retains its row anchor without synthesizing a second pointer event. Timeline authors use data-author-id to avoid duplicate document IDs across checkpoints and panes. Checkpoint navigation keeps a single row in the tab order.

The [history controls](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🌳️tree-windows/history-shortcuts.ts) derive Undo and Redo shortcuts from the owning app's overrides, including an explicit unbinding. Other controls retain their authored labels. The [terrain compass](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🗺️WorldTerrainLayer/🧭️compass/🟦️.ts) follows the existing Shift+N and Shift+3 through Shift+7 fixture. App bindings take precedence.

## Verification

The [portable review cases](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧪️tests/🆚️diff-view-produced-surface/review.json) exposed the stale reply after focus left and returned. The [tree cases](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🗣️Interpreter/🖱️tree-menu/🧪️tests/window.json) reproduced the same error. Held or composing keys also reproduced across 3D and graph inputs. All passed after the changes.

| Check | Result |
| --- | --- |
| [Review, tree, history, terrain, retirement and host integration](vitest-review.config.ts) including Chromium diff sizing and the independent diff oracle | 60 passed across 13 files |
| World tools | 563 passed across 55 files |
| Canvas utilities | 589 passed across 52 files |
| Paint ownership | 279 passed across 11 files |
| [Worker receipt cases](../../../../../../../🧰️framework/🔨️modules/🛰️backbone/🧱️worker-wire/🧪️tests/archive.json) against Ajv and the wire decoder | 10 passed |
| [Selected TypeScript sources](paint-ownership-types.cjs) | 188 checked in a 4,606-file program, zero diagnostics |

The suite required the missing [archive receipt schema](../../../../../../../🧰️framework/🔨️modules/🛰️backbone/🧱️worker-wire/🧬️archive-application.json) and [bounded session retirement marks](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🔌️PluginRuntime/🧺️handle-ui-intake/🔍️retirement-trace/🟦️.ts). The schema follows the existing worker type and positive safe-integer receipt range. The marks share the prior opt-in flags and per-name limit. Streamed strokes now identify the paint action when selecting the resend style. Raster fixtures implement the layer picker.

The DOM emulator warns about unavailable canvas contexts and some suites warn about duplicate Three.js imports. The paint results cover interaction and ownership, not GPU pixels. Native runs for rendering, overlays, Puzzle and window routing with document replay are still queued for memory. The earlier native runtime routing assertion passed in Cargo, but its wrapper refused post-build compiler partition custody. See [mode scopes](mode-scopes.md).
