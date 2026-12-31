# Tool dock parity across modes and layouts

Switching to a mode that omits an armed tool now folds its visual selection while keeping the app-wide register. Switching back makes the tool controls available again. A leaf moved to another desktop anchor receives selection at its actual position. A tool change clears stale leaf selections at other anchors, and cold native restore can recover an explicitly saved moved leaf.

Tool leaves require explicit selection in the shared browser panel navigator. Browsing into a Tool category stops at the tab row even when a leaf is remembered. The same browser navigator serves desktop and mobile, and the native dock applies the same default-path rule. A mobile category without a selected leaf folds its content plane and keeps its tabs mounted for keyboard focus.

The initial utility resolver now admits a window's declared utility independently of the app tool on both renderers. [Initial utility report](initial-window-utility-current.md)

## Verification

- 65 tests passed across the browser Tool, dock projection and registry suites. The new mode and moved-anchor regressions reproduced the prior failures.
- Five mounted narrow-sheet tests and two leaf-navigation tests passed.
- Real Chromium verified English and German at four widths. The folded Tool sheet ends at the tab row with a zero-pixel seam, expands its scroll body on keyboard activation and preserves focus on the pressed tab.
- Sixteen native projection decisions matched SQLite. Six native path reconciliations and four moved-leaf checks passed in the extracted Rust harness. Four changed native sources parsed, and eleven TypeScript sources transpiled with zero diagnostics.
- The complete repo typecheck and mounted WGPU tests remain queued for host capacity. The native integration test is available for the moved-leaf path.

## Sources

- [⚙️settings-and-dock-persistence/🦀️.rs](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🚶️session/⚙️settings-and-dock-persistence/🦀️.rs)
- [⚓️dock-model-and-measures/🦀️.rs](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/⚓️dock/⚓️dock-model-and-measures/🦀️.rs)
- [🖼️chrome-frame-and-main-window/🦀️.rs](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/⚓️dock/🖼️chrome-frame-and-main-window/🦀️.rs)
- [🪟️wgpu-window-pane-chrome/🦀️.rs](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🧪️tests/🪟️wgpu-window-pane-chrome/🦀️.rs)
- [🪟️panel-reveal-and-tool-tabs/🟦️.ts](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🏗️dock-assembly/🪟️panel-reveal-and-tool-tabs/🟦️.ts)
- [🧭️PanelTabBar/🟦️.tsx](../../../../../../../🧰️framework/🔨️modules/🖱️ui/🧱️elements/🧭️PanelTabBar/🟦️.tsx)
- [🗂️WindowChrome/🟦️.tsx](../../../../../../../🧰️framework/🔨️modules/🖱️ui/🧱️elements/🗂️WindowChrome/🟦️.tsx)
- [📐️Layout/🟦️.tsx](../../../../../../../🧰️framework/🔨️modules/🖱️ui/🧱️elements/📐️Layout/🟦️.tsx)
- [⌨️keyboard-open/🟦️.ts](../../../../../../../🧰️framework/🔨️modules/🖱️ui/🧱️elements/🖼️Panel/⌨️keyboard-open/🟦️.ts)
- [🖼️Panel/🟦️.tsx](../../../../../../../🧰️framework/🔨️modules/🖱️ui/🧱️elements/🖼️Panel/🟦️.tsx)
- [🏭️registry-utilities/🟦️.ts](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/../🧪️tests/🏭️registry-utilities/🟦️.ts)
- [🔶️brand/🟦️.tsx](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/📋️panel-hosting/🔶️brand/🟦️.tsx)
- [🗂️panel-selection/🟦️.ts](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/📋️panel-hosting/🗂️panel-selection/🟦️.ts)
- [🎛️command-registry/🟦️.tsx](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🎛️command-registry/🟦️.tsx)
- [🧪️tests/tool-dock-projection.test.ts](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🏗️dock-assembly/🧪️tests/tool-dock-projection.test.ts)
- [🧩️component/mobile-overflow.test.ts](../../../../../../../🧰️framework/🔨️modules/🖱️ui/🧱️elements/📐️Layout/🧪️tests/🧩️component/mobile-overflow.test.ts)
- [🧩️component/🟦️.tsx](../../../../../../../🧰️framework/🔨️modules/🖱️ui/🧱️elements/📐️Layout/🧪️tests/🧩️component/🟦️.tsx)
- [🧭️PanelTabBar/open-leaf.test.tsx](../../../../../../../🧰️framework/🔨️modules/🖱️ui/🧱️elements/🧭️PanelTabBar/open-leaf.test.tsx)
- [🧪️tests/tool-dock-projection.json](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🏗️dock-assembly/🧪️tests/tool-dock-projection.json)
- [Independent projection verification](verify-tool-dock.py)

