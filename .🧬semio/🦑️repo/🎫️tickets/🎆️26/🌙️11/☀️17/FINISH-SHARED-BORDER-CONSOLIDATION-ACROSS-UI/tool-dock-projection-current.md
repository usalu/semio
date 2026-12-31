# Tool dock selection and shared borders

The native desktop dock and mobile sheet now project the exact focused app's active tool. A newly armed tool can reveal its own controls, and an unchanged tool stays armed while the user browses another category. Switching to an unarmed app leaves that app unarmed. Clearing a tool keeps the Tool tab rows visible and folds their empty body. Explicit initial restoration reads only a saved, valid Tool leaf for the primary app. Agent tool assignments and explicit agent Tool paths update the focused app register and request a refresh.

Desktop pointer and accessibility presses and mobile presses dispatch the versioned app-wide tool action. Pressing a selected leaf again clears the register. A generic default-path or remembered-child traversal ends at the Tool category, so opening the category does not silently activate its first tool.

The native desktop tab painter now packs adjacent controls against a shared border. Tab scrolling, drag insertion and branch nesting use the same positions. [Native tab seam report](native-tab-seam-current.md)

## Verification

- 62 tests across three browser-side suites passed, including mounted React tool projection in both layouts and the registry utilities. [Canvas bounds repair](canvas-bounds-current.md)
- Sixteen fixture cases using the extracted Rust projector matched SQLite, and six native default/remembered reconciliation cases passed.
- Fifteen touched Rust sources parsed. Both cross-language fixture paths resolve from the native test.
- The mounted WGPU tests for activation and projection are queued behind host capacity. Native rendered seam and fold verification remain open.

## Sources

- [🧬️component/🦀️.rs](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/⚓️dock/🧬️component/🦀️.rs)
- [⚓️dock-model-and-measures/🦀️.rs](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/⚓️dock/⚓️dock-model-and-measures/🦀️.rs)
- [🧩️session-and-topology/🦀️.rs](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🐙️state/🧩️session-and-topology/🦀️.rs)
- [🔖️identity-and-types/🦀️.rs](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🚶️session/🔖️identity-and-types/🦀️.rs)
- [⚓️dock-model-and-measures/🦀️.rs](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🚶️session/⚓️dock-model-and-measures/🦀️.rs)
- [⚙️settings-and-dock-persistence/🦀️.rs](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🚶️session/⚙️settings-and-dock-persistence/🦀️.rs)
- [🖼️chrome-frame-and-main-window/🦀️.rs](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🪀️view-panels/🖼️chrome-frame-and-main-window/🦀️.rs)
- [🔎️pump-activation/🦀️.rs](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🖐️pointer/⌨️keyboard-and-palette/🔎️pump-activation/🦀️.rs)
- [🎯️shell-hit/🦀️.rs](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🖐️pointer/🖱️pointer-input/🎯️shell-hit/🦀️.rs)
- [🚶️shell-session/🦀️.rs](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/../🎯️targets/🧊️wgpu/🚶️shell-session/🦀️.rs)
- [🪟️wgpu-window-pane-chrome/🦀️.rs](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🧪️tests/🪟️wgpu-window-pane-chrome/🦀️.rs)
- [🖼️chrome-frame-and-main-window/🦀️.rs](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🍱️view-chrome/🖼️chrome-frame-and-main-window/🦀️.rs)
- [🖼️chrome-frame-and-main-window/🦀️.rs](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/⚓️dock/🖼️chrome-frame-and-main-window/🦀️.rs)
- [🍱️shell-view-chrome/🦀️.rs](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/../🎯️targets/🧊️wgpu/🍱️shell-view-chrome/🦀️.rs)
- [🪞️agent-shell-state/🦀️.rs](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🚰️frame-pumps/🪞️agent-shell-state/🦀️.rs)
- [🧪️tests/tool-dock-projection.test.ts](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🏗️dock-assembly/🧪️tests/tool-dock-projection.test.ts)
- [🧪️tests/tool-dock-projection.json](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🏗️dock-assembly/🧪️tests/tool-dock-projection.json)
- [Independent projection verification](verify-tool-dock.py)

