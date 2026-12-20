# GIS3D Admission on 2026-12-20

The checkout volume reported 29,896,118,272 bytes free, above the previously observed local reserve. Fleet host status reported 12 free hosts, though this alone does not establish task readiness. The MCP remote-cache status call failed because its wrapper passed an unsupported `--json` option.

`repo dev playground gis3d react prototype --source-cut` failed with `Unknown command dev`. The authored help directs the browser launcher through `repo ./📜️script.ts dev playground gis3d react prototype --source-cut`. With the previously used isolated case-sensitive machine state directory, that command started and entered the generated prerequisite stage. Its 1,792 MB capacity request is waiting behind earlier reservations; no browser endpoint or GIS3D acceptance verdict has been obtained.

The Terrain editor history-edits TypeScript suite passed locally: two tests and eleven assertions. An explicit fleet request for the Rust editor source was declined before execution because no ready worker had its 3,072 MB requirement. A later fleet request for the TypeScript history test with `--memory=768` was also declined with a 3,072 MB requirement; it produced no test verdict. An elevation test request was interrupted before a result after the coordinator confirmed it had already been verified. The GIS3D generated stage remained queued beyond 240 seconds behind capacity reservations, without compilation or browser readiness.

The managed GIS3D request remained queued beyond 690 seconds. Its 1,792 MB generated-stage request followed an 8,192 MB Cargo reservation and other requests; one sample reported negative spare memory. No component compilation, server, or browser verdict resulted at that checkpoint.

The same launch remained active beyond 1,530 seconds. The managed capacity queue repeatedly admitted higher-priority requests and reported insufficient memory for GIS3D; at 1,520 seconds it was 1,673 MB short. No restart, generated-stage execution, component build, server, or browser verdict occurred by that checkpoint.

## Launch Result and Acceptance Readiness

The same GIS3D launch acquired the 1,792 MB generated-stage grant after 1,591 seconds, but exited 1 in dependency provisioning. The dependencies cache image requires 27,890 MiB and the host volume had 24,515 MiB; the owner reported nothing was created (reference `296c9f7f`). No cut, server, or browser verdict resulted.

The existing `supervisor.mjs --standalone-gis3d` owns the integrated acceptance route: it starts the managed source-cut GIS3D launcher, requires its announced loopback origin, and runs `browser-acceptance.mjs` stages `gis3d` and `gis3d-deep` against that origin. The first runs smoke, exchange and three maximum-grid variants; the second runs stroke, contour and long archive cases. The supervisor requires a live capacity grant, records its own and child logs in this ticket’s generated directory, and declares success only when both stages pass. The independent current launcher attempt was not started by this supervisor, so it would not automatically run these acceptance stages.

The browser acceptance owner sets the output directory to this ticket’s `🗑️generated`, defaults to Chrome and records start/finish events for each case. The smoke case captures `terrain-s-dev-<port>.png` and `terrain-viewer-s-dev-<port>.png`; the failure-hold owner can record `gis3d-failure-hold.json`. Optional archive capture writes `mounted-terrain.semio-archive` only when explicitly selected. Preserve the supervisor and child logs plus these captures for the live assessment, and remove tool-generated output when finishing the ticket.

A read-only check from the actual Terrain smoke script location resolved both `playwright` and `pngjs` through the current installed JavaScript dependency generation. System Google Chrome exists and is executable at the standard macOS location; the scripts request its Chrome channel and SwiftShader. These checks do not prove browser launch, WebGPU, or acceptance. The managed workspace dependency ensure itself failed the disk admission described above.

## Default Registered State Retry

The coordinator observed the default registered dependencies partition mounted (25.05/32 GiB), a materially different admission condition from the isolated state override that attempted image creation. The normal fresh-cut GIS3D command was restarted with `SEMIO_LANGUAGE=en` and without `SEMIO_MACHINE_STATE_DIRECTORY`; no caches were manually mounted, recreated or deleted. Its generated stage initially queued for a 1,792 MB grant with two requests ahead and 32 MB spare.

After 2,988 seconds the default-state generated stage was admitted. The workspace dev command proceeded to source admission and bootstrap without the isolated dependency image refusal, and verified wasm-pack 0.15.0, wasm-bindgen 0.2.129 and both WebAssembly targets. It entered the catalog stage, whose 1,792 MB grant is waiting behind other work. No GIS3D origin or browser result is established.
