# Current WGPU Browser Execution Blockers

2026-12-04. The parent-owned activation `repo run @semio-tech/framework-os-dev:activate-layout-wgpu-prototype --output=stream` exited 1 before reaching the target; the parent reported a frozen-origin export mismatch. Independent attempts to run `repo show project @semio-tech/framework-os-dev` and `repo tools exec bun -- --version` retried a missing `native-orchestration/📥️invocation/🧊️frozen-origin/🟨️.mjs` import. Both were canceled after confirming the repeated failure.

The declared runtime directory `.cache/b/p/m/browser/prototype/runtime/wgpu/layout` is absent and no process listens on port 6179. With the authorized direct local fallback, the pinned managed Bun 1.4.2 ran the WGPU server entry with the declared composition, layout, prototype and port 6179; it exited 1 on the same missing frozen-origin module. The retained full browser journey run directly with that Bun exited 1 immediately because `playwright` cannot be resolved. The workspace node_modules currently contains workspace links but no Playwright package.

No server, browser, product event, export, contrast or archive restoration was observed. Source checks are not runtime acceptance. Rerun the declared activation and serve targets after repository infrastructure and dependency provisioning recover, then run the full retained browser journey without `--light` and inspect all required witnesses.

## Retried Activation

The missing frozen-origin source subsequently appeared through concurrent work. Canonical activation session 81700 progressed through script load and graph planning, then exited 1 because bootstrap/📦️parsers/node_modules/typescript is absent (pinned version 5.9.3). The parent started dependency provisioning separately. No activation target or browser journey completed in this retry.

## Isolated Browser Provisioning

Installed the lockfile-resolved Playwright 1.64.1, sharp 0.34.5, pdfjs-dist 5.7.284, jsdom 24.1.3, colord 2.10.0 and TypeScript 5.9.3 under ticket-generated browser-deps using pinned Bun 1.4.2. Playwright's Chromium 1248 and headless shell installation exited 0 into that same generated area. The retained journey with NODE_PATH and PLAYWRIGHT_BROWSERS_PATH pointed there successfully launched Chromium, then failed at real navigation with ERR_CONNECTION_REFUSED to 127.0.0.1:6179. This proves browser launch only, not application behavior. The generated area must be removed at ticket cleanup.

## Catalog Producer

Graph inference discovers playground definitions from component Cargo manifests. The WGPU prepare target depends on `@semio-tech/plugin-registry:session-layout`; publication tests assert session targets depend on `@semio-tech/s-dev-composition:generate`. That target invokes the catalog publication generator and declares the generated catalog directory as output. The explicit producer fallback is `repo run @semio-tech/s-dev-composition:generate --output=stream`; do not launch a duplicate while activation owns the dependency graph. Activation retry 40410 passed compiler loading and remains in graph inventory at this writing; it has not yet reached target execution.

## Existing Product Search

No matching WGPU, renderer or layout wasm or playground catalog was found under `.cache/b`; no wasm or playground catalog appeared under the user Semio runtime cache. The direct OS dev script owns `prepare layout wgpu prototype` and `activate layout wgpu prototype`, but the inferred graph declares session catalog, web support, fonts, renderer wasm, three boot workers and selected plugin components as prerequisites. An isolated direct activation cannot supply these missing products. No ready product or sound shortcut was identified.

## Active Graph Capacity Hold

Activation 40410 progressed to 750 of 830 admitted owner checks, 216684 source observations and 351040 verified memo rows (141 memoized, 609 discovered, zero restored owner checkpoints). It then repeatedly waited for approximately 2.6 GB of host capacity; the service reported an alive retained plan and no worker progress for over 7 minutes. Host status identified old graph service pid 16846 holding this plan and newer idle service pid 36222. The scheduler separately reported 3 active cargo runs and 1536 MB reserved. There is no target execution outcome.

The selected owner loader saves checkpoints and installs an abort listener to flush them; recovery verifies observed rows. This permits partial reuse after cancellation but does not guarantee checkpoint publication or reuse after source/implementation drift. No documented bounded lower-memory graph option was found. `--parallel` limits tasks rather than graph memory, while `--exclude-dependencies` omits necessary producers.

