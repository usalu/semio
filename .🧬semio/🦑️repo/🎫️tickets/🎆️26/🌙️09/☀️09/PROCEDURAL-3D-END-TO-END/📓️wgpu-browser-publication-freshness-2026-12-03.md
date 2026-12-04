# WGPU Browser Publication Freshness

The root playground WGPU path has its own server branch and catalog port; the separate React-only ServeScript does not handle WGPU. Its WGPU prerequisite previously tested the three browser JS outputs only for existence. The currently published frame worker contains the old extension request driver and lacks the new idle timer fault literal, so those existing bytes are not evidence of the current WGPU timer implementation.

The canonical playground now renders each browser publication through its existing owner and compares exact bytes. It first prepares generated UI inputs so a clean bootstrap can render; then it invokes the corresponding canonical generator for each mismatch. Render failures propagate. A neutral fixture covers current, stale, missing, mixed, and input-preparation cases; Bun tests passed four cases with sixteen assertions, with SQLite supplying an independent mismatch oracle. This is not a mounted run.

The currently declared WGPU semantic browser source closure does not include the new WGPU timer module, shared timer module, or retired request module. The exact owner render rejects undeclared imports, so the existing generate-browser-closure owner must refresh both its taxonomy and project input authority before a canonical run. That operation bundles the browser graph and was not run while the capacity-sensitive work was active. The direct-source witness proves stale output, not whether any other closure changes will also be needed.

The closure owner was queued under host admission as `repo capacity run --memory=512 --cpu=1 -- repo ./📜️script.ts generate-browser-closure` from WGPU `📦️packages/🟦️typescript`; execution handle 59893. The initial result was waiting behind the existing managed work.

The plain requested generation3d WGPU root route enters this check. Explicit `--source-cut` WGPU is not admitted by the current PlaygroundRequest schema: source-cut is restricted to the `s` React prototype and takes a different received-cut path. This change does not prove WGPU source-cut provenance.

## Browser publication readiness

The closure owner completed subsequently; the three new timer and retired-request modules each occur once in both `sourceModulePaths` and `frameWorkerSources`. `publish-wgpu-browser.ts` is a focused runner using the existing UI axes, browser boot, frame worker and renderer boot producers with an issued invocation. Its imports and TypeScript syntax were checked without running a bundle. The installed Bun version 1.4.2 matches the root `bun@1.4.2` pin. The existing frame-worker bytes still lack the new idle-timer fault marker.

Current host status reports warn pressure, approximately 20 GB swap, three running and three waiting managed jobs, and a negative 758 MB admission spare. No competing publication was submitted. Once admission can accommodate it, the following single command requests a provisional 512 MB reservation and uses the existing native provider envelope. The reservation and command have not been measured or executed; retain actual capacity and output evidence before relying on them.

```sh
T='.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️09/PROCEDURAL-3D-END-TO-END'
SEMIO_WORKSPACE_ROOT="$PWD" SEMIO_BUILD_MODE=prototype repo capacity run --memory=512 --cpu=1 -- repo tools exec --light bun -- "$T/native-launch.ts" . repo tools exec --light bun -- "$T/publish-wgpu-browser.ts"
```

This publishes browser JavaScript only. It does not compile or verify renderer Wasm, launch a browser, or establish mounted acceptance.
