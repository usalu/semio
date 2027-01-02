# Draw pattern preview and recovery release checks

The full pinned browser acceptance now requires both pattern preview journeys (English and German) and the forced-custody-loss recovery journey. All child commands must exit successfully before the suite emits its release version and manifest SHA-256 success marker. The original standalone probes remain diagnostic runs. The production Pages watcher accepts only the new full-suite receipt and still checks the exact candidate bytes before installation.

The new orchestration regression reproduced the missing checks before the change (managed run `20270101T051614559Z-67920-23t4k8`). All six acceptance contracts then passed in `20270101T051624919Z-78234-6hed2o`, and the two promotion contract tests passed in `20270101T051703335Z-9894-fhhhph`. The current full acceptance is `20270101T051629459Z-82583-1cwmay`; local Pages promotion is `20270101T051705767Z-11904-4ku9v3`. The prior acceptance and promotion watchers were retired while still waiting.

The browser pattern journey now opens the inspector without first waiting for the canvas image to finish. It verifies the actual two-colour PNG using the Sharp oracle, separately checks the rendered canvas, and applies the pattern through the keyboard. The journey opens the renderer's section row directly and waits for a source on the keyed image before decoding it. JavaScript syntax passed in `20270101T052024242Z-75106-bzar6r`, and the three-way Sharp oracle passed in `20270101T051950835Z-47595-xfk2s5`.

Scene preparation visits document assets in bounded steps, including assets without an image layer. Normal job completion dirties windows when the canvas is mounted. The properties pane is an app-level panel and can otherwise keep its pre-decode projection. The existing mounted panel refresh hook can submit a scoped update, acknowledge it after admission, and leave the canvas and other panels out of the dirty scope. An exact candidate browser run is still pending. No new release was copied into the Pages checkout in this pass.

The 05:19 UTC receipt check found the two producers still awaiting admission. The fleet free-host query reported zero eligible free hosts and the native staging and release watchers stayed active. The Pages manifest still identified the installed preview.

The [renderer and schema audit](pattern-journey-audit.md) confirms the resolved image attributes, the Enter-to-click path, and the exported shape's `attributes.fill` contract. The three release source policy tests passed in `20270101T052048569Z-95960-dwq1e7`. The updated browser journey passed repository file limits.

Draw now wires the mounted properties refresh hook to image scene publication. Two targeted native regressions cover the once-only signal, instance isolation, pending-signal invalidation, and assets that have no image layer. Managed native run `20270101T052147921Z-48627-yikgq0` is queued for verification.

The mounted scene and Draw editor changes passed repository limits with no violations. The mounted test compilation unit was close to its source-size ceiling at 258,384 of 262,144 bytes during that check.