At 509 seconds without worker progress, the parent requested cancellation for the native test. Session 40410 received SIGINT and exited 130 with `Cancelled (SIGINT); leases released.` Subsequent host status showed only the newer service, zero workspaces and zero running/waiting; the previous plan holder was no longer listed. Scheduler showed no graph grant. Checkpoint reuse has not been verified. After native admission, retry `SEMIO_PLUGIN_CATALOG='✏️s/🧑‍💻dev/🧩️catalog/🤖️generated' repo run @semio-tech/framework-os-dev:activate-layout-wgpu-prototype --output=stream`.

## Browser GPU Probe

Pinned Playwright Chromium with the journey's exact launch arguments navigated to an ephemeral loopback page and successfully created a WebGPU adapter and device. The result was secure context true, `navigator.gpu` present, vendor `apple`, architecture `metal-3`, and `isFallbackAdapter:false`. This proves local browser GPU availability only; it is not product rendering or journey acceptance. The probe script resides under generated and is disposable.

## Dependency Repair And Retry

Activation 81831 exited 75 because graph discovery could not resolve `@semio-tech/trinity-jack/source`; the source export and consumer declaration were valid but the `✏️s` workspace binding was absent. `repo dependencies sync --scope '✏️s'` session 28201 completed exit 0. Pinned Bun resolved that exact import from the test directory to the declared source. `repo dependencies ensure` session 58216 also exited 0, although other scopes remained absent. Activation 49221 is running against the repaired binding.

## Nx Activation Failure

Activation 49221 sealed the graph and ran 8 prerequisite tasks; actor typegen passed its one test. Nx reported three failures: `@semio-tech/framework-os-shell-rs:typegen:prototype` and `semio-framework-canvas-font-assets:build:prototype` each refused `Original Cargo network grant belongs to another workspace`; `@semio-tech/os-plugin-native-transpile-rs:build:prototype` refused `Actual native transpile workspace required` in its script at `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🏗️materialization/🦀️native-transpile/📜️script.ts:17`. The logged native command used `/Users/ueli/.l/3f08/s/repo-2/` script paths. Nx additionally diagnosed renderer boot's `@semio-tech/framework` externalDependency as an internal dependency. Catalog, renderer wasm, boot workers and activation were among 23 skipped tasks. Nx's inner run returned 1; the enclosing repo process continues post-failure graph work at this writing.

The Semio backend is registered by the neutral CLI. Its backend at `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔧️tools/🐙️semio/🔌️backend/🟦️.ts:83` plans with the original invocation, issues task environment using `context.root`, and invokes `semioLocalExecutorV1(root, ...)`. That executor resolves each task cwd under its workspace and spawns there. This is source evidence for a legitimate local-custody alternative to the Nx alias; it is not proof of actual successful execution. Bazel's documented generated workspace does not establish that it avoids this failure. No additional backend run has been started.

The enclosing Nx parent 49221 was canceled after its inner run failed, to release capacity for a targeted Semio proof. It reported leases released and exited 130 after the 10-second SIGINT fallback; it also reported 626 snapshot files changed. Targeted `repo --tool=semio run @semio-tech/framework-os-shell-rs:typegen --output=stream` session 19654 exited 1 before task execution: owner inference refused `invalid build.closure.provider-generated-import` for port `artifact-package`, target `@semio-tech/ui-rs:generate`, with manifest mutation-input-schema and host-effects-choices-and-fault-notices among importers. The host log identifies reference 87f240ab and says the failure reproduced on unchanged inputs; 259 snapshot files changed during the overall run. It did not reach native custody validation or compile. Semio's successful execution remains unproved.

## Semio Provider Closure

