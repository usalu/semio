# Browser Acceptance Preflight, 2026-12-15

The current held GIS2D source snapshot is `f712226df52a0176b0e70b61feb7c574e39206725b4b29217f56bb4f61b3e04c`. Its `.snapshot.json` identifies the original workspace, all 64 digest characters and selection, and the captured playground birth schema admits both GIS2D and GIS3D retained requests. This proves admission eligibility only. The running GIS2D has not announced a serving origin; its editor is still compiling. Keep its source hold and server alive until capture and suite complete.

Use the actual announced loopback origin, normalized to `http://127.0.0.1:<port>/`, for the following commands. The placeholders below must be replaced with that observed URL. The two GIS2D commands can use the existing server; do not start a second supervisor just to run them.

```sh
SEMIO_GIS_CAPTURE_BASE_URL='http://127.0.0.1:<gis2d-port>/' SEMIO_GIS_CAPTURE_MODE=retained repo tools exec node -- .🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GIS-PLUGIN-END-TO-END/capture-gis2d-standalone.mjs
SEMIO_GIS_ACCEPTANCE_BASE_URL='http://127.0.0.1:<gis2d-port>/' repo tools exec node -- .🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GIS-PLUGIN-END-TO-END/browser-acceptance.mjs gis2d
```

The first requires a real tile response, settled visible canvas and painted-frame check; it writes the retained PNG in the ticket generated folder. The second runs the Desktop Chrome edit and modes suite. Preserve each exact command, exit result, serving announcement, source digest, and the managed component and renderer publication receipts as evidence. The direct commands do not themselves supervise the server; verify that its owned process remains alive for both tests.

For the signed main-product path use the current supervisor's private retained Hub option:

```sh
repo capacity run --memory=3072 --jobs=1 -- repo tools exec --light bun -- .🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GIS-PLUGIN-END-TO-END/supervisor.mjs --retained-hub
```

It creates and verifies a private Hub broker link, starts the s playground with the link's exact source digest, checks that the local session is offered, and runs shell-first, shell-archives and shell-index. Signed acceptance is established only by the final signed acceptance marker and successful exit. The archive stage explicitly includes Map and Terrain import. Plain invocation and `--source-cut=gis` are ordinary shell routes and do not select signed archive acceptance. An existing complete 64-character Hub digest may be used as `--retained-hub=<digest>` only if its retained source authority remains available. The GIS2D server is not the s shell or its Hub; normal signed Hub build and broker session are independently required.

For normal live GIS3D acceptance, the supervisor launches its own GIS3D server and supplies its observed origin to all five cases. Deep adds strokes, contours and long archive:

```sh
repo capacity run --memory=3072 --jobs=1 -- repo tools exec --light bun -- .🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GIS-PLUGIN-END-TO-END/supervisor.mjs --standalone-gis3d=deep
```

The live supervisor route does not pin the GIS2D snapshot. The captured schema also permits a separate retained GIS3D request on the current digest:

```sh
repo ./📜️script.ts dev playground gis3d react prototype --source-cut=f712226df52a0176b0e70b61feb7c574e39206725b4b29217f56bb4f61b3e04c
SEMIO_GIS_ACCEPTANCE_BASE_URL='http://127.0.0.1:<gis3d-port>/' repo tools exec node -- .🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GIS-PLUGIN-END-TO-END/browser-acceptance.mjs gis3d
SEMIO_GIS_ACCEPTANCE_BASE_URL='http://127.0.0.1:<gis3d-port>/' repo tools exec node -- .🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GIS-PLUGIN-END-TO-END/browser-acceptance.mjs gis3d-deep
```

Launch the retained GIS3D request under normal capacity admission, retain its cut and observe its own readiness before using its announced port. GIS2D's origin cannot serve GIS3D. A shared cut and compatible renderer bytes do not prove a GIS3D activation or cut-qualified GIS and Stdio publications: let the managed owner verify and reuse its own artifacts or build missing ones. The older retained GIS3D investigation specifically found that ordinary staging receipts cannot be copied into a cut-qualified publication. Observe the actual managed build/activation receipts and source-cut digest. The standalone supervisor cannot bind a GIS3D digest, and the direct suite does not monitor its server lifetime, so retain that process through both suites.

No server, build or browser was started by this preflight. Existing fixture and routing passes are not live browser evidence.
