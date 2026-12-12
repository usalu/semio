# Retained Process3d Serve Fallback

The 8 December prototype activation receipt exists in the machine products store with five component packages. It is retained evidence and does not establish that the current sources were built.

Direct `repo <os-dev script> serve process3d react prototype` initially attempted activation because the script invocation did not declare the machine state directory. Declaring `SEMIO_MACHINE_STATE_DIRECTORY=/Users/ueli/Library/Caches/semio/state/3f08bbea` and setting `SEMIO_PLUGIN_CATALOG` to the generated catalog let it read the retained receipt and identify all five packages. Instance seeding then failed with `Original native caller capabilities required` before binding port 6222. The raw invocation did not have the issued artifact custody required by the seeding path. No browser proof resulted.

The existing `DEV-PROCESS-REACT-E2E/verify-browser.ts` is a comprehensive Playwright workflow covering component delivery, mesh edits, timeline ordering, placement, import and export, and archive reopen. Its wait wrapper targets port 6022 by default. It requires a running server and should be rerun against the fresh activation when available. A supported owner-only managed invocation may supply custody for retained activation, but its prerequisites and freshness must be distinguished from the full managed launch.

An owner-only managed `repo run @semio-tech/framework-os-dev:dev-process3d-react-prototype --exclude-dependencies --output stream` was started with `S_OS_PORT=6222` and `S_LOCAL_ONLY=1`. It captured a source snapshot and was admitted after 138 seconds of memory capacity waiting. Its one-target plan then waited for the sole graph slice worker already occupied by the full fresh launch. The existing browser wait wrapper was started against port 6222. Neither run has yet produced a server or a browser result.

## Retained browser witness

The queued owner-only run and its watcher were cancelled to free the graph worker. A direct Node Vite run with `--experimental-transform-types`, the authored Process config, machine state and generated catalog served retained products on port 6322. This pairs current host source with retained guest bytes, not a current-source component build. A focused [browser witness](editor-viewer-smoke.ts) used the repository's full Chromium launcher. It opened the initially collapsed Artifact and Inspection panels, selected the demo's Drill Dowel Hole, changed radius from 0.004 and restored it, and observed the mesh change and return. Process was the only bridge automatically observed in that demo; explicit requests for all five projected Process and extension bridges returned HTTP 200. No page errors, failed requests or HTTP error responses occurred. The viewer displayed a mesh and had zero visible spinbuttons.

The `--archive` phase used the command palette to export a 14,562-byte archive and import it into a new surface. No export fault or local provider error was observed. An initial attempt incorrectly opened the editing Actions menu and never invoked export; the palette route resolved that test error. The broader older browser verification also stopped at a stale Window Options selector after passing demo selection, mesh, and camera wheel checks.

A later retained run with the strengthened nonempty-mesh check again exported and imported a new instance, but the reopened-content check timed out looking only for an Artifact tab. The witness was adjusted to also accept a collapsed Artifact button and to open Inspection as a tab or button.

A subsequent retained run with those selectors passed: after editing radius from 0.004 to 0.005, exporting and importing a 14,565-byte archive opened a new surface whose selected drill radius was 0.005 to eight decimal places. The nonempty mesh edit and restore, explicit HTTP checks of all five bridge URLs, viewer mesh and zero-spinbutton checks also passed with no captured page or request errors. Only the Process bridge was observed automatically. The Chromium process closed after the run. This remains retained guest evidence.

## Reproduction on this host

From the workspace root, with the retained prototype activation and browser component files in the indicated machine cache, the direct Vite server was started with:

