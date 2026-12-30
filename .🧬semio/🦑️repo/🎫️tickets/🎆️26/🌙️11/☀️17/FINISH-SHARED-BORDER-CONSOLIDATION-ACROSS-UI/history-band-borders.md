# History band shared borders

History-editing actions now sit in one wrapping shared-border row. Disabled controls stay in the tab order, retain their reason and remain direct cells of the row. The reprojection action uses the same border owner. The surrounding status still wraps in the shell subfooter, with larger targets for coarse pointers.

The native history and folder-reconnect bands use one layout for adjoining button rectangles and the native shared-border compositor for their seams. The compact layout preserves wrapping and its reachability while removing inter-button spacing.

## Verification

- The React history-editing and reprojection suites passed, including labels, shortcuts, refused control focus and document-load status.
- Chromium checked the real stylesheet at 375, 768 and 1440 px in English and German. Controls remained reachable and adjacency checks found no gaps on shared rows.
- The browser fixture now checks the inert canvas under a mobile panel and measures the dock body separately from the cap that shares the footer. The setup had asserted earlier layout behavior and failed even before the border changes.
- The native layout function passed an isolated executable against the shared history-control labels, including horizontal and wrapped joins. Four affected Rust sources parsed. Full native WGPU painting remains unverified.

## Files

- [🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/⏪️time-travel/🟦️.tsx](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/⏪️time-travel/🟦️.tsx)
- [🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/⏪️time-travel/🧪️tests/📐️geometry/🟦️.tsx](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/⏪️time-travel/🧪️tests/📐️geometry/🟦️.tsx)
- [🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/⏪️time-travel/🧪️tests/🧩️component/🟦️.tsx](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/⏪️time-travel/🧪️tests/🧩️component/🟦️.tsx)
- [🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/⏪️time-travel/🧪️tests/📡️reprojection-status/🟦️.tsx](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/⏪️time-travel/🧪️tests/📡️reprojection-status/🟦️.tsx)
- [🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🎛️prefs/⏪️time-travel/🦀️.rs](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🎛️prefs/⏪️time-travel/🦀️.rs)
- [🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🗨️view-overlays/⏪️time-travel/🦀️.rs](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🗨️view-overlays/⏪️time-travel/🦀️.rs)
- [🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🗨️view-overlays/📎️local-folders/🦀️.rs](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🗨️view-overlays/📎️local-folders/🦀️.rs)
- [🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🧪️tests/🧪️wgpu-time-travel/📐️band-layout-and-focus/🦀️.rs](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🧪️tests/🧪️wgpu-time-travel/📐️band-layout-and-focus/🦀️.rs)
- [chrome-band-edges.py](chrome-band-edges.py)