The `artifact-package` provider is `🏃️process/🧩️artifact-package/🔌️provider/🟦️.ts` under the repository library. Its transitive source closure reaches `🧰️framework/🔨️modules/🛂️manifest/📥️mutation-input-schema/🟦️.ts:2` and `🔁️host-effects-choices-and-fault-notices/🟦️.ts:4`, both of which import `../🤖️generated/🎚️ui-axes/🟦️.ts`. Four further manifest files also import that generated module, including type-only imports. Its producer is `@semio-tech/ui-rs:generate`, derived from the canonical UI axes JSON. `🧭️script-inputs/🟨️.mjs:1284` intentionally rejects generated inputs in provider closures because users of the shared provider cannot name the producer dependency. The existing provider-closure tests assert that refusal. A correct fix requires separating the generic build provider from this application manifest closure, or redesigning schema-first axes ownership; declaring an extra task edge or suppressing validation would not resolve the contract. No source was changed in this diagnostic.

## Supported Live Snapshot Mode

`SEMIO_SOURCE_SNAPSHOT_MODE=off` is a supported repo mode: `🏗️build/📸️snapshot/🟦️.ts:64` documents live operation and `📸️snapshot/🧊️frozen/🧪️tests/🟦️.ts:47` tests refusal of snapshot mode for that value. `📸️snapshot/📌️read/🟦️.ts:33` specifies that an unbound graph read uses the original workspace as sourceRoot. This offers a legitimate route that should avoid embedding the snapshot `repo-2` paths in inferred commands, but real native execution has not validated it. The separate selected Rust Native snapshot facility applies only when its task inventory qualifies; aggregate tasks of other kinds fall back to the original path. No live-mode build was launched during this source review.

Live Nx activation 73009 (`SEMIO_SOURCE_SNAPSHOT_MODE=off`) exited 1 before tasks. Graph refused `@semio-tech/framework-os-dev` with `build.closure.provider-generated-import`, this time port `cargo-command`, target `@semio-tech/ui-rs:generate`, and manifest mutation-input-schema among importers (reference 9cc86801). The run skipped snapshot capture, confirming the documented live route, but did not reach native workspace checks. Shared provider closure repair is required before this route can establish custody behavior.

## Manifest Axes Runtime Closure Repair

The independent literal-import walk exposed an extension-package provider path via plugin packaging, component-stage, descriptor-pair, app-channel request-sequence, framework barrel and mutation-input-schema. The manifest localized-label leaf already reads canonical UI axes JSON. It now exports those arrays and membership guards; mutation-input-schema, host-effects and manifest root import runtime values from the leaf while retaining generated type imports. Updated the bootstrap axes docstring without changing its behavior.

Retained `manifest-axes-closure-check.mjs` uses esbuild metafiles against the three actual entry points and checks JSON-driven runtime IDs/guards. It first failed because the canonical axes JSON was absent from the mutation-input closure, then passed after the repair with no generated axes module in these bundles. Normal managed Bun existing fault notice tests passed 5/5 (53 assertions) and mutation-input tests passed 95/95 (543 assertions, Ajv/jsonschema oracles). The `repo test-file` wrapper was canceled while waiting on unrelated edit health; a first direct managed invocation correctly refused an unprefixed operand, then the path-prefixed commands passed. Live Nx activation 93455 was started for actual provider-graph verification; no result yet.

## Live Activation After Axes Repair

Live Nx activation 93455 passed the real provider graph after two live-source inventory passes and launched prerequisites. The native transpiler, font assets and shell all passed their previous workspace-custody checks and reached Cargo. UI-contract typegen compiled and passed its single test, but exited 75 when `🧰️framework/Cargo.toml` changed length during post-test verification. Shell compilation failed with four E0117 orphan-rule errors: `🧰️framework/🔨️modules/🏗️mesh-engine/🦀️.rs:270` implements retirement for external `PolygonMeshSource`, and `🏗️mesh-engine/🚪️io/📝️text/🧬️fields/🦀️.rs:8` implements `DslField` for three external mesh-model enums at lines 18–20. Other independent transpiler and font tasks remain under compiler memory admission at this writing. WGPU activation and browser product behavior are still unproved.

After more than 480 seconds of held final compiler units and the confirmed shell/UI failures, the parent requested cancellation. Session 93455 exited 130 and reported SIGTERM/SIGINT cancellation with leases released. The next authorized retry is the same live activation with `--parallel=1` after mesh verification, to avoid competing large compiler units. Browser acceptance has not occurred.

