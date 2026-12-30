# Saved opening progress

The 8fee fresh archive replay completed in 111.7 seconds with 97,412,063 observed native work units; the separately observed browser was still opening at 60 seconds. Its reported total grows during replay, so it is neither a stable percentage nor a count of records. This does not satisfy the existing 60-second performance expectation.

Live ShellHost now presents observed units without inferring completion from a transient equal total. Progress from a retired or aborted session is ignored, and late counts or drawing cannot recreate an already closed opening. The focused `opening-handoff.test.ts` passed two tests. The React presentation test was adjusted, but not run here.

The pinned 8fee renderer has a different mounted path: `document-event-messages` wraps `loadAppFolderArchive` at lines 179–196 and drops its fourth progress callback; `documentArchivePorts` forwards ordinary archive status into a history projection; `BrowserDocumentOpeningV1` reads that projection as a determinate fraction and already offers cancellation. A correct pinned application must carry the actual `transfer` versus `load` phase and owner validity through that projection: transfer may use its byte denominator, while native replay must show observed work indeterminately. Simply forwarding replay `completed/total` would falsely indicate completion. This is a proposed integration, not an applied or browser-validated patch. The live opening gate now invokes the existing owner-matched session abort and close, and ignores a late failure after cancellation. A focused React cancellation test was added, but the governed Vitest run was stopped before results to avoid a prolonged test discovery; browser verification remains required.

## Pinned overlay prepared, not applied

`📜️pinned-opening-progress-overlay.mjs` verifies the three exact input and output SHA-256 values and transforms only in memory. It connects the existing mounted adapter callback to the owning history projection: transfer uses its byte counts; replay reports the actual completed work count with an indeterminate bar because its total grows. The generic projection also serves other loads, so the transfer text uses neutral numeric counts. Current archive/session ownership and abort state gate both the adapter callback and projection. Existing Cancel and close code is unchanged.

The focused `🧪️pinned-opening-progress-overlay.test.ts` passed: it checks source-hash rejection, parsing of all transformed modules, projection values for transfer and expanding replay totals, and stale/aborted projection callbacks. This is not a full typecheck or browser test and the pinned files were not written.

The live React test was rerun from its exact test directory with a single Vitest worker. It failed before executing tests because live `🗺️WorldTerrainLayer/🟦️.tsx` imports missing `./📏️measure/🗂️store/🟦️.ts`; the separate state test passed.

## Live test dependency follow-up

The missing terrain store reappeared in the shared tree during inspection, along with `📏️measure/🛤️path/🟦️.ts`; neither was edited here. The exact one-worker Vitest retry passed that import but failed during module loading on the absent `📏️measure/📋️csv/🟦️.ts`. The same panel also imports currently absent `📈️profile/🟦️.tsx` and `🗣️words/🟦️.ts`. These are a larger actively changing terrain feature cohort, not a single moved store. No React tests executed. A temporary attempted module mock did not unblock the suite and was removed.
