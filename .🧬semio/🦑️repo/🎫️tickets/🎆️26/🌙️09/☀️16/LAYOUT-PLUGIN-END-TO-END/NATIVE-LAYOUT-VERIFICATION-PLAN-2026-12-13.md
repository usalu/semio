# Native Layout verification plan — 2026-12-13

This is a read-only source audit and a future procedure, not a launch or a result. Local launch is authorized once local journal compatibility, State custody and Products evidence pass. Replica retirement limits convergence claims, not local UI verification. Use the genuine current root script invocation, not the ticket’s `launch-native.ts`, which constructs a process envelope and is not evidence that the normal owner admitted this run.

## Normal entry and identity

From the checkout, once local custody, Products evidence and journal compatibility pass:

```text
repo ./📜️script.ts dev playground layout native prototype
```

This selects the real Dev branch, dependency scopes and native WGPU owner. Retain the process and bounded output under this ticket’s `🗑️generated`, identify its actual launcher PID, current source/activation receipts and component/renderer digests, and record the selected Layout document and native window identity. Startup or a nonempty window alone is not proof of the selected current component or completed presentation. `layout-native-observe.py` is an old Cargo-log summarizer, not a window, page, or Hub observer.

## Useful focused checks before a mounted attempt

```text
repo cargo --store=shared --configuration=prototype --parallelism=1 -- test -p semio-renderer-wgpu-shell-sync --lib original_open_requires_exact_mounted_owner
repo cargo --store=shared --configuration=prototype --parallelism=1 -- test -p semio-renderer-wgpu-shell-sync --lib original_owner_routes_bounded_pages_and_closes_exact_request
repo cargo --store=shared --configuration=prototype --parallelism=1 -- test -p semio-renderer-wgpu-shell-sync --lib canvas_page_switch_cancels_only_its_omitted_original_read
repo cargo --store=shared --configuration=prototype --parallelism=1 -- test -p semio-renderer-wgpu-native-platform --lib native_accessibility
```

The first three are the actual Shell source laws at `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🔃️sync/🔖️identity-and-types/🦀️.rs:623,653,790`. They check the exact mounted owner, request/response page routing, terminal close and page-switch cancellation using a fixture mailbox and simulated server frames. They do not prove a live Hub loan, current mounted Layout, actual GPU residency or pixels. The final command runs the native AccessKit bridge fixture and consumer-tree checks; it does not inspect the OS accessibility tree of a live window. Coordinate the shared Cargo lane and retain actual results; these commands were not run in this audit.

The existing native guest journey in `.../🐚️Shell/🧪️tests/🔗️hub-projection-workspace/🧭️native-guest-journey/🦀️.rs` mounts a real guest and checks a document/edit ledger, but its shared fixture `.../🧪️tests/🧫️fixtures/⏯️native-guest-journey/🔣️.json` currently selects block2d and explicitly has no Hub. Its passing result is not Layout, a Hub loan, a window-system paint, or persistence. The ignored live cross-shell tests require a real Hub, staged runtime and two authenticated participants, and are not this normal-entry Layout presentation journey.

## Actual mounted checks still required

