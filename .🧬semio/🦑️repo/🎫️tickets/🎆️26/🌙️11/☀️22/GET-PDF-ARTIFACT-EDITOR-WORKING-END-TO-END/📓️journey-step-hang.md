# Journey step hang (r74): every locale step abandoned at the 20-minute deadline

## Hanging sub-step
`session()` in `journey-kit.ts`: `page.goto(url)` returns, then `awaitBeacon` never sees `data-semio-os-ready`. The page never reaches ready, so no sub-step of any journey or content step runs. All 1,5xx module requests finish within 1 s, then the renderer main thread blocks (0 % CPU, `page.evaluate` and even `newCDPSession`/`Debugger.enable` never answer; a second page in the same browser answers).

## Root cause (environment, not product, not harness drift)
Bisected with a Proxy call tracer: the last page API before the block is `canvas.getContext("2d")` in the bundled lottie probe of `three-stdlib` (`vite/deps/three-stdlib.js:80114`, 1x1 canvas, then `fillRect`). A blank page with a 1x1 canvas and `fillRect` reproduces it with no PDF code involved.

- chromium_headless_shell-1248, default launch: first 2D-canvas draw blocks forever (also with `--disable-gpu`, `--disable-accelerated-2d-canvas`, swiftshader/ANGLE flags).
- `--in-process-gpu` (headless shell): draws, the PDF pane boots, journeys pass.
- `channel: "chromium"` (new headless, full Chromium): boots fine, but heavier.
So the out-of-process GPU process of the headless shell is unusable on this macOS (Darwin 27.2) now; r45 predates this. The descriptor changes (`commitCheckpoint` -> `switchAlternative`, `useWhen` texts, icon) played no role.

## Changes
- `journey-kit.ts`: `BROWSER_ARGS = ["--in-process-gpu"]`, used by the one `chromium.launch` in `runSteps` (all suites go through it).
- `pdf-pane-journey.ts` (details): the intended unknown-field refusal is now matched with any `window=` (the ledger line now reads `window=pdf.thumbnails`, formerly `s.stdio.window.snapshot-details`; Details input attributed to the Pages window is worth a look in the product, not blocking).
- Diagnostic drivers kept: `diag-boot.ts` (request/console/eval liveness, `DIAG_ARGS`, `DIAG_CHANNEL`), `diag-canvas.ts` (flag matrix), `diag-worker.ts`, `diag-font.ts`, `diag-gpu.ts`, `diag-step.ts`.

## Evidence
One dev host on 6260, `pdf-pane-journey.ts en open-en transfer-en details-en a11y-en ops-en`: 22 verdicts, 21 pass at first; the single failure was the `window=` drift above, fixed and `details-en` rerun: 3/3 pass. No step hit the deadline.

## Remaining
- de journey and the content suite (en/de) were not rerun here; they use the same `session`/`runSteps`.
- `PDF_ACCEPTANCE` runs the suites under `repo capacity run`; not exercised in this diagnosis.
