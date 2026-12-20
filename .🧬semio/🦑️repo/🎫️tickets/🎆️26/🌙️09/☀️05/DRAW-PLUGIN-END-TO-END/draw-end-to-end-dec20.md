# Draw End-to-End Verification

## Changes

- The publication fixture now includes the dedicated add-layer tool roster. The audit reads compact Rust declarations as well as spaced declarations and proves that removal of each of the 40 declared publication routes is refused.
- The browser command helper can return a zero-argument command row without executing it. The import-edit-export browser journey uses that route for SVG import and the existing form route for PDF export.
- The PDF cross-reference regression now uses the writer's actual buffer type, keeping the byte-for-byte comparison under strict TypeScript checking.
- The repository tool registry exempts only the exact uv version identity probe under explicit light mode. Managed uv runs and installations still require admission.

## Verified

- Draw example discovery and `repo examples verify draw` passed. The TypeScript demo-session case passed within the 567-test group.
- The publication audit passed for 40 routes, 44 refusal cases, 69 Ajv field-patch cases and the independent React Scheduler check. The utility policy passed 1 test and 23 assertions.
- All four browser helper tests passed, including the recovered command row. The launch catalogue route passed its Ajv/TOML check. The browser acceptance PDF oracle passed 5 cases.
- The standard package run passed the 567-test group and the earlier admission and I/O checks. It stopped at the PDF test's managed uv launch waiting for host admission. Running the same PDF tests with the original PDFium 5.15.2 binary wheel through the registered Python tool passed 16 tests and 458,405 assertions, with the original pixel assertions. The pinned wheel was staged for verification using the ticket-local preload. Strict TypeScript checking passed after the PDF buffer type correction.
- The remaining package groups were checked separately. SVG writing passed 10 tests, font outline passed 12, scene text passed 62, and affine and completion each passed 1. The owned-export suite passed 4 tests, including independently checked native and TypeScript capture fixtures.
- The repository tool registry validated 36 tools against its current schema and cross-references. The native uv regression and installed binary still require a build.

## Remaining acceptance

- Native Draw check and tests, the wasm32-wasip2 guest build, and the fresh descriptor pair and registry verification have no successful end-to-end verdict. The Draw graph source producer ran, but the latest sealed repository graph read refused the missing Rust partition and the fresh graph request timed out. Native check retries were held at machine admission. Fleet fallback reported insufficient eligible headroom and later timed out on the selected worker.
- The React playground request was held in its generated-source stage. Port 6064 refused the connection and the registered serve list was empty. Cached historical browser artifacts and their held source tree were absent, so no browser journey was counted. Three duplicate OS MCP helpers were gracefully stopped, but their supervisor immediately recreated them and the admission pressure continued.
- The open ticket has native and browser details in [runtime discovery](runtime-discovery-20261220.md), [UI validation](ui-validation.md), and [infrastructure admission](draw-infrastructure-admission-dec20.md).

The later single-job retry reached the warm Cargo lane and then queued for 1,136 MB (managed run `20261220T012950389Z-97347-fehliz`). Direct requests to g1-m21 and g1-m22 both returned exit 2 because neither had a ready checkout. Completion also passed the package's strict TypeScript flags. The staged PDFium wheel was removed after verification; the preload input and reports were retained.

## Follow-up verification