1. In the actual native window, exercise real pointer and keyboard input to open the selected Layout document. Capture and independently inspect the actual presented window before and after the edit, including meaningful known-content regions, text and image geometry, seam pixels for a multi-tile image, and nonblank/changed pixels. A CPU draw list, exported PNG, browser screenshot or successful render callback alone is not presentation evidence.
2. Inspect the same live window through the operating system accessibility interface: stable nodes, roles/names, page options, focus, selected state, keyboard operation and correct updates after a page switch. The AccessKit fixture covers conversion, not the live system tree. No supported repository-only live native-window screenshot/accessibility harness was established by this audit; do not treat the browser DOM mirror or `wgpu-frame-samples.mjs` as one.
3. For an original image, retain real evidence joining the mounted document owner and generation, selected link ID and exact BLAKE3, actual Hub `OriginalOpen` request ID, verified opened length/hash, bounded page offsets and terminal `OriginalClosed`, and the corresponding decoded/presented original. Then switch to a page that omits that selector and observe cancellation/terminal closure, unchanged other-page owner, and actual renderer retirement; switch back and observe a fresh valid request or retained exact resident where applicable. Do not equate a proxy thumbnail, matching filename or a screenshot with this loan. Current Shell source binds request to `(document key, plugin, instance, generation, actor, surface, link, hash)` at `.../🔃️sync/🔖️identity-and-types/🦀️.rs:395–399,455–498,560–608`. The source and synthetic mailbox tests do not expose a documented live exact-loan receipt: if no existing owner-approved trace reports these identities and terminal outcomes, this is a real instrumentation gap and must be implemented at the actual owner before claiming the proof.
4. Observe residency through the actual presenter/GPU texture authority and its exact owner/selector/generation, not the pending upload FIFO or a ‘seen’ flag. Verify first presentation, redraw without a false reopen, multi-image visibility, page/offscreen retirement, and retry after eviction; correlate with the live window and pixels. `WGPU-RASTER-RESIDENCY.md` identifies `FramePresenter::raster_is_resident` and the real reconciliation boundary; `VISIBLE-ORIGINAL-RESIDENCY.md` reports source/fixture evidence, with mounted verification still pending. No documented public live per-selector residency observer was established here.
5. For persistent State, record the exact initial document identity and a unique user-visible edit, close through the actual owner, relaunch the same normal command, reopen the same persisted document and verify both persisted identity and edit. Tie it to the destination State settlement/receipt evidence; a demo reinitialization, current page label or recovered old image alone does not establish a durable round trip. Retain cancellation/close and no-fault observations. Do not modify the live source or destination merely to inspect them.

The prior React/browser run in `runtime-verification-2026-12-09.md` did exercise a real browser archive round trip and a two-page PDF on a recorded older component, but it does not prove the current native WGPU path. The current native frame-owner log parser observes scheduler text, not presentation, Hub custody or texture residency. No live app, Hub request, State write or screenshot was performed in this audit.


## Opt-in original-read observation seam (source implementation, not mounted proof)

The native Shell now conditionally records its actual admitted Canvas Original request and read at `.../🔃️sync/🔖️identity-and-types/🦀️.rs` and `📥️original-read.rs`. On a future normal invocation, opt in explicitly:

```text
SEMIO_RUNTIME_DIAGNOSTICS=1 repo ./📜️script.ts dev playground layout native prototype
```

The existing host logger emits `[TRACE] canvas-original` records with `stage=open`, accepted `opened`, each accepted `page` offset/length, verified contiguous range, and actual `closed-verified` or `closed-unverified`. Every record carries the actual request ID, mounted instance and binding generation, a length-framed BLAKE3 owner digest and selector digest, and the selector’s expected BLAKE3 source address. Owner and selector inputs themselves, file paths and byte payloads are not printed. Hashing, formatting and emission are skipped when diagnostics are disabled. The `verified` record means the Shell has checked the exact full contiguous bytes against the expected address; only the later `closed-verified` reports the actual terminal close. A mismatch, cancellation or missing terminal must never be treated as a successful closed loan.

The owner digest frames the domain string, plugin, instance, generation, actor and document key. The selector digest frames `canvas-original-selector/v1`, surface, link ID and source address, each preceded by its unsigned 64-bit little-endian byte length. Independent neutral schema/Ajv and noble BLAKE3 run `20261212T234502390Z-26865-z5dyvf` passed. A native Rust fixture exists but its compile/run was still waiting for the shared Cargo lane at this audit. No live trace was produced.

The existing `[TRACE] renderer frame-link stage=gpu_complete frame=<n> scene=<n> preview=<n>` is emitted only after `prepared_present_step` completes at `.../🧊️renderer/🖥️frame-presentation/🎬️present-step-inner/🦀️.rs:318–330`. The matching frame build emits `start` and `packet` in `.../🧾️frame-build/📋️frame-preparation/🦀️.rs:82,143`. The real presented witness is acknowledged later at `.../🎬️present-step-inner/🦀️.rs:438–450`, and raster commit occurs at `.../🧯️retirement-and-present-steps/🦀️.rs:117–124`. A separate actual presentation-commit trace is being handled by the presenter owner. Frame completion alone does not bind this selector to a sampled visible pixel; that correlation requires an owner-issued selector/raster/presentation witness and direct pixel observation, and must not be inferred solely from timing.

## Hub authorization correlation (source implementation)

