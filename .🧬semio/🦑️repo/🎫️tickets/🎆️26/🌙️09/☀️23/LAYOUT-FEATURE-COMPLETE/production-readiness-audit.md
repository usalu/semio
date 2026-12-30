# Layout production-readiness audit

## Archive reopen stale projection candidate

`createRefreshUi` in `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🔌️PluginRuntime/🧩️module-loader/🟦️.ts:252-359` submits `Event::SurfaceVisible` then calls `ownedUiRefreshResponse`; it does not load an archive or issue `patchDocument`. `ownedUiRefreshResponse` in `…/🔌️PluginRuntime/🧺️handle-ui-intake/🟦️.ts:261-319` reads `uiSurfaceByInstance`; lines 289-292 and 307-312 return the requested hash when `uiRefreshSectionUnchanged(target.hash, view)` matches the retained view, otherwise lines 298-300 and 314-315 project that same retained surface. This permits `refreshUi` to report instance 2's prior projection with no new document patch.

The archive boundary is separate: `…/🔌️PluginRuntime/🔗️channel-adapter/🟦️.ts:230-233` delegates `loadAppDocumentArchive` directly to `requireChannel(instanceId).loadDocumentArchive(...)`; it does not retire or clear `uiSurfaceByInstance`. The only authored clear is instance retirement in `…/🔌️PluginRuntime/🧺️handle-ui-intake/🟦️.ts:363-379`. Thus native archive state can change while the browser retained surface/read lease remains original-only. Highest-priority interaction check: successful archive-load invalidation/retirement of `uiSurfaceByInstance`, acknowledged reads and patch tracker, followed by a fresh `SurfaceVisible` patch whose base/revision and document identity match the imported archive. A forced refresh alone is insufficient.

Secondary native identity guards: layout render work at `✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/⚙️engine/🖼️render-work/🦀️.rs:182` rejects changed `LayoutSnapshot` source (`layout render original source changed`); `…/✏️editor/⚙️engine/🎬️scene/📄️paragraph/🦀️.rs:122` reuses cached flow projection only when `source_view(snapshot)` accepts the same source (`layout flow projection source changed`). Compare instance 2 archive identity/frontier digest against retained projection/time-travel checkpoint and retire stale native projection.
Audited 2026-12-26 from the repository checkout. This is a read-only audit; no source, build, listener, or sibling-site files were changed.

## Canonical zero-touch sequence

All commands must run from the repository root through the current `repo` frontend (the cached legacy `semio-repo.exe` does not support `run`). Use the owner-issued process; do not invoke renderer scripts directly.

1. Build/publish the renderer and browser prerequisites through the task graph:

```text
repo run @semio-tech/framework-renderer-wgpu:wasm:prototype --parallel=1 --output=stream
repo run @semio-tech/framework-renderer-wgpu:generate-browser-boot
repo run @semio-tech/framework-renderer-wgpu:generate-renderer-boot
repo run @semio-tech/framework-renderer-wgpu:generate-frame-worker
repo run @semio-tech/plugin-registry:generate
repo run @semio-tech/plugin-registry:session-layout
repo run @semio-tech/framework-plugin-web:support
repo run semio-os-infinite:fonts
```

2. Publish and activate the current Layout guest and session with the ticket stage wrapper (it supplies `SEMIO_BUILD_MODE=prototype`, catalog and WGPU composition variables, owner-issued process and deadlines):

