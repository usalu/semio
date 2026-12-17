# Process3D Browser Acceptance — 12 December 2026

The current ticket's `editor-viewer-smoke.ts` tests a nonempty workpiece mesh, a drill-radius edit and restoration with changed and restored mesh, workshop installation from each of four current catalogs, archive export and reopen preserving an edited radius, stock catalogue, and a read-only viewer. Run with `--archive --workshop <server URL>`. The earlier passing results in `📓️retained-serve-fallback.md` used retained guest artifacts and do not establish current-source behavior.

`process-actions-playback-smoke.json` extracts the initial six assertions from the older Chrome scenario: four demo steps and volume, cursor decrease from 4/4 to 3/4, increase to 4/4, and at least 200 non-background canvas pixels. The prior driver reads it through `SCENARIO_DIR` with `PROCESS_ACTION_PRELOAD=1`; its generated output is isolated under the ticket.

On initial inspection ports 6022, 6222, 6322 and 6422 refused connections. No current-source browser result is claimed until a server is available.

The later 6423 witness in `📓️verification-2026-12-09.md` used Process guest cut `6eaf6d0d818f` with prior activation cut `70be2dbe1363`, independently checked served WASM cores and extension JSON, and passed the combined browser witness twice. It predates the present work. Port 6423 currently refuses connections. The recorded product paths are unavailable because the machine product mount `b/p/m` is empty while `b/p/fixed.dmg` and `image.json` exist. This suggests an unmounted image, not proof the artifacts were deleted. No image was mounted or altered for this investigation.

The full witness accepts a server URL and `--archive --workshop`, and now puts downloads in `🗑️generated/browser-acceptance`. The playback scenario is compatible with the July `verify-process-chrome.ts` driver, using `SCENARIO_DIR` for scenario selection and output, `PROCESS_ACTION_PRELOAD=1`, and the URL in `PROCESS_URL`; run it under `repo capacity run` with an 1800 MB browser reservation. A fresh build or verified source-cut receipt remains required for a current-source claim.

The checkout-local `.cache/b/p/m/browser/prototype` was mounted when checked; `wasm-packages` was empty and its six instance directory trees contained no files through depth 12. It therefore supplies no verified Process guest fallback.

The repository browser launcher was exercised through `repo capacity run` and failed because its Playwright Chromium 1248 executable is absent from the user cache. A separate local-page readiness check succeeded with installed Google Chrome 158.0.8127.37 under the same Playwright and capacity ingress. The ticket witness now accepts `--system-chrome` to use that browser explicitly; the original repository-selected Chromium remains the default. This check did not contact the application.

After the repository doctor remounted the machine products image, the Process module receipt under cut `6eaf6d0d818f` reported the same 317,140,853-byte component and SHA-256 `e99553078942e0dd2b5aafff62b5b0fa2eaef86d60176cf53fea3f2852528ad4` recorded in the earlier report. Comparing its 23,676 recorded source rows against the live checkout found 520 differing rows, including Process editor configuration, workpiece, step commands and artifact panel. This component predates the current source and cannot establish current behavior. The activation cut `70be2dbe1363` recovered, while the separate nested persistent development image remained unmounted at the first check.

A retained preview using the recovered `6eaf6d0d818f` modules and `70be2dbe1363` activation was queued under `repo capacity run`, then cancelled before admission to prioritize the fresh build. No new retained browser result was produced.

The current artifact tree uses `process3d-play-document.tree`, not the retired flat `process3d-play-document.stock` section; the witness was updated. Source renders the tree and its nested containers initially open, with selectable leaf rows labelled `Piece N` and `aria-selected` supplied by the UI tree renderer. The witness now selects a visible leaf and asserts its selection before selecting the demo drill. Current source retains the four-step demo, `Radius` label, workshop catalog IDs, workpiece IDs, 4/4 Steps status and archive commands. The old playback scenario's fixed volume is an expectation requiring the live kernel to confirm. These selector changes are source-audited, not browser-verified.

From the repository root, the prepared full witness may be launched after the server is ready with:

```sh
repo capacity run --memory=1800 --cpu=1 -- repo tools exec --light bun -- '.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️01/PROCESS-END-TO-END/editor-viewer-smoke.ts' --system-chrome --archive --workshop http://127.0.0.1:6022/
```

TypeScript 5.9.3 `transpileModule` reported no syntax diagnostics for the two browser scripts. In captured source snapshot `aa1da1aacf86`, the artifact tree, workpiece, inspection and demo DSL files byte-matched the live files at inspection time. These checks do not prove the entire component's freshness or execute the browser scenario.

## Isolated current-main preflight

A loopback Vite preflight on port 6024 used the ordinary warm prototype products, HMR disabled, with the current main Process guest but older activation and extension artifacts. Before Chrome started, the served canonical receipt returned HTTP 200 and raw component SHA-256 `3526561f85926a20dab38f6a8907de9c00652ff069afbb79df42344e017a1640`, matching the current staged main guest. This is mixed-artifact diagnostic evidence and not a five-plugin current-source acceptance.

