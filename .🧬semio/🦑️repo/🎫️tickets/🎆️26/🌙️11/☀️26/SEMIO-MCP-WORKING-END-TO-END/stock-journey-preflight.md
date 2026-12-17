# Stock Command Journey Preflight

The current direct-tool argument shapes match the journey’s create, open, describe, prepare and invoke calls. `semio://capability` is the current catalog resource and `semio://capability/{id}` is the current template; the census uses the resource and checks the published SDK surface separately. The Note `setGridVisible` action is an authored artifact-lane command, and BIM `createEntity` is targeted with the existing workset fixture.

The harness previously accepted `artifact_create` without checking its terminal status or publisher, and did not verify the opened session’s plugin/app. It now requires `SUCCEEDED`, matching artifact/kind, job ID, exact plugin/app in both create and open, an exact described capability owner and a nonempty prepared handle. A cancelled create or wrong owner fails immediately. Result records explicitly say `modelProvenance: unreported`: the SDK binding identifies the selected publisher, but no model bytes or source receipt are claimed. Existing historical results are not changed.

The seven journey tests and current SDK surface test pass, including the new language-neutral failure fixture and independent SQLite oracle. No live run or build was started. Once the configured publication is ready, the first authentic stock replay is:

```sh
SEMIO_CENSUS_READY_TIMEOUT_MS=1800000 repo tools exec --light node -- .🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️26/SEMIO-MCP-WORKING-END-TO-END/capability-census.mjs --require-serving-publication --journey=note-grid
```

This uses `.mcp.json`, a fresh ticket-generated folder and the actual SDK. It requires the serving executable receipt; it does not claim model source provenance. The BIM journey can be added separately with `--journey=bim-workset` after the Note run.