```text
repo tools exec --light bun -- .🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️23/LAYOUT-FEATURE-COMPLETE/stage-layout-catalog.ts publish-descriptor-emitter
repo tools exec --light bun -- .🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️23/LAYOUT-FEATURE-COMPLETE/stage-layout-catalog.ts publish-browser-support
repo tools exec --light bun -- .🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️23/LAYOUT-FEATURE-COMPLETE/stage-layout-catalog.ts publish-browser-boots
repo tools exec --light bun -- .🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️23/LAYOUT-FEATURE-COMPLETE/stage-layout-catalog.ts check-frame-worker-closure
repo tools exec --light bun -- .🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️23/LAYOUT-FEATURE-COMPLETE/stage-layout-catalog.ts publish-frame-worker
repo tools exec --light bun -- .🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️23/LAYOUT-FEATURE-COMPLETE/stage-layout-catalog.ts publish-format-claims
repo tools exec --light bun -- .🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️23/LAYOUT-FEATURE-COMPLETE/stage-layout-catalog.ts stage-layout-catalog
repo tools exec --light bun -- .🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️23/LAYOUT-FEATURE-COMPLETE/stage-layout-catalog.ts activate-layout
repo tools exec --light bun -- .🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️23/LAYOUT-FEATURE-COMPLETE/stage-layout-catalog.ts serve-layout-wgpu
```

3. Keep the one canonical listener on port 6179. Probe the actual staged URL before opening a browser:

```text
repo tools exec --light bun -- .🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️23/LAYOUT-FEATURE-COMPLETE/host-route-probe.mjs http://127.0.0.1:6179/?plugin=layout&example=demo
```

Require HTTP 200 for document and discovered resources, COOP same-origin, COEP credentialless/require-corp, one same-origin Layout bridge, nonempty JS/Wasm and Wasm magic. Then run the retained `browser-journey.mjs` from ticket `26/09/16/LAYOUT-PLUGIN-END-TO-END` twice via `repo tools exec --light bun --`, once with `--physical-interactions` and once with `--large-sheet-preview`, setting distinct `SEMIO_PROBE_OUT` and `--output-ticket` to this ticket. Both reports must be `complete: true`, exit zero, and free of page/console surface faults.

## Release/site staging (`../layout.semio-tech.com`)

The sibling checkout currently contains only `CNAME` and `README.md`; it is not a build destination yet. The authoritative site publisher is `🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🌐️site/📜️script.ts`, with Layout contribution `✏️s/🧑‍💻dev/🎭️variants/📏️layout/🧬️schema/🔣️.json`. For release, run the graph target first:

```text
repo run @semio-tech/framework-os-dev:build-layout-react --configuration=release --output=stream
```

Then publish the target's reported release `out` directory (the test contract expects `.cache/b/p/m/vite/release/<16-hex>/out`) into the sibling checkout using the owner publisher, not a manual copy:

```text
repo tools exec --light bun -- 🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🌐️site/📜️script.ts publish --build ".cache/b/p/m/vite/release/<build-id>/out" --contribution "✏️s/🧑‍💻dev/🎭️variants/📏️layout/🧬️schema/🔣️.json" --variants layout --destination "../layout.semio-tech.com"
```

The publisher should produce `.nojekyll`, `404.html`, `index.html`, `site/icon.svg`, `site/layout.svg`, and `🧾️packed.json`, while preserving the sibling `CNAME` (`layout.semio-tech.com`). Use `--dry-run` first if destination contents need confirmation. Do not copy ticket/source files or staged WGPU prototype products to the public site. Release publication is blocked until the guest/compiler, descriptor/pack semantic pair, activation receipt, browser route and physical/export journey gates above pass.

## Highest-priority gaps