```sh
SEMIO_PLUGIN=process3d SEMIO_RENDERER=react SEMIO_BUILD_MODE=prototype SEMIO_MACHINE_STATE_DIRECTORY=/Users/ueli/Library/Caches/semio/state/3f08bbea SEMIO_PLUGIN_CATALOG="$PWD/✏️s/🧑‍💻dev/🧩️catalog/🤖️generated" SEMIO_VITE_CACHE_DIRECTORY=/Users/ueli/Library/Caches/semio/state/3f08bbea/b/p/m/vite/process-fallback node --experimental-transform-types node_modules/vite/bin/vite.js --config '✏️s/🧑‍💻dev/🎭️variants/🏭️process/🏗️builder/🌐️vite/🟦️.ts' --configLoader native --mode prototype --host 127.0.0.1 --port 6322 --strictPort
```

The focused witness used the pinned Bun runtime and full Chromium provided by the repository's browser environment:

```sh
SEMIO_MACHINE_STATE_DIRECTORY=/Users/ueli/Library/Caches/semio/state/3f08bbea /Users/ueli/Library/Caches/semio/runtimes/bun/90987a3a16d7db556d886ac3d551e7b6d3edf0a1cf43acaed622e8676be1d12f/bun '.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️01/PROCESS-END-TO-END/editor-viewer-smoke.ts' --archive
```

The current witness accepts an explicit server URL and includes an optional `--workshop` phase. These host-specific paths name existing cache and runtime prerequisites; they do not establish freshness or authorize replacing managed activation.

The optional workshop phase was subsequently attempted against retained 6322. After correcting the Workshop control from tab-only to tab-or-button, it opened the Metal section but timed out waiting for the older fixture's `process3d-workshop.catalog.metal.chopSaw` row. Process was the only automatically observed bridge before that point; all five explicit GETs returned HTTP 200.

The diagnostic showed Metal populated with `metalBandSaw`, `coldSaw` and other rows matching the current extension descriptor and language-neutral fixture; the older browser fixture's `chopSaw` is stale. The witness now uses the current fixture. In one retained context it observed installation of `miterSaw`, `metalBandSaw`, and `diamondSaw`; `sixAxisMill` then fell outside the windowed installed rows. A separate robotic-first context observed `sixAxisMill` installed. Only the Process bridge and its three core WASMs were automatically observed, all HTTP 200; explicit GETs of all five bridges returned 200. The robotic-first full run failed its final network-error assertion because it recorded an initial editor-document HTTP 503 before the application loaded and the machine action succeeded. The cause of that response was not established. All four installation observations are retained-host evidence, not a clean four-catalog run or fresh component proof.

A later deterministic `--workshop` run passed in full against retained port 6322. Separate fresh browser contexts installed `miterSaw`, `metalBandSaw`, `diamondSaw` and `sixAxisMill` without exceeding the installed-row window. Each context automatically observed the Process bridge; all five explicitly fetched bridge URLs returned HTTP 200. The viewer rendered, and the witness recorded no page, request or HTTP errors. Chromium closed after completion. This does not establish a fresh component build.

## Fresh source-cut browser attempt

The combined witness was run against port 6422 after the source-cut component driver reported all five products built. Process bridge and its three core WASM responses returned HTTP 200. The guest logged `original-turn.semantic InvalidValue: original host configuration receiving scope refused`; `setContributions` and `setActiveExample` were refused. The witness failed after 90 seconds waiting for the demo's `Drill Dowel Hole`; no edit, archive, workshop or viewer phase was reached. The refusal literal comes from host configuration phase 4 in `🔌️plugin/👷️job/📨️emission/🏛️host/🦀️.rs`, which combines a native receiving source refusal and call error into that message. This browser result does not identify which underlying refusal occurred. Chromium closed.

A focused native test constructs the four real descriptor contributions and uses the existing 65,536 per-turn/50M lifetime fuel fixture with a constant clock. The initial isolated managed run reproduced the same phase-4 refusal before output projection; this eliminates real-time clock expiration for that reproduction. That snapshot still used the old output cap and generic error. A subsequent direct native rebuild for the preserved-cause diagnostic exhausted its isolated build volume before reaching the test; no diagnostic result came from it. A shared-store managed retry with the corrected output cap and preserved native cause is queued. The test clock and fixture grants do not establish that every browser nested grant is identical.
