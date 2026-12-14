# Surface Named Target Refresh

The Surface WASM named target is @semio-tech/framework-surface-rs:wasm. A Semio dry run with --exclude-dependencies failed after 57 seconds before task execution: the graph service restarted three times and its launchd log reported exact managed workspace Source binding required.

The source-snapshot door documents that --source=snapshot executes graph and task on an immutable source snapshot and publishes declared outputs after success. Snapshot reuse requires a task-and-roots record and matching leased digest; a bounded search found no matching empty-roots task record. The WASM provider stages through the generic owner-hash products slot, and the snapshot checkout maps its cache to the original workspace. Launchd off disables the launchd service route.

One fresh named snapshot build was started with launchd off. It is waiting for its initial scheduler grant; no target or graph preflight has run yet. Its complete log is in the ticket generated folder while the task is active.

The Semio task is cache enabled. Its scheduler can restore a local or remote action entry instead of executing the producer, and the declared target output is only .🧾️store/wasm.json. A restored result alone therefore does not prove that the generic WASM product was refreshed. If executed, the producer tests the captured Surface package before managed publication. Inspect executed versus restored and artifact identity and behavior after completion.

Vite resolves the declared package to a fixed generic slot, but its config sets watch to null. The loaded browser module also retains its instance; automatic adoption by an existing page is not established. A managed owner restart and a fresh browser page are the defensible acceptance path.

The snapshot run was admitted after about 55 minutes and captured digest sha256:7ee0bb535f06f2ec5e43ede03a40d481b96d46f47d28309dddf29b78577c60e3. After 63 seconds of graph host connection without a visible phase change, the owned run was canceled as agreed and exited 130; its 2,343 MiB grant was released. The direct host log later showed it had been promoting several implementation slices before beginning source serving, so a deadlock was not established. The detached host remained initializing. The exact-task record names repo-3 and permits an eligibility-checked --snapshot=last retry.

Direct host diagnosis: the nested repo service process has no Cargo, Nx or other worker child; it held shared native fixed-image leases on the tools and lease stores and had no registered lease waiter. Its CPU rose only 1.6 seconds over 83 elapsed seconds in one sample, and no service descriptor appeared after nine minutes. The normal run planner consults the host before backend dispatch, including Bazel. The graph reuse environment is internal to a validated pinned-graph handoff; an alternate machine state changes service identity and cache/lease roots, so neither is established as a safe ordinary-product publication route.

The ordinary playground route offers --fresh-lane for its component host pass, but its renderer engine producer is invoked only when the generic marker or declared files are absent. The playground engine producer likewise runs only for absent bindings. No documented force flag was found for a complete but stale generic Surface package.

Existing reusable native primitives include cargoProvenanceSourceV1, cargoLiveRecordSourcesV1, orderedCargoProvenanceRowsV1 and cargoComponentInvocationInputsV1. The plugin component source reader already checks canonical repository-relative rows bound to a receipt, with TypeScript and Python fixture tests, but it is plugin-domain coupled. WASM RetainedCargoSourcesV1.prove currently exports only an aggregate absolute-path digest, count and deferred rows; the admitted path/digest map is private. A safe shared design must expose normalized proof-bound rows and invocation/discovery probes without re-resolving a duplicate package graph, then bind and check them under the WASM artifact publication lease. This spans the native retained provenance contract, WASM publication schema and playground reader.

Direct status correction: PID 17799 exposes a responsive host at tag abd548afcc3f with implementation 00bed33feb58. Its status reports reload failed: no service answers on successor 0d0e070d14c1. The canceled invocation waited for a different launcher tag, 79e06fbc3051, so that older host response does not establish a ready service for the requested implementation. No producer retry was submitted.

## Playground fresh lane scope

The playground usage text names `--fresh-lane` without promising a complete rebuild. The component-pass policy explicitly selects only the playground host for a fresh pass; remaining missing components are separate non-fresh passes. The React renderer package check receives no fresh-lane parameter. Native playground follows the same host-only selection. Therefore this option does not establish a full playground dependency rebuild contract and should not be repurposed to force Surface production. The supported named producer remains the requested refresh route.

## Bazel fallback assessment

The Surface project declares one `repo:script` wasm command and a receipt-only declared output. Bazel task execution issues store custody and handles declared-output snapshots, but the inspected adapter does not establish a lower outer named-run admission minimum or prove ordinary browser-product publication on receipt restoration. Bazel adds server and worker planning. No duplicate producer was launched.

## Successful refresh

After the launchd executable refresh, the original last-snapshot request was admitted but refused its retired lane. A fresh snapshot retry captured `sha256:7ee0bb535f06f2ec5e43ede03a40d481b96d46f47d28309dddf29b78577c60e3`; normal graph connection and planning succeeded. The skip-cache owner compiled and republished the generic prototype Surface slot. The task exited 0 and confirmed all 185,559 source files unchanged on the live tree. The published WASM SHA-256 is `d3af8281c554d62a65e4968882d100081a545502d24ae18e4b810327640330be`, replacing `8f0e2339a91d066aaf3b52eb5a5cab83129158f1088dc364d898bce5c7462857`. Its captured browser package passed six tests and 782 assertions, including the fractional rectangular grid and Three.js pick oracle. Full log is in ticket generated. A fresh GIS3D owner is required to exercise the updated package in a browser.

## Fresh GIS3D Vite package trace

The owner at `http://127.0.0.1:62244` logs a shared lease on ordinary Surface slot `c31d3002bfa916304f57c297`. The served transformation of `🧑‍💻dev/🪝️host-ports/🕸️wasm-bindings/🟦️.ts` resolves its `surface` dynamic import to that slot’s `framework_surface.js`. The served wrapper resolves its wasm URL to that same slot’s `framework_surface_bg.wasm`. A read-only HTTP GET returned status 200, `application/wasm`, 11,237,501 bytes and SHA-256 `d3af8281c554d62a65e4968882d100081a545502d24ae18e4b810327640330be`, identical to the validated producer output. This establishes current Vite binding and served content, not a historical network capture of the earlier browser. The browser log records raster import/export and undo/redo passing before a later timeout. No old-byte packaging defect was found.
