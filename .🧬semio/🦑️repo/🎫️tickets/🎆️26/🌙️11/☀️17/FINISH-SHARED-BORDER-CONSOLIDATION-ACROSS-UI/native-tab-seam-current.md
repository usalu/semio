# Native anchor tab seam

Anchor tabs now use the full row width and contiguous item positions, with shared `chrome_border_plan` resolving tab edges and hover/active priorities. The same packed positions are used by insert and nesting hit tests. Root drop and nest targeting also reads the row scroll offset, matching the painted view. Labels, grip, hit extents, clipping and drag tint retain their existing placement inside each tab.

The portable `tab-geometry.py` passes source-contract checks and packed/scroll midpoint geometry examples. The native Rust compiler parsed both edited modules successfully with `-Zunpretty=ast-tree`; this is syntax verification only, not type checking or a rendered native integration test. The controlled native compilation lane was not used. No separate mobile anchor-tab implementation was identified in this paint path.

## Files

- [🖼️chrome-frame-and-main-window/🦀️.rs](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🍱️view-chrome/🖼️chrome-frame-and-main-window/🦀️.rs)
- [🖼️chrome-frame-and-main-window/🦀️.rs](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/⚓️dock/🖼️chrome-frame-and-main-window/🦀️.rs)
- [FINISH-SHARED-BORDER-CONSOLIDATION-ACROSS-UI/tab-geometry.py](tab-geometry.py)