## Serialized Activation Retry

After the mesh owner reported its focused locked Cargo check and fixture oracle passing, live activation was retried with `--parallel=1` in session 28198. The graph worker restored 67 checkpoints and reached 1,182 checks; it exceeded successive 1,787 MB and 3,895 MB reservations and requested a minimum 5,675 MB. At the latest observation it had waited 469 seconds for admission, with five active grants, three queued requests and 3,121 MB available above the floor. No prerequisite or browser result has yet been produced by this retry.

The worker was later admitted, reached 1,183 inventory checks with 1,107 restored checkpoints, completed owner reading and a second inventory, then observed a live path change and refreshed five owners. A further path change caused the graph worker to reopen its store and restart inventory; the same session remains active. No task result is claimed.

## Graph Reuse And Prerequisite Evidence

The repository README's graph policy section states that `current` applies to graph/show queries; task commands always use `fresh`. Task runtime sets `SEMIO_BUILD_REUSE_GRAPH` internally after binding its own graph artifact, so setting that variable by hand is not an established safe task shortcut. The build guide documents journal-vouched exact-request memo reuse, contingent on unchanged planned facts. Snapshot tests declare `run` digest mode even for `SEMIO_SOURCE_SNAPSHOT_MODE=on`; digest commands remain in the original process, but the earlier actual Nx run embedded a snapshot alias in child commands, so original custody cannot be assumed from digest mode alone.

`playground-targets/🟨️.mjs` declares activate → prepare. Prepare depends on `@semio-tech/plugin-registry:session-layout`, `@semio-tech/framework-plugin-web:support`, `semio-os-infinite:fonts`, renderer wasm and three renderer boot/worker generation targets, plus dynamically selected boot component targets. The session itself depends on the admitted catalog's generation target. The actual prior Nx output (`.cache/f/runs/20261204T035032501Z-13582-pq07jv/output.log`) says 33 prerequisites and records eleven started targets: assets build, UI generate, actor typegen, framework generate, UI contract generate, styling tokens generate, DSL schema index, framework schema generate, shell typegen, native transpile build and canvas font assets build. This is an observed partial launch order, not a complete topological graph; remaining targets were not started before cancellation. A split `--exclude-dependencies` execution would need the complete current graph and all transitive prerequisites in order.

The prior Nx project graph cache at `.cache/b/n/m/nx/graphs/1a4bbf52523edd8f76e7/2ac37c2ce2cc717749f2/project-graph.json` yields the following 34-node topological order by recursively traversing `dependsOn` from activation; all dependency edges in this closure are explicit strings. This is the earlier graph, not a guarantee of current source freshness. The count matches its 33 reported prerequisites plus activation:

1. `@semio-tech/assets:build`
2. `@semio-tech/framework-actor-rs:typegen`
3. `@semio-tech/framework-os-shell-rs:typegen`
4. `@semio-tech/framework-rs:generate`
5. `@semio-tech/ui-contract-rs:generate`
6. `@semio-tech/ui-rs:generate`
7. `@semio-tech/ui-styling-tokens:generate`
8. `@semio-tech/s-dev-composition:generate-stdio-format-claims`
9. `workspace:deps-wasm-opt`
10. `workspace:deps-trunk`
11. `workspace:deps-wasm`
12. `@semio-tech/framework-editor-rs:wasm`
13. `@semio-tech/dsl-derive-rs:generate-schema-index`
14. `@semio-tech/framework-os-node-graph-rs:wasm`
15. `@semio-tech/framework-surface-rs:wasm`
16. `@semio-tech/framework-os-dev:channel-version-descriptors-check`
17. `repo:generator-inputs`
18. `@semio-tech/s-dev-composition:generate`
19. `@semio-tech/plugin-registry:generate`
20. `@semio-tech/plugin-registry:session-layout`
21. `@semio-tech/framework-plugin-web:support`
22. `semio-framework-canvas-font-assets:build`
23. `semio-os-infinite:fonts`
24. `workspace:deps-browser-wasm`
25. `@semio-tech/framework-schema:generate`
26. `@semio-tech/framework-renderer-wgpu:wasm`
27. `@semio-tech/framework-renderer-wgpu:generate-browser-boot`
28. `@semio-tech/framework-renderer-wgpu:generate-frame-worker`
29. `@semio-tech/framework-renderer-wgpu:generate-renderer-boot`
30. `@semio-tech/os-plugin-describe-rs:build`
31. `@semio-tech/os-plugin-native-transpile-rs:build`
32. `semio-hub-layout-component:component`
33. `@semio-tech/framework-os-dev:prepare-layout-wgpu-prototype`
34. `@semio-tech/framework-os-dev:activate-layout-wgpu-prototype`