The native sync actor sends its current server frontier and socket-scoped request ID in `OriginalOpen`. The Hub validates that request and, in `🌎️hub/🏗️bootstrap/🔌️document-socket/📦️original-source/🦀️.rs`, checks the exact frontier, protected link, content address and live binding before accepting the source. It previously emitted no request-bound authorization witness. An opt-in `server.document.original-authorized` debug trace now records that actual request ID, framed document and link digests shared with the Shell, the exact framed frontier digest and ordinal/commit, the source address and length. Enable both `SEMIO_RUNTIME_DIAGNOSTICS=1` and `SEMIO_TRACE_LEVEL=debug` in the Hub process; the existing trace sink controls output. Raw identifiers and content are omitted, and disabled diagnostics perform no digest or formatting work. The Shell records document and link digests alongside its owner and selector digests.

Request IDs are unique only within a socket: equal request, document, link and source values across simultaneous sockets are not a globally unique correlation. Demonstrate the relevant socket by an independently observed exclusion or a future shared connection identity; neither matching timestamps nor these values alone prove it. The Hub authorization trace is not itself proof of byte delivery, terminal closure, texture residency or displayed pixels.

The shared neutral fixture and independent Ajv/noble BLAKE3 validation passed as run `20261212T235130614Z-33021-9y22hs` (2 tests, 5 assertions). Native Shell and Hub fixture compilation and execution remain pending the managed Cargo lane. No live trace was produced.

## Raster residency witness source audit

`RasterTextureTable::visit_live_keys` enumerates actual live texture slots; the public `GpuContext::visit_live_raster_keys` delegates to it. `AppPresentedRetirement::step` emits the committed snapshot only after the presented raster commit completes and the pruned snapshot after previous ownership release and unowned retirement completes. Both carry the same scene, preview and operation witness. A live table key establishes texture-table residency at that point, not visibility, successful texture sampling or actual pixels. The scoped methods, types and direct first-party hash dependency resolve in source; native compilation was not run during this audit.

For a known Canvas original tile, `CanvasOriginalTileKeys::new` frames each of the actual surface, link and source-address UTF-8 bytes with its u64 little-endian length and hashes the concatenation with BLAKE3. The exact table key is `canvas-original-tile:<lowercase digest>:<tile index>`. The residency trace reports BLAKE3 of that complete key, so independent derivation requires the actual surface, link, source and tile index; the Shell selector digest cannot be substituted for the surface or the table-key digest. The pruned snapshot and a matching prior committed snapshot can establish table removal for that key but not why it was removed or that a pixel was shown.

## Native window inspection preflight

The available first-party computer-use interface can inventory surfaces with `cua.getState()` and select the running native application with `cua.getApp(...)`; use the live returned documentation for native screenshots and accessibility inspection. Its access to this particular winit window, OS accessibility tree, permissions and screenshot retention has not been tested. There is no established repository-only live window/AX harness in this audit. Preserve actual screenshot artifacts under the ticket generated directory using a supported capture/export path; do not infer OS accessibility from a source fixture.

The Shell test route opens its Hub workspace with `os.openHub`, adds the Hub origin, then supplies sign-in before selecting an available space/document. Route-admission sign-in also opens the Hub workspace. This is source-level behavior; exact visible controls, authenticated session, Layout document and availability must be established from the running window. Test credentials or fixture actions are not evidence of a current live account or document. No computer-use session, app interaction or capture was performed in this preflight.

## Native run source continuity — 2026-12-13

Active normal Native run 46370 emitted `playground:run-source` and captured `b6f6a05ff29c1ede72b147cb79d6e2c07a77ef5dc75373040c1f5f53b93e4606` before its descriptor prerequisite. The normal `runNativePlayground` owner (`🎮️playground/🟦️.ts:608–612`) enters one `withPlaygroundRunSourceV1`, passes that same source to all selected model passes and then to the native host builder. The prerequisite emitter inside `preparePlaygroundModels` is built from that source root. There is no separate current-tree recapture between those stages on this route.

The held snapshot VP8L prefix file is 8,630 bytes, SHA-256 `0a8292478d0fdab2c933acdc41a8cf693e5aba1d08752177461d27a32fe24450`; current live prefix is 4,013 bytes, SHA-256 `94fdcc3e362445e71bd1dba3d3f384cff514350209fa3fe7973436e0e2ec3495`. The in-flight group therefore cannot include the newer extraction; a fresh source capture is required to exercise it. Whether the old native selection actually reaches the same per-crate limit remains a live result, not a conclusion from the separate signed run. No launch, build, source edit or retry was performed for this check.
