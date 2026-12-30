# Calendar and renderer rehearsal

The local project-owned development preview was requested through `repo run @teaching/staffage-site:dev` with live source. Its admission remained queued under the capacity guard. The release worker reported no current preview: its remote release failed at an obsolete worker Cargo manifest and the retry could not upload its source snapshot because the CAS returned HTTP 507.

The renderer rehearsal in `renderer-rehearsal.mjs` uses the real Cima Corgo site and production civil-time, solar and lighting functions with the framework's actual scene, frame and software rendering pipeline on its small rig fixture. It checks noon, evening, cloud and night pixels and world-light/shadow propagation. This guarded run was queued for a 1024 MB reservation; it has not yet run. The same renderer check was added to the project solar tests, which likewise timed out waiting for repo test admission. This is a fixture renderer integration check, not a rendered house or browser verification.

Two concrete lighting issues were addressed: at a geometric elevation of −1° the old mapping produced 0.1889 direct intensity and enabled hard shadows below the horizon; direct intensity is now zero and shadows are off while ambient twilight remains 0.2722. A nonexistent local time previously dropped the world light and fell back to the renderer's unrelated camera light; it now uses ambient-only world light while the existing warning is shown. Both revised pure-function cases were executed with the repo-managed Node runtime and passed. The NREL test now actually enforces its advertised 0.1° tolerance rather than a half-degree tolerance.

## Live continuation handles

The project-owned dev preview remains pending in MCP exec cell `g9:136` (target `@teaching/staffage-site:dev`, agent `controls`, live source); no preview URL has been admitted. The solar test in the same cell timed out after 300 seconds. The first renderer rehearsal (`20261230T024403492Z-68767-lqexvk`) was interrupted after over 260 seconds waiting. It was requeued on request as command session `76964`, repo run `20261230T024843061Z-12016-ocz8sj`; it waits for a 1024 MB reservation behind the preview and other jobs. Resume by polling that session, subject to normal admission.

## Continuation 2026-12-30

The original preview cell `g9:136` returned a repository MCP timeout after 300 seconds. A direct HTTP check of `127.0.0.1:6071` returned `ECONNREFUSED`, and the admission query showed no live dev waiter, so a single replacement preview request was submitted as MCP exec cell `g9:188`. It remains pending under the normal capacity guard. Renderer command session `76964`, run `20261230T024843061Z-12016-ocz8sj`, remains in the queue, with no renderer result; it passed 300 seconds waiting, reporting 1024 MB needed and negative headroom. There is no current preview to run the browser feature against. No release build or guard bypass was used.

Latest continuation sample: renderer session `76964` remained queued after 440 seconds; the replacement dev cell `g9:188` was still pending. Host summary reported −3391 MB admission headroom and seven waiters. The release worker reported no current preview or compatible remote worker. Both requests were preserved without duplication; browser and renderer outcomes remain unverified.

## Subsequent poll

Preview cell `g9:188` also returned the repository MCP 300-second timeout, without a ready URL. Renderer session `76964` remained in admission beyond 627 seconds, with no pixels rendered. The model worker used `repo tools exec --light bun` for small stills, but `repo tools exec --help` states that `--light` runs without waiting for machine capacity and is intended for short queries. This rehearsal includes 1536² shadow maps, so it was not run through that capacity-bypassing option under the no-bypass instruction. The queued full-admission renderer run remains intact.

The model worker subsequently measured a single software still with shadow maps at 393,712 KiB peak RSS (~385 MiB). This reinforces that the render is not an appropriate capacity-free short query. At the latest poll session `76964` remained queued after 680 seconds, and a fresh port 6071 check returned `ECONNREFUSED`.

## Renderer admitted

Renderer command session `76964`, run `20261230T024843061Z-12016-ocz8sj`, was admitted after 963 seconds and exited 0. For the slope-cantilever house site the clear-noon, clear-evening and night solar elevations were 63.8005°, 21.0221° and −21.9326°. The actual framework scene/frame/software backend rendered its small rig fixture; 93 pixel channels changed in each of evening, cloudy noon and midnight versus clear noon. Hard-shadow flags were true, false and false for clear noon, cloudy noon and night. This verifies the actual software backend and world-light inputs for those samples; it is not a browser run or a rendering of the actual house geometry.
