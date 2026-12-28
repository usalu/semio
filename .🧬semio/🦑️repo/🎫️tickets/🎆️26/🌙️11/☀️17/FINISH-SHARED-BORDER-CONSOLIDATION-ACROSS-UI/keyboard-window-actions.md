# Keyboard ownership across editor windows

## What changed

The [shared shortcut cases](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🧪️tests/🧫️fixtures/🧰️utility-shortcuts/🔣️.json) exercise two canvas instances, a tree, a preview and a missing or inactive pane. Seven cases failed when matching stopped at the first key in the app. A shortcut for a sibling could hide the active pane's action or utility, or hide an app command. The browser now checks the addressed window and declared command owners before choosing a binding. Tool shortcuts retain app scope. The same choice drives document opening and repeated key edits. An unowned action still supplies a localized notice. Ties among eligible actions follow declaration order, while an eligible utility retains its prior priority.

The native matcher reads the dock kind and resolves a key once per event. Losing the active pane can no longer silently direct the shortcut to a previously addressed session window. The [native test](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🧪️tests/⌨️wgpu-chord-example-role-parity/🦀️.rs) reads the same input cases.

## One paste per keyboard event

The command palette now runs after window shortcuts in the shared shell dispatcher. Paste claims the key without cancelling the browser's clipboard delivery. The earlier palette-only guard left a second delivery to the typing handler, which a real hook test reproduced. The [event corpus](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧪️tests/⌨️keyboard-claim/🔣️.json) now runs through React Testing Library and jsdom with the palette registered first. It also checks that removing the last window shortcut leaves palette handling intact.

## Opening and status feedback

The document-access port is independently importable. Opening tests use the product's actual access policy and backbone relay without loading the unrelated WebAssembly services. The busy-file message follows the existing English and German file-opening fixture. Stall notices use the current stall contract. [Localized examples](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧪️tests/⏱️command-stall/localized.json) check that unknown locales render both complete translations with each language's number formatting and that substitution leaves literal labels intact.

## Verification

| Run | Evidence |
| --- | --- |
| [Keyboard, opening and stall tests](vitest-keyboard-actions.config.ts) | 425 passed in 19 files |
| [Shared shell and UI tests](vitest-keyboard-scope.config.ts) | 54 passed in six files, including the Chromium mobile layout case |
| Wider renderer suite | 979 passed in 48 files |
| [Focused TypeScript diagnostics](keyboard-action-types.cjs) | 17 selected sources without errors |
| Broader TypeScript diagnostics | 1,262 selected sources in 8,281 files without errors |
| [Rust syntax](keyboard-action-parse.cjs) | Five sources parsed |

The suites overlap. Some runs logged duplicate Three.js imports. The clipboard test verifies event ownership and browser cancellation in jsdom. It does not read the system clipboard. The [isolated mobile model](mobile-panel-selection.md) completed 1,024 page cycles. The [headless routing](window-action-routing.md) build is compiling dependencies. The navigation retry and shortcut selection run in semio-renderer-wgpu-shell-tests-input-3 are queued for memory. Native execution, physical input and the complete cross-platform editor inventory remain open.