* **P0 — current repo frontend and native proof.** `repo --help` is not available in the recorded environment and the cached CLI has no `run`/`cargo`; native Layout compilation, execution, renderer and GUI acceptance are therefore unproven. Restore the current repo frontend before claiming any build/test pass. Evidence and affected entrypoints: `native-runner.md`, `verification-audit.md`, `✏️s/🔌️plugins/📏️layout/📦️packages/🟦️typescript/📋️project.json`.
* **P0 — guest-to-activation-to-browser binding.** Earlier receipts are historical; each new guest needs descriptor, bridge/Wasm digests, catalog session, activation receipt and route hash comparison. The listener may capture the catalog at startup. Owners: `stage-layout-catalog.ts`, `host-route-probe.mjs`, `browser-readiness-audit.md`, `host-staging.md`.
* **P0 — browser physical acceptance.** No current run proves editor actor creation, accessible controls, create/edit/undo/redo, SVG/PNG/PDF export, archive reopen in another owner, linked assets, or the 8192×4096 large sheet. Run the retained journey; a readiness beacon/canvas alone is insufficient. Sources: `browser-readiness-audit.md`, ticket `26/09/16/LAYOUT-PLUGIN-END-TO-END/browser-journey.mjs`.
* **P1 — TypeScript semantic editing parity.** The TS diff layer still supplies parsers/interfaces rather than immutable apply/inverse/event-replay execution; the mutation layer lacks a complete dispatcher and uses duplicate raw numeric model declarations. Paths: `✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🔺️diff/🟦️.ts`, `…/🧬️schema/🧬️mutations/🟦️.ts`, `verification-audit.md`.
* **P1 — format fidelity/conformance.** SVG/DXF/DWG import remains lossy; official STEP/PDF/IDML fixture provenance and complete round trips are not established. Paths: `…/🚪️io/📥️import/🧩️deserializers`, `…/🚪️io/🔀️interchange`, `audit.md`. Keep supported-subset claims explicit and use the canonical Stdio codecs.
* **P1 — live Drawing and retained mutations.** The ticket records outstanding native compilation, complete retained issuer registration and authoritative Page/Drawing composition checks. Paths: `LAYOUT-DRAWING-EDITOR-INTEGRATION-AUDIT.md`, `layout-retained-live-selection.md`, `live-drawing-composition.md`, `retained-*` reports.

## Decision

Do not stage or publish `../layout.semio-tech.com` yet. Root may proceed only after the current repo frontend is available and the fresh release artifact has independently passed descriptor/activation, route, browser physical and native gates. The sibling site is currently safe as an empty destination with its CNAME intact.

## Urgent optimize-capacity audit (run `20261226T210626301Z-36804-4825g7`)

The live log currently ends while `components:describe` is still running. Native link, descriptor and transpile completed; one `semio-hub-layout-component optimize` unit is held at the Warden admission boundary, not failing. The exact observed line is: `needs about 7467 MB, host has 5397 MB available with a margin of 2457 MB`; later probes reached 6009 MB and still remained below the required 7467 MB. The run has no optimizer process running yet, so waiting is safe and does not consume an active compiler lease.

The authored policy is deliberately Warden-controlled. `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔣️policy.json:235-265` sets host memory floor, elastic headroom, interactive reserve and `sessionCapBasisPoints`; `:500` sets the 25% estimate margin; `:516` sets `nestedPlanFloorMegabytes=2048`. `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/🏗️compiler/📏️capacity/🟦️.ts:38-68` adds `admissionMarginBytes` and refuses entry until `compilerHeadroomAdmittedV1` is true. A local override that lowers/removes the 2457 MB margin would violate the authored admission invariant and is not a safe release workaround.

The optimize stage is mandatory for a shipped profile in the production component driver. `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🏗️materialization/🚀️commands/🟦️.ts` (`optimizeComponentCoresV1`) returns `null` only for an unshipped profile; otherwise it runs every extracted core through `work.cache.run`, verifies the result, and swaps the optimized core into the module. The generic materializer has an environment escape hatch (`SEMIO_WASM_OPT=0`) in `…/🌐️browser-bundle/🏗️materialization/🪶️wasm-opt/🟦️.ts:39-50,73-77`, but the production component-driver path calls `optimizeComponentCoresV1` directly and does not consult that escape hatch. Therefore `SEMIO_WASM_OPT=0` is not a valid way to publish this release with optimized Pages size preserved; skipping optimize would publish the unoptimized core and is not equivalent.

There is no authored optimize timeout that safely degrades to an unoptimized artifact. `optimizeComponentCoresV1` is controlled by the compiler `AbortSignal`; cancellation aborts the stage, and `verifiedStageV1` requires the exact content-addressed output. The only bounded timeout found is the generic owned command budget in `🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/⏱️budget/🟦️.ts`, which terminates the child and fails the optimize stage rather than preserving a release artifact.

