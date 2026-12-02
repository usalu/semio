# GIS Browser Acceptance Plan

The root router accepts graph-free React prototype launches. The generated registry maps these variants and ports:

- GIS map: `repo ./📜️script.ts dev playground gis2d react prototype`, port 6040.
- GIS terrain: `repo ./📜️script.ts dev playground gis3d react prototype`, port 6083.
- Full s shell: `repo ./📜️script.ts dev playground s react prototype`, port 6070.

Prioritize the full s shell first: the Running GIS goal requires GIS to load in s and expose its artifacts. Launch after the Stdio core artifact and matching descriptor are validated. Run one launcher at a time; stop its server before launching another. A listening port and HTTP success precede each browser suite. Report any additional s-shell boot closure builds.

From the repository root, execute `repo tools exec node -- .🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GIS-PLUGIN-END-TO-END/browser-acceptance.mjs <gis2d|gis3d|shell>`. Set `GIS_CHROMIUM_CHANNEL=chrome` when a bundled Chromium is unavailable. Each case prints start, finish, and status; a failing case makes the stage fail.

- GIS2D reuses the Desktop Chrome device test for rendered map frames, middle-button pan, wheel zoom, keyboard behavior, edits, basemap modes and page errors.
- GIS3D reuses terrain browser and exchange tests plus maximum-grid, nodata and fill-missing raster round trips. These cover features, role switch, brush, edit history, archive, overlays and import/export.
- The s shell suite creates a disposable space and GIS Terrain artifact, performs Terrain editor/viewer and history checks, creates and opens a Map editor, and removes its created space.

No acceptance claim is made until each selected suite completes. The runner routes terrain screenshots, archive output and browser profiles to this ticket’s `🗑️generated` directory.

Preparation verification: Node parsed the runner and three changed terrain scripts successfully. The three reused scripts now accept `SEMIO_GIS_ACCEPTANCE_OUTPUT_DIR`; the runner sets it to this ticket’s generated directory and defaults the map test to the Chrome channel. This is static verification only. The Stdio descriptor build is still a prerequisite.

## Space Index

Run the same wrapper with `shell-index` after the normal shell responds. It creates a private Space through Home, visits its Index, and uses the Create Artifact dialog for both Terrain and 2D Map. The existing Studio mode still covers catalogue drag and workflow activation. Both scripts passed Node syntax checks, and the new mode rejects an existing Space URL before contacting the server. Live browser verification remains pending.

## Map Viewer

Both normal shell routes now switch the opened Map document from Editor to Viewer, wait for the viewer canvas, and require the same document ID. The harness passed Node syntax checking. The canonical GIS descriptor contains one Map Viewer app with ID `s.gis.gismap@1/*#viewer`, and the complete generated playground projection exposes the matching Viewer route. A live role switch remains to be verified.
