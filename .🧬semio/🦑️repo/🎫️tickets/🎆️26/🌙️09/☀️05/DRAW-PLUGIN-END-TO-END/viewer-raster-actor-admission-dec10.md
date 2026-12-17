# Viewer Raster Actor Admission, 2026-12-10

The held Chromium ingress run dispatched one 254-character PNG data URI as chunk 0 of 1, and its direct actor dispatch completed in 39 ms. The layer count remained one after 60 seconds. This is a red mounted acceptance observation, not proof that decoding ran or completed. The held artifact predates the live PNG sample batching change.

The host file-open effect invokes dispatchDirectBrowserActorCommand through the direct actor path. Its action mailbox rejects the promise when the actor result has outcome rejected, so a thrown actor rejection cannot explain this completed dispatch. The mailbox resolves guest-applied; this establishes acceptance only. The result can carry host effects, and importImage is a registered resumable job whose decoded image and layer are published later. Its Work stages include image-decode, image-samples and image-publication. The existing native admission fixture directly drives Work and does not exercise mounted typed dispatch or scheduling. The one-chunk payload has the expected data URI prefix and fits image import validation; the envelope contains extra chunk metadata, which the default FromValue derive does not deny.

The next held diagnostic must capture the actual BrowserActorActionResultV1 outcome, mutationCount, hostEffects and historyPatches lengths and decoded effect kinds at dispatchDirectBrowserActorCommand, and then the job operation id, progress stage, terminal fault or completion. This separates a guest-applied fault effect from a job that stalls or never schedules. A no-layer observation alone cannot justify changing validation, publication, or scheduler behavior. Retest against the freshly built guest containing sample batching before attributing the old stall to current bytes.

Paths: host document-load-effects/🟦️.ts; spawned-session/request-service-operation/🟦️.ts; browser-bundle/action-handoff/requests/🟦️.ts; Draw editor commands/import-image/admission/🦀️.rs and its tests. The exact held report is under 🗑️generated/performance-dec10/fresh-viewer-current-ingress-escapes-en/report.json.

## Opt-in probe

The ticket journey now instruments the direct actor result and decoded effect kinds, plus main-session operation completion and progress, under IO28_RASTER_INGRESS_DIAGNOSTICS=1. Data is bounded to metadata and excludes image payloads. Package re-export copies are passed through without trying to attach source-owner anchors. Normal runs retain their existing behavior.

The focused test passes 2 cases and 51 assertions on raw source, Bun output, and Vite transformWithEsbuild output, including the duplicate package re-export. This validates transformation and syntax, not mounted delivery: the former host at 127.0.0.1:6066 was unavailable and no browser or host was launched. Operation subscriptions are best-effort host channels and an absence of their events is not itself proof of a stalled job.

## Probe anchor after selected-file custody

The added exact-owner guard changed the file-open plugin check. The previous probe failed to attach (confirmed red by the existing focused test); the updated guard anchor supports both the original and expanded conditions and records whether the actor and plugin owner match. The focused raw, Bun and Vite/esbuild source tests pass (2 tests, 51 assertions). The actual 127.0.0.1:6066 Vite transformed file returned HTTP 200 and all six file-open markers attached; the resulting JavaScript passed a syntax transform. No browser was launched and the journey and raster fixture files were not edited.
