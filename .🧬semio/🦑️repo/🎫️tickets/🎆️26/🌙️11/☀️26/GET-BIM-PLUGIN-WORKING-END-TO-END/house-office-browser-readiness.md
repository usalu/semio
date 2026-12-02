# Family House And Office Browser Readiness

`bim-browser-smoke.ts` supports both `house` and `office` on the normal staged BIM React shell. Each invocation verifies the selected example name; editor Plan, World, Section and Schedule; indexed World meshes and instances; a UI-triggered IFC4 STEP download with the expected filename and wall/slab/floor counts; the served plugin files and descriptor; then Viewer World and Plan canvases with no captured page, console, request or HTTP errors. House additionally requires observed positive segmented-scene progress in editor and viewer. The optional camera assertion is limited to traced Demo editing. These source-level checks are preparation, not a passed browser run. No Office browser result was found in the ticket at this review.

For success-oriented checks, keep `BIM_SMOKE_ACTOR_RING=0` and `BIM_SMOKE_REPLAY=0`: replay is diagnostic, keeps bounded payloads and is not required by the IFC or Viewer assertions. `BIM_SMOKE_TRACE=1` keeps lightweight failure diagnostics without the replay hook. Run House and Office sequentially, each through its own capacity admission, after the Demo run and only once the server is ready. `BIM_SMOKE_COMPONENT_SHA256` must be the full **wasmSha256 from the served receipt**, not source digest `4162a99db9f1`. Port 6306 refused connections at this review; no receipt SHA was available yet. The already-running strict publication and Demo run are not disturbed.

From the workspace root, replace `REPLACE_WITH_VERIFIED_WASM_SHA256` with the verified full receipt value. Each command is separate and requires the previous one to have finished:

```sh
BIM_SMOKE_URL=http://127.0.0.1:6306 BIM_SMOKE_EXAMPLE=house BIM_SMOKE_TRACE=1 BIM_SMOKE_ACTOR_RING=0 BIM_SMOKE_REPLAY=0 BIM_SMOKE_COMPONENT_SHA256=REPLACE_WITH_VERIFIED_WASM_SHA256 repo capacity run --memory=3072 --cpu=1 -- repo tools exec --light bun -- .🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️26/GET-BIM-PLUGIN-WORKING-END-TO-END/bim-browser-smoke.ts
BIM_SMOKE_URL=http://127.0.0.1:6306 BIM_SMOKE_EXAMPLE=office BIM_SMOKE_TRACE=1 BIM_SMOKE_ACTOR_RING=0 BIM_SMOKE_REPLAY=0 BIM_SMOKE_COMPONENT_SHA256=REPLACE_WITH_VERIFIED_WASM_SHA256 repo capacity run --memory=3072 --cpu=1 -- repo tools exec --light bun -- .🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️26/GET-BIM-PLUGIN-WORKING-END-TO-END/bim-browser-smoke.ts
```

Independently parse each actual download with the existing IfcOpenShell oracle, after its corresponding browser run succeeds. The existing pinned interpreter route is:

```sh
repo tools exec uv -- run --no-project --python 3.12 --with ifcopenshell==0.8.4.post1 python .🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️26/GET-BIM-PLUGIN-WORKING-END-TO-END/bim-ifc-oracle.py .🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️26/GET-BIM-PLUGIN-WORKING-END-TO-END/🗑️generated/Family-House.ifc house
repo tools exec uv -- run --no-project --python 3.12 --with ifcopenshell==0.8.4.post1 python .🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️26/GET-BIM-PLUGIN-WORKING-END-TO-END/bim-ifc-oracle.py .🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️26/GET-BIM-PLUGIN-WORKING-END-TO-END/🗑️generated/Office-Building.ifc office
```

IfcOpenShell checks semantic project name, IFC4, and entity counts independently from the smoke’s text checks. A static read-only verification confirmed all named smoke branches and the receipt pin remain present. The oracle dependency is not installed in the current repository tool Python; the pinned `uv` route may need cached package installation. No browser, component build, publication, or oracle was started for this review.

The smoke now also asserts the requested example name in the Viewer and rereads the component receipt after Viewer rendering. Both accesses use the same pinned digest as the initial receipt. The updated ticket TypeScript parses successfully; the fresh browser run remains pending.
