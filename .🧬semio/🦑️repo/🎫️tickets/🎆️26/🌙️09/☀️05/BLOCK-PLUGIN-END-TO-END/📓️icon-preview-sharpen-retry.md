# Drawing preview cancellation and retry

The mounted drawing preview now keeps a bounded raster on screen while the user cancels or retries a full-resolution render. Retry after interruption restarts the full-resolution request directly while the image still needs more pixels. Zoom changes after cancellation or failure respect the stopped state. The resulting image, progress, and cancellation are tied to the exact preview and mounted surface. The next image is measured independently after it loads.

The regression run `20261230T063806364Z-57429-zhy9p8` observed that a Retry issued an extra bounded render before sharpening again. The final mounted jsdom runs use the real drawing host and sheet controls, React testing-library events, a neutral viewport/shot fixture, and a controlled renderer port. They cover cancellation and failure through settled Zoom Out and Fit changes, continued visibility of the bounded preview, a late settlement, and the exact bounded/full/full request sequence. The status and SVG suites passed 16/16 in `20261230T064018775Z-89840-tlhx55`. The real component and regression test also passed scoped strict TypeScript in `20261230T064018673Z-89830-bhowow`.

An intervening missing analytic section import prevented test collection. The section owner reconnected the import to its existing cylinder implementation and reran 9/9 cylinder and 13/13 drawing section checks, including the coarse cylinder SVG case. See `📓️drawing-cylinder-section.md`.

The installed Pages proof remains receipt `44f51827c0fa402ede5baa99e4e4b5fbbfe20c8a4ff7be0e6afd4b970f2e3b1d`. All three HTTP entrypoints matched their local bytes in `20261230T063929803Z-77839-fnc1n0`. The local preview fix needs the next candidate build before browser acceptance or Pages promotion.

## Malformed drawing scenes

A numeric background crashed the mounted preview in `opaqueSheetColor` in red run `20261230T064317220Z-33513-qxipp4`. The top-level export schema now declares the optional background as a string, distinct from the nested drawing background toggle. The browser prepares each incoming shot once through the same export request validation used by asset delivery before the view can consume its geometry. Invalid JSON, width, resolution and background show the localized failure state before creating sheet controls or fetching assets. A later valid scene mounts normally. Ajv independently validates the neutral request examples.

Managed status, SVG export, shared request and mounted sheet tests passed 25/25 in `20261230T064445037Z-54924-gpnz4b`. The scoped strict TypeScript check passed in `20261230T064351275Z-41797-7w35yg`. The simultaneous sheet gesture repair and its focused result are in `📓️drawing-sheet-gesture-cancel.md`.