The safe preservation mechanism is the existing content-addressed optimize cache, not a Warden change. `…/🌐️browser-bundle/🏗️materialization/🚀️commands/🟦️.ts:275-299` keys each optimize result with `optimizeStageRequestV1` (input core digest, wasm-opt version, binary digest and exact args), then `work.cache.run` restores verified `core.wasm` on a matching key. The key/corpus contract is in `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🗃️stage-cache/🟦️.ts` and schema `…/🧬️schema/🔣️.json`; local entries are `<cache-root>/optimize/<sha256>/🧾️entry.json` plus output files. Preserve that optimize stage cache (and its tool identity) across a retry/restart; do not delete or invalidate it while the run waits. A matching cache hit should avoid rerunning wasm-opt, although the current cache miss must complete once on a machine with sufficient admission headroom. The log’s “fleet cache is not used for stage transpile … computed here” message also means this run cannot assume a fleet hit for the missing optimize entry.

**Conclusion:** local release can preserve optimized Pages size without changing Warden only by (a) waiting for the current host to meet the existing 7467 MB admission requirement, (b) retrying on a host/fleet worker that meets it, or (c) restoring an exact existing optimize cache entry keyed by the same core/tool/args. An independently archivable optimize-stage bundle is technically safe only if it preserves `🧾️entry.json`, every file digest/size, the input/tool identity and the final module receipt; it must be consumed through `StageCacheV1`, not manually copied into products. There is no safe optional skip or timeout fallback in the current production driver. The current run should remain alive; no restart or source change is warranted.

## Warden SIGKILL and missing wasm-tool grant (run `20261226T210626301Z-36804-4825g7`)

The failed `wasm-opt` was killed by Warden, not by Binaryen or the release driver. The run log at `.cache/f/runs/20261226T210626301Z-36804-4825g7/output.log` records PID `30034`, `SIGKILL`, `9247 MB` resident use, and the exact dynamic cap: `4915 MB for wasm-tool` (host `3634 MB available`, guard `1638 MB`, danger `819 MB`). It also records `used 9247 MB of its null MB grant`, which is the decisive fact: this child entered Warden without an explicit capacity grant.

The authored class policy is `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/🧬️schema/🔣️.json`. Its `wasm-tool` subject matches `wasm-opt` and related tools, has a default `capMegabytes: 6144`, `capBasisPoints: 3000`, `capCritical: true`, and `admission: 1024`. The observed `4915 MB` is the host-derived 30% cap on the 16,384 MB class, so it is consistent with the class policy; an operator-side environment override is not an authored release path.

The 16g worker ceiling is authored in `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🏔️ceiling/🧬️schema/🔣️.json`: `postLinkMegabytes: 2048`, with the 16g plan reserving 6144 MB for the OS, 4096 MB final, 2048 MB graph, and 1536 MB library. The post-link admission calculation is in `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🛠️post-link/🟦️.ts`; the wasm-opt defaults (768 MB base plus 32 MB per input MiB) are in its adjacent `🧬️schema/🔣️.json`. Its policy explicitly states that a unit under an explicit capacity grant is governed by that grant; without a grant, Warden may cancel it above the applicable class budget. The focused assertions are in `…/🎟️admission/🛠️post-link/🧪️tests/🟦️.ts` and `…/🎟️admission/🛠️post-link/🧪️tests/renderer-forecast.test.ts`.

The production optimize path is `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🏗️materialization/🚀️commands/🟦️.ts`: `optimizeComponentCoresV1` calls `heldStageV1(work, "optimize", …)` and then `captureOwnedCommandV1`, but the failed child had a null grant. The owner-level fix is therefore to make this stage request or inherit the explicit post-link grant calculated by `postLinkColdMegabytesV1`/the unit-budget admission path, and pass that grant through to `captureOwnedCommandV1` while retaining the existing content-addressed optimize key. This is a policy/admission integration gap, not a safe release-time flag.

