# accept-release-norms reconstruction (2026-12-16)

No trace of the lost code existed (git history, snapshots); reconstructed from the contract `release-acceptance.test.ts` / `.json` and the design notes `PLAY-NORMS-EXACT-RELEASE-ACCEPTANCE.md`, `PLAY-ACCEPT-RELEASE-NORMS-REVIEW.md`.

## Changes
- `🏢️semio-tech/🎡️play/🔨️modules/📦️site/🟦️.ts`: `cancellable` is generic; `runBuildScript` returns the cohort digest it published; new `verifyPlayPagesV1(context, pages)` (catalog render equality + `playModuleCatalogFindingsV1`), shared by `runVerifyScript`; new `runAcceptReleaseNormsScript` = `runBuildScript` -> `withPublishedPlayPagesV1(..., cohort)` -> `verifyPlayPagesV1` -> `runHeldNormRoutesV1(context, pages, "snapshot")`.
- `…/📦️site/📜️script.ts`: `AcceptReleaseNormsScript` registered as `accept-release-norms`.
- New `🏢️semio-tech/🎡️play/🔨️modules/🧪️e2e/📦️release/🛣️norm-routes/🟦️.ts`: `runHeldNormRoutesV1(context, pages, source)`. Binds the held Norm module source lists (from the module catalog, `🧾️sources.json` per module) into a source cut via `🌳️source`, checks it before and after the browser (`snapshot`: build source held by this Original via `assertPublishedHeldBuildSourcesV1`; `live`: checkout), serves `pages.root` with `servePublishedPlay`, runs the 60-route suite as `bun test` child via `runOwnedCommand` (env `PLAYWRIGHT_BASE_URL`, `PLAY_E2E_RELEASE_ORIGINS`, browsers path; held reader signal + invocation signal for cancellation, streamed progress), bilingual failure message, servers closed in `finally`.

## Verification
- Live tree, bun directly: `release-acceptance.test.ts` 5 pass / 0 fail (includes the Bun.build link of `🟦️.ts`, which resolves the new module).
- `repo test-file` fails the first test only because its journal-based snapshot is stale on this replica (it still holds the pre-edit `📜️script.ts`); no physical-listing option is exposed there. No full typecheck run.

## Open
- Target `test-release-norm-routes` (project.json ~1187) points at `🧪️e2e/📜️script.ts test-release-norm-routes`, which is not registered; that script was also lost. `runHeldNormRoutesV1(…, "live")` is the body it needs (wrap in `withPublishedPlayPagesV1` like `TestReleaseScript`).
- Source-cut selection filters modules by `/norm/` in the plugin id; confirm against real plugin ids at the first run.