## Focused Prerequisite Retry

Following the repeated live graph drift, session 28198 was interrupted and exited 130 with leases released. Live selected shell typegen session 91542 reached real Cargo, passed the formerly failing mesh-engine unit, then remained over five minutes at managed unit-cache wrapper `semio_os_store_engine_replay` without a compiler child. A one-second process sample showed its main thread idle in `kevent64`; exact cause was not established. Session 91542 was canceled and released leases. Its managed output reported completed cached work, not a successful shell result.

The same task retried with supported `SEMIO_OFFLOAD=never`, `--exclude-dependencies --parallel=1`, session 33083, completed exit 0: Nx ran shell typegen and refreshed the TypeScript mirror. The previously idle replay unit completed in this retry. No inference is made that offload was the sole cause.

The product partition `.cache/b/p/m` was absent at inspection, including the declared WGPU Layout activation directory. The server requires captured renderer JS/Wasm, boot/library/worker JS and font assets; no local staged browser product was found.

Canvas-font session 44523 then started under `SEMIO_SOURCE_SNAPSHOT_MODE=on` and `SEMIO_OFFLOAD=never`. It captured digest `sha256:657c52d3cc36` for 178185 files and stated that graph discovery reads the snapshot while commands execute in the working tree. At this writing it remains queued for the shared graph worker, which is occupied by a separately owned composition prerequisite; it has not executed Cargo. Browser acceptance remains unproved.

Session 44523 subsequently passed graph planning and the setup image lease. The actual native owner child argument named the original `/Users/ueli/Documents/semio/.../fonts/.../📜️script.ts`; `cargo:build` reached the live `semio-framework-canvas-font-assets` package without the former workspace grant refusal. Its `pack_typst_font_assets` unit acquired approximately 4.45 GiB grant but waited over 763 seconds for physical headroom; the final observation reported warden danger and 2937 MB available against approximately 4096 MB needed. On parent instruction SIGINT released the run for other work. Its stopped outer process was resumed solely to finish cancellation; it exited 130 and reported leases released. Final source audit reported 138 snapshot files changed on the live tree, first `Cargo.lock`. The font producer did not finish and no receipt is claimed.

## Aggregate Digest Activation

Session 99319 started the canonical WGPU Layout activation with `SEMIO_SOURCE_SNAPSHOT_MODE=on`, `SEMIO_OFFLOAD=never` and `--parallel=1`. It captured digest `sha256:b35b89c2b1c7`, sealed its graph and started 33 dependencies. It progressed through assets, generated UI and framework data, shell typegen, the native transpiler, and renderer boot generators, then reached the canonical font producer. The final `pack_typst_font_assets` unit acquired approximately 4981 MB grant but has waited over 1900 seconds for host physical headroom; one observation reported 4332 MB available versus approximately 4096 MB plus a 2458 MB margin required. It remains active as directed; no target or browser pass is claimed. The product partition now exists and contains editor, node-graph and surface Wasm, but the Layout activation stage, WGPU renderer and font artifact were absent when rechecked.

