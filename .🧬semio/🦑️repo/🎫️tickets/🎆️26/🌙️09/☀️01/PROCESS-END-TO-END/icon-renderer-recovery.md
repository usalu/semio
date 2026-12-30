# IconRenderHost and ShellHost recovery

The release import audit identified four missing targets, each referenced by its live owner: ShellHost pane-fold tests, IconRenderHost sheet-view tests, and IconRenderHost DXF production export. Authenticated fleet mesh reads from g1-m02 and g1-m21 returned matching SHA-256 values for all four. Thirteen reachable peers returned matching hashes for the three source files; the fixture existed on these two peers. Files were created exclusively after verifying hashes, with no overwrite.

- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🪟️pane-folds/🟦️.ts`: `92aac91f73d0e94f08565c4a271c6685cbb785d2f8558f6b479e412d089a6f1a`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🖼️IconRenderHost/🔍️sheet-view/🧮️math/🟦️.ts`: `ce8b6c34e59ab8cb77c40d3ce61f525780fcc11e9310529fdc153c0efe735b42`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🖼️IconRenderHost/🧪️tests/🧫️fixtures/🔍️sheet-view/🔣️.json`: `a28f789c5bec67f315c6eee2544fc72aa66e1e6235afde680e52a3dcb62d6ee1`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🖼️IconRenderHost/📤️export/📖️drawing/🟦️.ts`: `3964ad7e26f377d33cc13e03049c4e347fc8d5dbd24a665433f792b6cfcd5f73`

A recursive relative-import existence check scanned five TypeScript files and found no missing dependencies. The sheet-view test uses Three.js as an independent geometry oracle and the pane-fold test uses lodash as an independent state oracle. No heavy tests were started while the release awaited capacity. This shared ticket remains open for its coordinator.

## Interactive preview integration

The live root had lost its sheet view and displayed a static image. Authenticated g1-m02 and g1-m21 agreed on the integrated root and view. A reviewed comparison found the root differences limited to sheet preview integration. The missing view was created exclusively and the root was restored after verifying its prior hash; a targeted placement prop was merged into the shared IconShotFrame while preserving the other live code.

- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🖼️IconRenderHost/🟦️.tsx`: `df9c01dbd1ba216d798a53ec5df848707d0eee4f6bb39eacab7818690a7cd46c`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🖼️IconRenderHost/🔍️sheet-view/🟦️.tsx`: `73d48b85368916012e20b236a99bd63d809469482a586c02943c48c0e94181a2`
- `🧰️framework/🔨️modules/🖱️ui/🎯️targets/⚛️react/🔌️host-ports/🟦️.tsx`: `882cdd0d3d409a3731defcc509bc24b38e65a589b2ec9de967b1e49bdfff9f9d`

With pinned PLAYWRIGHT_BROWSERS_PATH, run 20261228T201340395Z-85413-bpqjbw passed all eight selected pane folds, geometry, interaction, and raster refinement tests. The manual screenshot test was excluded because it writes into another ticket. Recursive relative import inspection covered 34 files with no missing targets.

## Cross-platform Chromium preview test

Replaced the active manual screenshot block with a file-free Chromium rendering test. The CSS path resolves relative to the test module using Node URL semantics; the shared Chromium launcher is reused. The test checks rendered viewport, frame and image geometry, elliptical masking, opaque background and progress in English and German. UI interactions remain exercised by jsdom; Chromium checks rendered markup and styles. No screenshots or other-ticket files are written.

The full scoped suite passed all 9 tests in run `20261228T202114386Z-6413-yxj8ch` with the repository-pinned browser path. Test file SHA-256: `039e2f5eddc5902d6314403adc631223986f59ee5ec8b5e30f62f0c32ae0914c`.