For a 32 GiB host, no authored 32g worker class or operator route was found. The safe policy-owner change would add and test a 32g class with its own OS reserve, post-link ceiling and Warden admission values; changing the 16g Warden cap ad hoc would invalidate fleet policy. A single-thread attempt is not a guaranteed recovery: the optimizer sets `BINARYEN_CORES` only when `ctx.cores` is passed by the optimize driver, and reducing parallelism may lower CPU pressure without bounding Binaryen's peak below the Warden cap. It still requires a valid explicit grant. The supported immediate choices remain an exact optimize-cache hit or a host/class with sufficient admission; do not use `SEMIO_WASM_OPT=0`, which is not consulted by this production driver and would lose the optimized Pages artifact.

## Fleet/offload route distinction

The supported automatic route is already wired into the live stage owner: `…/🌐️browser-bundle/🏗️materialization/🚀️commands/🟦️.ts` calls `stageOffloadV1`, which uses `SEMIO_OFFLOAD` and then `offloadCommandV1` for the exact `wasm-opt` core/input/tool digest/arguments. The accepted settings are `never`, `distribute` (default), `finals`, or `pin:<origin>`; `auto` is not a valid setting (`…/remote-execution/🚀️offload/📐️policy/🟦️.ts:169-193`, schema `…/🧬️schema/🔣️.json`). A separate command cannot safely submit this pending stage key: the key is owned by the live `work.cache.run` stage and the remote producer is invoked only on that cache miss. Changing environment or restarting would create a new owner/run and risks losing the original native custody.

The only supported read-only recommendation was therefore to leave the original run untouched with default `SEMIO_OFFLOAD=distribute`; its fleet producer will try an eligible idle worker and fall back locally. In the current run that fallback has now happened safely: the log reports local `wasm-opt` PID 30034 under parent 36819 at 22:03:20, so no remote intervention is needed.

There is a retained browser-only architecture (`preparedCut`/`retainedBrowserModel`) in `…/🏗️build/🧩️driver-stages/📸️plan/🔏️retained-browser/🟦️.ts`, `…/🌐️browser-bundle/🏗️materialization/🚀️commands/🟦️.ts`, and `…/🧑‍💻dev/♻️activation/📸️prepared/🟦️.ts`, but it requires an explicitly issued retained source/model/admission proof. It is not a public resume switch that can attach to this live release’s already-published model/transpile state; do not start it during this run.

## CAS upload diagnosis (retry `20261226T221429420Z-75708-oc6uo5`)

The exact browser main core is locally complete and independently verified: `219,503,276` bytes, SHA-256 `fb87d0916293e8175978312217091f8fd8ff542587f62acab1a31d107ebaeec4`. The source was read-only hashed from `/Users/ueli/.l/3f08/x/p-16c1dec9/m/components/runs/wtajoyN/w/semio-hub-layout-component/transpiled/semio_hub_layout_component.core.wasm`. The retry journal `/Users/ueli/.l/3f08/x/p-16c1dec9/m/u/x/offload.jsonl` has two attempts for this exact step: first `no-endpoint`, then `pin-failed`, `g1-server: infrastructure upload`, `120005 ms`, with `upload: 120003 ms`; it has no `QUEUED` event and no successful `offload-run`. Its `key:null` is the fallback event's action-key field, not evidence that the blob was published. No local CAS path containing this digest was found. Therefore the exact verified blob is complete only at the source path; there is no evidence that the remote CAS blob is complete or resumable.

The authored transport is a single content-addressed HTTP `PUT` to `/<instance>/cas/<sha256>` with the full declared `Content-Length`, implemented by `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🗄️content/🟦️.ts` (`httpRemoteExecutionContentV1`). Streaming input uses one `ReadableStream` body, but the protocol has no range, multipart, offset, or resumable-upload operation. Retries restart the whole PUT; the retry wrapper is for transient responses/outages, not partial continuation. The server-side CAS admission and request/body limits are in `…/🌐️remote-cache/🖥️server/🟦️.ts` (bulk request admission around its `content-length` handling). Consequently a returned edge cannot be given a larger approved “chunk”: there is no chunk-size setting in this interface, and inventing `Content-Range`/multipart traffic would bypass the approved protocol.