The font native binary subsequently compiled and staged at `.cache/b/r/m/published/632a4c57d2304c4d2912/prototype`; the aggregate continued to descriptor generation. Its final `semio_plugin_describe` unit then waited over 1400 seconds for physical headroom after compiling its dependencies. Parent measured approximately 2.3 GiB combined Nx/executor footprint and identified a supported single-owner path. On parent instruction the aggregate was canceled: session 99319 exited 130 and both child and outer reported leases released. Final source audit reported 50 of 178215 snapshot files changed on the live tree, first `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🧱️din4108/Cargo.lock`. Descriptor and activation did not complete; the actual browser journey remains pending.

Actual serial Nx log records 20 launched targets; the first 19 advanced to the next task, including `semio-os-infinite:fonts`, while the twentieth descriptor was canceled. Compared with the prior 34-node selected graph, the 14 unstarted targets were `workspace:deps-trunk`, `workspace:deps-wasm`, `workspace:deps-browser-wasm`, editor/node-graph/surface Wasm, channel-version-descriptors-check, composition stdio claims and generate, plugin-registry session, renderer Wasm, Layout component, prepare and activate. The separate composition build has since succeeded, but its cache reuse must be observed in the next actual invocation. The remaining Wasm and component tasks can require substantial native compiler capacity; no specific failure or output is inferred before they run.

## Transient Bun Startup Stall

While the separate Semio descriptor run waited on UI-contract generation, its Bun child (PID 838) and an independent `repo tools exec bun` process (PID 1511) were sleeping in `openat$NOCANCEL` in one-second OS samples, with no children and negligible CPU. Capacity status responded normally. Pinned Bun from `/tmp` immediately read the UI contract script by absolute path; the same binary from checkout cwd stalled on bare evaluation, including `--no-env-file` and `--config=/dev/null`, and a `/tmp` Bun-spawned child with checkout cwd also stalled. An already-running `/tmp` Bun could chdir into and read the checkout. Dynamic import of the configured runtime-pin preload stalled; no exact open pathname or cause was established. Selected ancestor startup files were regular files except managed `node_modules` symlinks, whose target directories listed successfully. Targeted TCC logs named neither stalled PID. Parent later observed the stall clear and the UI-contract test and generator complete; no configuration or source was changed. Samples remain in generated output for eventual cleanup.

## Current Nx Activation

The standalone Semio descriptor owner completed 8/8 and published its executable. A subsequent Semio aggregate hit its 1000-owner graph budget; the scoped 1200-owner allowance and independent focused suite were added by the native lane. Retry 6607 passed graph inference and ran prerequisites, but its first execution ended 1; the executor's source comparison then exceeded its worker memory and restarted before the detailed original failure could be recovered. The parent canceled it.

Nx activation 91678 with snapshot capture, `SEMIO_OFFLOAD=distribute`, `--parallel=2` and the explicit catalog sealed its graph and progressed through descriptor, the three framework Wasm tasks, channel checks and into WGPU renderer Wasm. Its prior descriptor receipt was stale because a generated schema index changed, so it rebuilt. Renderer compilation later reported `Running Cargo Source differs from admitted artifact plan` for job context, then automatically retried snapshot attempt 2. At this writing the same real producer is still running; no activation, server or browser pass is claimed. Full transient output is under `🗑️generated/layout-wgpu-activation-nx.log`.

## Current Journey Source Recheck

A bounded read-only recheck compared the retained journey contract and selectors against current Layout and WGPU sources. The demo DSL still declares page-1/page-2 at 400×500, frame-1/frame-text-1/frame-image-1 and `Hello layout`; Layout's app still declares `addFrame`, `addPage`, `exportPng`, `exportSvg` and `exportPdf`. Artifact panel source still produces `layout-document.page.{page_id}`, inspector source still builds `layout-play-inspector.global.story.{id}.content` and its `.span.{start}.{end}` inputs, WGPU browser host still names `semio-wgpu-canvas`, staged actions retain `action.{action_id}.arg.{arg.id}`, and Dock retains `dock.tab.{path}.{window_id}`. Existing accessibility projection tests still name `::option::` controls. These source facts do not prove actual mounted panel identity, event delivery or runtime behavior; no selector edit or simulated journey was made. Live execution remains required.
