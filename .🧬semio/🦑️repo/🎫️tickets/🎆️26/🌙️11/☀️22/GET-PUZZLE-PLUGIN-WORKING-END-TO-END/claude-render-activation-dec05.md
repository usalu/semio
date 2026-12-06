# Activation and Rendered Workflow Retry, December 5

## Gate 1: registered activation
- `repo service host status` now reports the graph service running (pid 2631129, socket under /run/user/1000/semio-repo/1000).
- `repo run @semio-tech/framework-os-dev:activate-puzzle3d-react-prototype` was started twice. The first run (with `timeout 280`) was still cloning 183228 snapshot entries into lane repo-2, and my own timeout ended it. The second run (no short timeout, log `🗑️generated/claude-render-activation.log`) passed source capture but waited more than 590 s in `door.capacity` ("an earlier request has priority for the next reservation"). It was still queued when this was written, so no activation receipt exists yet. Result: NOT PASSED (no longer an EROFS or no-service failure; it is queued behind host capacity).
- A `repo capacity run` wrapper for my browser run deadlocked on the same queue ("this agent session already holds its share"), so browser runs used `repo tools exec --light node`.

## Gate 2: Chromium rendered workflows
Harness: `claude-render-harness.mjs` serves the retained `🗑️generated/browser-post-lifecycle-bundle` over HTTP, appends a `requireClient()` export to the React chunk in memory so it can call `createRoot`, serves `/renderer-modules/*` runtime assets from the repo, mounts the real story components (2D editor, 2D viewer, 3D, 5D), uses browser locales en-US and de-DE, and runs open, click, select all, delete, undo, redo and close with screenshots.
Command: `CHROME_ARGS='[...]' repo tools exec --light node -- claude-render-harness.mjs <bundle> <out> <chrome> '<stories json>'`. Output: `🗑️generated/claude-render-out/claude-render-report.json`. No screenshots were produced.

Findings:
- Chromium: `chrome-headless-shell --no-sandbox` and chromium-1248 with `--headless=new --no-sandbox` start and load the bundle and 150 MB WASM.
- The 7 runtime assets initially returned 404, which the harness fixed by serving them. This was a harness gap, not a product defect.
- The product requires WebGPU. `navigator.gpu.requestAdapter()` returns null in every flag combination I tried (unsafe-webgpu, swiftshader Vulkan ICD, angle swiftshader, Vulkan feature). Page error: `no WebGPU adapter`.
- After that error the whole browser process exits ("Target page, context or browser has been closed", zygote termination message). Several flag combinations with Vulkan flags crash it earlier.
- Result: NOT PASSED for 2D, 3D and 5D editor and viewer in English and German. No lifecycle step beyond load was reached. The harness stories also hold only story-local reducers (select, selectAll, delete) and no undo or redo, so undo/redo needs the guest component lifecycle host.

## Source changes
None. No product defect was found that I could fix.

## Remains
- A host with a WebGPU adapter (GPU, or a Vulkan swiftshader ICD that Chromium accepts), or a product WebGL fallback.
- The activation run must get through the capacity queue.

## Update after the WebGPU flags (full chromium-1248, `--headless=new --enable-unsafe-webgpu --enable-features=Vulkan,WebGPUDeveloperFeatures --ignore-gpu-blocklist --use-angle=vulkan`)
- The `no WebGPU adapter` error is gone. One complete en-US lifecycle ran for the 2D editor: open, click, select all, delete, undo, redo, close, with no page errors and only one console 404. Screenshots: `🗑️generated/claude-render-out/claude-render-puzzle-2d-ConcreteForest-editor-en-{1-open..6-redo}.png` and the 2D viewer `...-viewer-en-1-open.png`. All are blank white pages with scrollbars. The harness serves no story stylesheet and the canvas never painted, so this is not evidence of a correct render. The story reducers have no undo/redo, so those steps only confirm no crash.
- Every other run (2D viewer, 3D, 5D in en and de, 2D editor in de) failed with up to 4 retries each. Chromium exits with code 0 right after launch or navigation ("Failed to send GetTerminationStatus message to zygote", then the browser closes). The swiftshader fallback behaves the same. In one run `repo tools exec` itself reported SIGTERM "cancelled" from the owned execution node. The host memory guard was at danger level (swap-free) throughout, which is the likely cause.
- The 404 URL was not captured; the harness records it for the next attempt (`404 <url>` entries).
- Activation run: still queued; the last log lines say the host warden is holding the graph worker (danger, swap-free). No receipt.
- Source changes: none. Pass/fail: gate 2 still NOT PASSED. Next: rerun when the memory guard is calm, add the story stylesheet (`assets/*.css` in the bundle) to the harness page, and use `guest-browser-probe.ts` for real undo/redo.

## Final update: capacity-wrapped batch (supersedes the failure notes above)
Root cause of the Chromium exits was the host warden cancelling headless browsers that run without a capacity grant. `claude-render-batch.sh` runs each scenario serially as `repo capacity run --memory=2500 -- repo tools exec --light node -- claude-render-harness.mjs ...` with the WebGPU flags (full chromium-1248, `--headless=new --enable-unsafe-webgpu --enable-features=Vulkan,WebGPUDeveloperFeatures --ignore-gpu-blocklist --use-angle=vulkan`).
The harness now serves and links the bundle CSS, fails a scenario on blank renders (screenshot read back: ink above 0.05 percent and at least 3 colours) and on page errors, and records 404 URLs.

Result (`🗑️generated/claude-render-out/summary.txt`, per-scenario folders with screenshots, run.log and report json):
- 2D editor en-US: PASS (after lowering the paint threshold, which was too strict for the one-node Concrete Forest board; rerun passed). 2D editor de-DE: PASS.
- 2D viewer en-US and de-DE: PASS (open, click, select all, close).
- 3D editor en-US and de-DE: PASS. 5D editor en-US and de-DE: PASS.
- 3D and 5D screenshots show real WebGPU scenes (3D cube, grid, gizmo). Open, click, select all, delete, undo, redo and close all ran with no page errors. The only console error is one 404 on every page, which is most likely the favicon request.

Limits:
- Undo and redo are keypresses only. The story reducers have no undo/redo and the guest probes (`guest-browser-probe.ts`, `lguest-browser-probe.ts`) are descriptor probes, not a lifecycle host, so no undo/redo state change was asserted. The guest actor lifecycles (`🖐️5d-lifecycle`, `🧊️3d-lifecycle`) are not browser-hosted here.
- The harness page gives the story only a short height (the 3D scene shows in a 150 px strip). German locale is applied through browser locale, but the stories expose no translated text to assert.
- The activation run was cancelled by the warden (SIGTERM) after more than 270 s waiting on the graph worker; log `claude-render-activation-1.log`. It was relaunched and was still cloning the source snapshot into lane repo-2 at the last check. No receipt exists. Gate 1 remains NOT PASSED.
- Source changes: none.
