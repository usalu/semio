# Pages geometry and recovery gate trace — Dec 29

The strict current Pages receipt does not exercise geometry Stop/Resume or a forced opening/recovery error, so there is no corresponding gate selector to confirm or source-proven mismatch that would block a correct candidate. pages-smoke.mjs:677–716 checks ordinary warm and offline reload and healthy library operations; stage-pages.mjs:197–277 requires the resulting healthy evidence, not Stop/Resume or failure recovery. This is a coverage boundary, not a browser verdict.

The controls are mounted in current React source: World3dHost/🟦️.tsx:468 renders WorldMeshLoadingPane and supplies meshLoading through WorldMeshLoadingContext around the scene (lines 823–884). The pane localizes Resume mesh loading and dispatches resumeCancelled (⏳️mesh-loading/🟦️.tsx:26–28,151–152); its owner tracks cancellation and resumption (⏳️mesh-loading/🟦️.ts:61–72). Recovery is not a dead helper: ShellHost/🟦️.tsx:308 supplies libraryRecoveryV1 in library mode; DocumentLibrary/🪝️shell/🟦️.tsx:513,639 makes the stalled/recovery state from actual load faults, and its restored hint helper is used at startup and before reload (lines 275,375,585,601). Actual stop, resume, error and restored recovery outcomes remain unverified in a fresh Pages browser candidate.

No product edits, native build or browser were run.