- The production guest is `semio-hub-draw-component` in the Hub workspace. Its dedicated React-independent gate is `repo run @semio-tech/draw-plugin:guest-instance-check`. The selection plan passed Cargo manifest and TypeScript import preflight, then reached the live graph service under session 11281. The dry run needed 2,048 MB to plan the selected slice and was cancelled while waiting to avoid adding demand ahead of the live build. There is no guest execution result.
- The current tracked component descriptor passed the owned opening contract, independent Ajv validation and the SQLite mounted release-policy checks for both Editor and Viewer. Run `20261220T013319162Z-9692-mpvxl9`. The internal activation kind and surface dialect deliberately differ. Discovery adds the published surface dialect to the activation catalogue, as it does for CAD.
- The existing source-attested Viewer browser journey covers en/de role switching, a shared document and space, bitmap paint, zoom and return to Editor. Its current neutral zoom fixture passed all four cases against the JavaScript helper and Python fractions. The two live browser locales still need the fresh component to serve.
- A production WASI build request for `semio-hub-draw-component` was refused by the fleet scheduler because no eligible worker could reserve 4,096 MB. Run `20261220T013208754Z-6190-8pfre0`.
- Doctor identified the orphaned Worker Status wrapper that retained a 1,024 MB grant. Its parent and command identity were verified before graceful termination. The old graph host then reported its own generation supersession and exited; the new host answered protocol status. An earlier repository installation took the freed capacity. The original Draw Rust check and playground stage were confirmed live in the admission queue after the handover.

## Local launch advanced

- The original React launch completed its generated-source stage, received its outer 1,024 MB grant and reached the catalog stage. The catalog worker entered admission for 1,792 MB. It has not yet started a listener on port 6064.
- The previous native Draw check obtained its 1,136 MB reservation after 506 seconds, then Cargo rejected duplicate job options from the managed limit and the supplied short flag. The corrected single-limit retry entered the warm lane as run `20261220T013929517Z-25346-dohtc2`. The repository job-argument normalization fix is being verified separately.
- The idle graph host reported zero requests in flight before an owned graceful stop, which released its grant. Fleet machine g1-m15 appeared ready, so a targeted WASI request was started as run `20261220T013647080Z-20643-d81l47`. It was observed waiting in its local Cargo lock-preparation probe, so no remote artifact is yet verified.
- A direct frozen Cargo metadata query completed for the current Hub workspace and returned the production `semio-hub-draw-component` member among 365 workspace members. The reachable remote cache and the locally empty product store yielded no verified source-matched retained guest.

Catalog stage worker 26375 subsequently obtained its reservation, refreshed the catalogue across 75 plugin crates and 158 playgrounds, and staged one Draw plugin. The same launch moved to generated-stage worker 34518, still waiting for its 1,792 MB grant at the last observation. The source change that moved Cargo job normalization before launch is recorded in the infrastructure report. The official regression route’s snapshot hit a missing storage restore module before running the native test; the live storage opener now defines restoration in its parent module.

Installed Chromium 1248 passed a live Playwright prerequisite smoke test on this host. With the Draw acceptance flags, the browser obtained a SwiftShader WebGPU adapter on loopback and rendered RGBA [0, 255, 0, 255] in its canvas. Run `20261220T014450731Z-42262-vzqve5`. This did not load Draw. The focused Cargo jobs harness was cancelled when registered rustc required a 3,584 MB admission; it produced no native result and its output directory was cleaned. The harness input remains in the ticket.

A native fleet check directed to g1-m11 first refused before dispatch because g1-m10 had no live replica source cut. The existing daemon subsequently published a cut with 23 cursors and an observed age of about 4.5 seconds. A new g1-m11 native request was submitted as run `20261220T015321237Z-63227-bydgg3` after that state change. No daemon handover or manual cut update was needed. The original local Draw launch, native check and g1-m15 WebAssembly request remained live.

## Current blocked state

- After the live cut recovered, the g1-m11 native request reached cache health verification and exited with HTTP 503. The standard remote-cache status command independently returned HTTP 503.
- The g1-m15 WASI build exited after 900 seconds plus 180 seconds of grace in local pin and lock preparation. It supplied no compiled component and released its claims.
- The active local native worker 25346 had waited roughly 916 seconds for 1,136 MB. The active playground stage worker 34518 had waited roughly 766 seconds for 1,792 MB. Host spare memory at observation was 1,067 MB and the served-app list was empty. These jobs were retained. Repo Doctor proposed no safe repairs.
- Remaining acceptance is a successful fresh native check and tests, a WASI build and published descriptor pair, and real Editor and Viewer browser journeys in English and German.
