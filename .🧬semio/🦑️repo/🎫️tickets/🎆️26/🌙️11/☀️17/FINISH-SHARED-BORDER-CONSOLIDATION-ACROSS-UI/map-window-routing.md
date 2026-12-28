# Map window routing

The [map host](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🧭️TiledMapHost/🟦️.tsx) now starts a new interaction session when its document owner, window, controller or surface changes. The [map state](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🧭️TiledMapHost/🧰️map-state/🟦️.ts) reads the addressed window's utility through the shared viewport input hook. When no register value is available, the scene supplies the initial mode. Clearing a live utility restores rectangular selection. App tools remain separate. Cursor, key hints, selection method and editing now use the same choice.

[Pointer handling](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🧭️TiledMapHost/👆️map-pointer/🟦️.ts) tracks the press by pointer ID, ignores idle hover outside the canvas and releases a captured selection if the utility changes. Navigation can continue during a utility change. A second touch cancels a [vertex drag](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🧭️TiledMapHost/🛠️map-editing/🟦️.tsx) only inside its map. The map and 3D hosts share [pointer capture](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/⌨️editor-input/🟦️.ts) for presses replayed after release.

## Evidence

- The [fixture](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🧭️TiledMapHost/🧪️tests/🧫️fixtures/window-utility.json) covers the seven identifiers in the [GIS window declaration](../../../../../../../✏️s/🔌️plugins/🌍️gis/🗿️artifacts/🗺️gismap/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🪟️windows/🗺️map/🦀️.rs) and a cleared utility. The identifiers matched in declaration order. The [editing tests](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🧭️TiledMapHost/🧪️tests/🖊️editing/🟦️.tsx) use D3 to check the location drawn after a delayed command.
- Five routing cases failed before implementation. A further controller replacement test exposed an edit sent after the drag lost its owner. The final graph and map run passed 310 tests across 20 suites including mouse and touch capture, delayed presses, foreign pointer events and controller changes.
- The 54-suite editor run passed 555 tests. The 48-suite renderer run passed 983 tests. The suites overlap. Selected TypeScript checks covered 9 map and shared sources and 19 related editor sources with zero errors.
- Chromium passed two-board keyboard traversal and a held drag crossing the canvas edge. The map cases used simulated input. Some suites reported duplicate Three.js imports, unavailable simulated canvas contexts or intentionally discarded events.

## Remaining verification

The three native checks for addressed actions, navigation and shortcuts still share a build directory. The action test was compiling dependencies at the latest poll. Physical input, hardware rendering and full platform coverage remain unverified. See [editor surface layout](editor-surface-layout.md) for prior geometry checks.