The bounded owner failure is the edge/infrastructure upload path, not CAS digest validation or action scheduling: the request never reached `QUEUED` and consumed the complete 120-second upload phase. Other journal rows show widespread queue-timeouts and successful smaller transfers, consistent with a busy/slow fleet cache edge rather than a bad core. The immediate supported recovery is to let the original stage fall back locally or retry the same action through the normal owner with a healthy endpoint; the exact blob must be uploaded again as one authenticated PUT. The durable owner fix is to add an approved, end-to-end resumable CAS protocol (server range/offset state, per-chunk digest and final whole-blob verification, lease/cleanup semantics, and tests) or to raise only the authored upload deadline after measuring the edge—not to manually split the upload or claim a partial CAS object is reusable. Relevant bounded transport tests are `…/🌐️remote-execution/🚀️offload/🧪️tests/⏱️timeouts/🟦️.ts` and `…/🌐️remote-cache/🖥️server/🧪️tests/🟦️.ts`.

## CAS 503 writer-branch evidence (diagnostic `20261226T222633466Z-17181-j96i78`)

This diagnostic transferred the full `219503276` bytes in about `42.3 s` and received HTTP `503 Cache write temporarily unavailable`. That exact text is the `case "unavailable"` branch at `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-cache/🖥️server/🟦️.ts:366`, reached after `options.store.put(...)` returns `"unavailable"`. It is therefore distinct from the server's earlier admission refusal (which emits the admission text and retry-after), `writeGate` refusal, capacity (`507 Insufficient storage`), digest/length failure (`400`), and sealed-memory refusal. The evidence supports a backend store write-unavailable result after the body arrived; it does not identify whether the underlying store was volume-healing, writer-stalled, or otherwise unavailable.

The sealed native path is transport, not a second CAS writer. `…/🌐️remote-cache/🔐️sealed/🟦️.ts` (and its native Rust counterpart `…/🔐️sealed/🦀️.rs`) posts the encrypted exchange to `/v1/fleet/sealed`, authenticates/decrypts it, then delegates the inner request to the same TypeScript `remoteCacheHandlerV1` in `…/🖥️server/🟦️.ts`. A normal inner `503 Cache write temporarily unavailable` therefore points at the delegated `options.store.put` result; sealed transport-specific failures are separately marked with `x-semio-sealed-error` (for example `server-key-unknown` or `refused`). There is no authored evidence of a separate native CAS writer selected by this response.

The supported read-only fleet observation is the remote-cache status operation (`…/📊️status/🟦️.ts`), which uses the normal authorised transport and `GET /status`. It exposes redacted counters, capacity, reserved bytes, `readOnly`, validation, fleet state and server faults; the status schema `…/🖥️server/🧬️schema/🔣️.json` has no backend-implementation identity or last-write-error field. Thus status can distinguish reachability/authorization, capacity, read-only state and aggregate rejected/put counters, but cannot distinguish a TypeScript store backend from sealed-native transport or name the internal reason behind `store.put → unavailable`. No credential access, service mutation, or upload is warranted; the next owner-level observability fix is to publish a redacted write-refusal/backend-health reason in the status contract, with tests, while retaining the generic external 503.

The raw native patch witness in `20261226T233658628Z-39908-wq7xt1` supersedes browser retained-surface invalidation as an explanation for the reproduced regression. The original authority emitted the old page count and text in the new instance's own Inspector patch before the browser applied it. Host identity remains independently enforced. The authored native committed-snapshot cache change qualifies reuse by source owner and generation, and the fresh release run `20261226T233923323Z-51792-gb2g88` will establish its integrated effect.
