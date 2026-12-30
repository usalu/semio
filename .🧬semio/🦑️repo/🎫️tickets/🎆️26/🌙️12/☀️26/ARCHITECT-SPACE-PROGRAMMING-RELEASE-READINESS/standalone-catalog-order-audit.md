# Standalone catalog ordering

The Play `build-standalone` target declares S catalog generation as a dependency and uses snapshot execution. The snapshot front door (`🏗️build/📸️snapshot/🚪️door/🟦️.ts:93–128`) captures the selected run before dispatching its root graph command. This audit did not establish that a dependency generated within that command refreshes the already captured source. The current publisher verifies the descriptor pair and launches standalone directly, without a separate live catalog generation.

`site/🟦️.ts:28–41` then loads the generated catalog at module import and computes `playRuntimeComponentIds()` before driving the release. Programming selects the Architect pane. The last generated authored source row has `dependsOn: []` and `consumes: []`, and the Architect playground has neither app nor guests, so its declared source closure has no explicitly stale peer. At audit time its live descriptor still reports app channel 25 and the existing generated diagnostics report host channel 28, so the existing generated catalog does not admit it; this observation predates any successful current descriptor write.

After the exact descriptor receipt completes and its live pair is verified, a conservative sequence is a separate managed `repo --tool=semio run @semio-tech/s-dev-composition:generate`, followed by verification of the selected Architect closure and channel before capturing standalone. The generator is also an owned script, but this audit did not prove a direct invocation carries the required Original and resource authority. Separate managed generation incurs another graph plan; its cost was not determined. No build or generation was launched.

## Preparation guard

The current Pages publisher waits for a successful managed descriptor receipt and checks the pair, then runs the authored S `generate` target against the workspace. It checks the resulting explicitly declared catalog with the existing deployed catalog/selected component closure readers before requesting a new standalone snapshot. A previously verified cohort can resume at exact export because that path takes no new standalone build snapshot.

A direct owned-script preview was tried and the routing layer refused the missing original invocation. The publisher therefore uses the normal managed target. The neutral workflow test first caught missing preparation (`20261227T082704816Z-84617-fne699`) and now passes (`20261227T082722598Z-85245-duafih`). TypeScript parsing and the real catalog reader passed in `20261227T082722530Z-85246-3mrxmv`; this still reads the currently empty catalog and is not Architect admission. The release coordinator loads the updated publisher only after the actual descriptor succeeds.

The Programming publisher also clears inherited Play development scope and Procedural site selection before starting child commands. The Play Vite config reads both settings independently from `SEMIO_PLAY_SITE`, so either could otherwise select another pane or choose the Procedural builder. The neutral guard was red at `20261227T090357111Z-64596-xs9k8u` and passed at `20261227T090406971Z-64882-53r74j`.

## Current catalog-only dispatch preflight

The authored S generate target in `✏️s/🧑‍💻dev/📋️project.json` depends on generate-stdio-format-claims, observes catalogClosure freshness and invokes the publication script with an issued Original. That script selects the S plus Hub publication and delegates to GenerateScript. GenerateScript renders the same exclude policy and settles both file and recorded input freshness before returning.

`ensurePlaygroundCatalogV1` is an existing in-process owner that selects a registered publication, tests all required output files and original source receipt, and refreshes it with the same GenerateScript if stale. Its observed native dev call is under browser-build, which then also stages a session and runs a separate OS distribution build. The current dev router has no catalog-only entry; the standalone local-site session is not the S generated TypeScript catalog. No lower-overhead public catalog-only Original route was established, so the managed S target remains the verified existing route. This is a bounded dispatch finding, not a claim that graph planning is intrinsic to catalog generation. No producer was launched. Receipts: 20261228T123613558Z-1048-v7wtbg, 20261228T123646239Z-2956-ff8vbp, 20261228T123659618Z-3693-mi2xbo.

## Current catalog and site linkage preflight

At 15:40 the live snapshot producer-grant file remained absent, referenced only by the known dynamic site-grant producer-source function in the bounded prior scan. The current fleet sealed status reported zero blocked and drifted listed entries, so the earlier failed promotion alone does not establish a failure of these next commands. Bun static relative-import scanning found no absent explicit paths in the three S catalog publication files and fourteen Play site files (20261228T154016373Z-86452-oy7s1j); this scan does not cover dynamic imports, aliases or the complete closure.

An actual lightweight Bun import resolved the live registry GenerateScript and Play runBundleSiteScript (20261228T154041505Z-87385-8wiqoq). Neither producer, graph admission nor Vite ran; no new inevitable first blocker was established.
