# BIM Browser Smoke Gate

`bim-browser-smoke.ts` connects to the normal BIM React server (default `http://127.0.0.1:6302`, override with `BIM_SMOKE_URL`) and uses the repository browser launcher. It requires the editor role, a canvas, a UI IFC4 download, the house filename and counts, four guest delivery responses, and no browser page errors, console errors, failed requests or HTTP errors. It then opens the same example with the viewer role and checks for its canvas. It writes the export under `🗑️generated`. `bim-ifc-oracle.py` independently opens the export through IfcOpenShell and checks the IFC schema and semantic entity counts.

From the repository root, with the normal dev server running:

```sh
repo tools exec bun -- '.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️26/GET-BIM-PLUGIN-WORKING-END-TO-END/bim-browser-smoke.ts'
repo tools exec uv -- run --no-project --python 3.12 --with 'ifcopenshell==0.8.4.post1' python '.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️26/GET-BIM-PLUGIN-WORKING-END-TO-END/bim-ifc-oracle.py'
```

Both commands must pass. The expected house counts and query originate from the earlier diagnostic harness and are not yet verified against the normal server. The response paths and UI selectors also need validation against an actual completed run. Editing, persistence and individual windows are outside the ticket-local smoke runner's coverage.

## Execution on 2026-11-30

- Managed Chromium launched through the repository helper. Navigation failed with `ERR_CONNECTION_REFUSED` because the normal server had not opened port 6302 while its component synchronization was still running. No editor, guest, export, or actual house-model assertion passed.
- IfcOpenShell 0.8.4.post1 installed through the repository tool runner. The oracle passed on an independently generated synthetic IFC4 with 30 walls, 15 slabs and 4 floor slabs; it rejected a second fixture containing 29 walls. This validates the checker, not the BIM export.
- Viewer, windows, persistence and independent parsing of the actual download remain blocked pending the normal server and a successful export.
