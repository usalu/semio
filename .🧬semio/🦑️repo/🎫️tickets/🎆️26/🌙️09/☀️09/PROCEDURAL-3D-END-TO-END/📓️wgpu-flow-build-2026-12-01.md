# WGPU Flow build readiness (2026-12-01)

The strict WGPU wire preflight rejects the cached Flow package because its manifest label is the obsolete string form. A current, receipt-bearing Flow component is required before mounted verification. The follow-up below records the later guarded attempts.

The previous WGPU lane recorded a successful lean Flow prototype build under a 4800 MB grant, but source manifest timing prevented complete provenance, so the resulting evidence-only package had no receipt and the runtime rejected it. The next warm build encountered a transient source error. The previously available Flow target directory is absent from the current host.

The native fallback `build-live-requester.mjs --flow` requests a 4800 MB `repo capacity` grant and builds pinned Cargo at one job. `stage-live-requester.ts` refuses receipt publication when compiler checksums, source witnesses, or manifest timing are incomplete; its optional evidence-only mode cannot satisfy boot. A sealed compiler source can prevent races, but the previously documented seal predates current source and requires fresh capture. The canonical `semio-hub-flow-component:component` target previously spent over 30 minutes reading its graph slice without compiling.

On this inspection the host reported critical compressed-memory pressure, 2.7–4.2 GB available, approximately 7 GB swap in use, and load above 20. The warden cancelled `repo remote-execution workers` during its own source admission. Even a small `repo tools exec python` read waited for capacity. No unguarded compiler should be run; schedule the Flow build after the ongoing React work and other host pressure have subsided. The coordinator later permitted the single boot retry recorded below.

## Follow-up

The canonical Flow target captured snapshot `7818873b7787` but the resident graph service refused an outdated graph-record format. The guarded `repo-cache-reset:cache-reset-graph` retired one inactive graph image (6441402368 logical bytes). A fresh canonical Flow run captured snapshot `5c2899108583` and passed that refusal into the owner scan; no compilation result is available yet.

A guarded boot-only probe first found port 6118 closed. After restarting the documented native host using the older wasm-dev renderer, one Chromium retry produced two aborted renderer wasm requests and `pageerror original-frame.native-work-mismatch`; it did not demonstrate a boot or frame. The host was stopped afterward. This is a stale baseline, not a result for the current renderer.

The canonical renderer owns `repo run @semio-tech/framework-renderer-wgpu:wasm -c prototype` and its `.🧾️store/wasm.json` receipt, which is currently absent. The `generate-browser-boot`, `generate-renderer-boot`, and `generate-frame-worker` targets of the same project own the browser bundles; `repo run @semio-tech/framework-os-dev:dev-generation3d-wgpu-prototype` composes these with support, plugins, and activation. Previous ticket-private native-wgpu, wgpu-current-bindings, and wgpu-current-browser outputs are absent. The surviving wasm-dev JS and wasm are dated 2026-11-26 02:44.

The Flow graph completed its first inventory and read two owners, then began a second admission verification. The graph worker reached 1832 MB against its 1536 MB plan ceiling; the planner retained inferred work, cut the next slice smaller, and the host warden held it under memory pressure. No compiler artifact or new Flow receipt had been produced at this observation.

After more than 13 minutes under the warden hold with no progress, the coordinator directed a graceful SIGINT to the Flow target to release its reservation for the React component build. The target reported cancellation and lease release; `repo capacity status` confirmed the Flow graph and run grants were gone. Graph/cache contents were preserved. Requeue Flow after React publication, preferring the warm canonical graph or a provenance-checked native fallback.
