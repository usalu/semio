# Current GIS Source Functional Checks

The live Map inference preview independently failed the existing Python rational-geometry oracle on portrait bounds because each axis was scaled independently. The projection now uses a shared centered scale; point bounds expose a point marker, and the React presentation draws it as a circle. The existing language-neutral preview fixture tests portrait, landscape, degenerate and invalid bounds against Python. The React test checks the point is visible and compares near-square geometry with floating-point tolerance.

Lightweight current-source results:

- Map preview geometry and Terrain elevation/history: 7 Bun tests passed, including Ajv validation and actual SQLite round trips, row budget, missing ordinals and signed extrema.
- Map and Terrain document contracts: 3 Bun tests passed; the independent oracles compared 36 Map and 6 Terrain snapshots, 18 and 3 committed diffs, owner/child rejection vectors and JSON Patch.
- Map inference panel: 3 Vitest/jsdom tests passed, including point rendering, localized labels and approval/cancellation controls. The focused config is `gis-preview-vitest.config.ts`.
- `gis-oracles.ts`: 16 Map tile cases, 35 inference client cases, proposal and window ownership/configuration and native/MCP service composition checks passed.

No native or component product was compiled or executed, no current component receipt was assumed, and these checks do not prove the mounted lifecycle or end-to-end GIS acceptance.
