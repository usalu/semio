# Editor action ownership

## Scope

The [map regression](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🧭️TiledMapHost/🧪️tests/🖊️editing/🟦️.tsx) initially delivered a feature inspection to `other-map` even though the user opened the menu on `surface`. This was a dispatch error independent of [request retirement](import-identity.md). The feature identifier must survive, and the mounted editor supplies its own address.

The [shared argument builder](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🗣️Interpreter/🌉️scene-host-contract/surface-action.ts) owns the surface for every action emitted through the affected editor dispatchers. World also supplies its own window argument. The shell still uses window provenance for controls and keeps domain arguments on app commands. No new window fallback was introduced.

- [🧩️BlockListHost/🟦️.tsx](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🧩️BlockListHost/🟦️.tsx)
- [📊️Table/🟦️.tsx](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📊️Table/🟦️.tsx)
- [🕸️NodeGraph/🟦️.tsx](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🕸️NodeGraph/🟦️.tsx)
- [🖌️Paint2dHost/🟦️.tsx](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🖌️Paint2dHost/🟦️.tsx)
- [🖋️InkCanvasHost/🎬️ink-gestures/🟦️.ts](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🖋️InkCanvasHost/🎬️ink-gestures/🟦️.ts)
- [✏️TextEditor/🧰️surface-state-and-delivery/🟦️.ts](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/✏️TextEditor/🧰️surface-state-and-delivery/🟦️.ts)
- [🌐️World3dHost/🏗️brush-mesh-and-menus/🟦️.ts](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🏗️brush-mesh-and-menus/🟦️.ts)
- [🌐️World3dHost/🧭️fit-and-presence/🔸️meshes-ref/🟦️.ts](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🧭️fit-and-presence/🔸️meshes-ref/🟦️.ts)
- [📐️Canvas2dHost/🔶️scene/🟦️.tsx](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📐️Canvas2dHost/🔶️scene/🟦️.tsx)
- [🕸️NodeGraph/🎬️flow-gestures/🟦️.ts](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🕸️NodeGraph/🎬️flow-gestures/🟦️.ts)
- [🕸️NodeGraph/🔷️diagram-node/🟦️.tsx](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🕸️NodeGraph/🔷️diagram-node/🟦️.tsx)
- [🕸️NodeGraph/🧭️wasm-graph-surface/🔶️window-instance-id/🟦️.tsx](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🕸️NodeGraph/🧭️wasm-graph-surface/🔶️window-instance-id/🟦️.tsx)
- [🧭️TiledMapHost/🧰️map-state/🟦️.ts](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🧭️TiledMapHost/🧰️map-state/🟦️.ts)
- [🖥️Board2dHost/🧰️board-session-state/🟦️.ts](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🖥️Board2dHost/🧰️board-session-state/🟦️.ts)
- [🗣️Interpreter/🗄️virtual-file-system/🟦️.tsx](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🗣️Interpreter/🗄️virtual-file-system/🟦️.tsx)
- [🗣️Interpreter/🖱️surface-menu/review.ts](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🗣️Interpreter/🖱️surface-menu/review.ts)

## Native menus

The [native menu opener](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🖐️pointer/⌨️keyboard-and-palette/🪟️context-menu/🦀️.rs) distinguishes plugin surface rows from the fallback command list. The [recursive scope function](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🖐️pointer/🔖️identity-and-types/🦀️.rs) applies the clicked window and resolved surface to nested plugin rows. Fallback menus and [deferred suggestions](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🖐️pointer/⌨️keyboard-and-palette/🔁️deferred-menus/🦀️.rs) retain window addressing without inventing a surface. This covers the action descriptor. Native rendering and activation still require execution.

## Verification

The [shared cases](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧪️tests/🧫️fixtures/🔬️window-action-context/🔣️.json) exercise both a conflicting pair of addresses and empty arguments. The [browser tests](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧪️tests/🔬️window-action-context/🟦️.ts) independently calculate expected addresses with fast-json-patch. The [Rust test](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🧪️tests/🔬️wgpu-command-registry/🦀️.rs) constructs a nested menu and checks the resulting serialized arguments. The [map case](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🧭️TiledMapHost/🧪️tests/🧫️fixtures/window-menu.json) exercises the actual menu selection after out-of-order replies.

A paint test missed its held press on a busy run. The old timer counted 16 ms for each callback regardless of elapsed time. The [late callback case](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🖌️Paint2dHost/🧪️tests/🧭️navigator-camera/late-poll.json) in the [navigator suite](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🖌️Paint2dHost/🧪️tests/🧭️navigator-camera/🟦️.tsx) reproduced the error with a controlled monotonic clock. Neither expected resynchronization ran. The [press queue](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🖌️Paint2dHost/🚦️held-press/🟦️.ts) now measures a deadline from the first press and renews it after each overdue notification. A blocked event loop still delays delivery until the next available poll.

- 73 focused menu and address tests, 587 canvas and related editor tests, 311 graph and map tests, 222 paint tests and 984 renderer tests passed. Suites overlap. Test environments reported React act warnings, duplicate Three.js modules and simulated canvas limitations.
- TypeScript checked 21 selected sources without errors. Tree-sitter parsed the four changed Rust sources.
- The native shortcut job is compiling. The new input-2 window action test and the navigation, action, diff and feed jobs are pending capacity. Native runtime and cross-platform verification remain open.