Chrome was admitted by `repo capacity run` with a 1,800 MB reservation. Vite returned HTTP 500 because `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🏗️dock-assembly/🟦️.ts:17` destructures `sessionRef` twice. The smoke timed out waiting for the Artifact button before any archive, editor/viewer or guest receiving-scope check could run. The duplicate is also present in the b4 retained cut. The isolated Chrome and Vite processes were stopped; the ongoing managed build was not changed.

After the live ShellHost duplicate was repaired, a fresh isolated Vite instance again served the expected current main hash. The second Chrome launch did not start: the broker reported 1,574 MB spare for the requested 1,800 MB while active compiler growth held reservations. The queued smoke and its own Vite were cancelled so compiler staging could proceed. The original captured b4 source remained unchanged; no post-repair guest receiving-scope result was obtained.

## Isolated preflight after ShellHost repair

The warm prototype products root was served at loopback port 6024 with the live Vite config and HMR disabled. Vite bound successfully but dependency scanning reported that `Interpreter/🚚️surface-scene-lanes/🟦️.ts:7` imports `sceneOverlayLaneText`, which is not exported by the framework package; a framework source scan found no definition. Chrome was requested under the 1,800 MiB capacity gate, but remained queued behind the newly running normal Process launch. The queued witness was cancelled to preserve that launch’s priority and the isolated Vite process was stopped. No Chrome session started; contributions, editor mounting and archive behavior remain unverified in this preflight. The products were mixed-generation and could not establish full current-source acceptance even if the browser had opened.

After the live renderer overlay repair, a fresh isolated Vite instance started on 6024 with HMR off and served the current Process receipt SHA `3526561f85926a20dab38f6a8907de9c00652ff069afbb79df42344e017a1640`. This is still a mixed-artifact preflight. Chrome did not start: the broker reported a 2,118 MB shortfall for its 1,800 MB request with other work ahead, including `workspace:components`. The queued browser and this Vite instance were cancelled to preserve the managed robotic iteration; no guest scope, editor or archive result was obtained.

## Repaired-renderer mixed preview

The warm mixed prototype preview on 6024 served the expected Process receipt (`3526561f85926a20dab38f6a8907de9c00652ff069afbb79df42344e017a1640`). The first Chrome attempt saw outdated-optimized-dependency 504s while Vite discovered and rebuilt dependencies in its dedicated `process-preflight-6024` cache; it was stopped. A subsequent stabilized-cache attempt had no 504, reached the Process actor and displayed its document tree, but all four extension descriptor URLs returned 503. Default demo loading failed in `selected-file-operations/🟦️.ts:121` with an undefined `claim` receiver, and no Piece row appeared. The witness was stopped before the archive or viewer phases. Its live HTTP error logging was added so future failures retain exact URLs. Full diagnostic output: machine run `20261212T232244958Z-7703-7fhwzy/output.log`. Chrome and the isolated Vite were stopped to release capacity. This is mixed-generation diagnostic evidence, not current full acceptance.

## Mixed activation extension 503

The isolated mixed-artifact preflight returned HTTP 503 on all four extension descriptor routes. The Vite extension guard accepts a source-owned extension only when the activation receipt row binds the current module digest and its installed extension metadata and files match that committed generation. A read-only descriptor-byte comparison showed that the installed concrete, metal and robotic descriptors differ from their current warm module descriptors. The wood descriptor still matched its older installed copy, but this alone does not establish which of its guard checks failed. The activation receipt and installs predate the current component publications, so the 503s are mixed-generation diagnostics rather than evidence of a current module build failure.

The ordinary unpinned React launcher checks component source freshness before building; if all selected modules are current it can skip component drivers and therefore needs no default emitter rebuild. It checks current module and support digests against the old activation receipt and, when changed, runs ActivationScript. Activation collects healthy session components, publishes extension installations and then publishes the activation receipt before serving. Process3D is not in the stronger required-boot list, so verify the resulting count and every extension route: stale extensions may be excluded. If a selected module is stale, its component driver revalidates the default emitter and can rebuild it.

## Managed five-component Chrome acceptance

The managed Process3D launcher activated all five components and served port 6022. After an admitted Chrome prewarm, the current main component receipt and all five bridge endpoints returned HTTP 200. The editor displayed the Process tree and selected a Piece; changing Drill Dowel Hole radius from 0.004 changed its nonempty workpiece mesh, and restoring the radius restored the mesh. In a separate run on this same managed publication, Workshop installed wood `miterSaw`, metal `metalBandSaw`, concrete `diamondSaw` and robotic `sixAxisMill`. That run later stopped in its archive witness before its final aggregated browser-error assertion.

A strict editor/archive/viewer rerun without Workshop passed with exit 0. It exported a 14,666-byte archive, restored the original edit, imported the archive into a distinct surface session (1 to 2), verified its nonempty mesh and the exported modified radius, and showed stock, timeline, inspection and stock catalogue. Viewer showed a nonempty workpiece and zero editable spinbuttons. The final page-error, console-error and failed-request lists were empty. Chrome ran under a 1,800 MB admitted capacity reservation.

The ticket witness was updated to select current accessible Piece treeitems, restore an expanded parent when selection collapses it, reopen Inspection after export, and locate the reopened document tree in its actual dock rather than under the surface element. Earlier witness runs failed on the old selectors; they do not count as passing acceptance.
