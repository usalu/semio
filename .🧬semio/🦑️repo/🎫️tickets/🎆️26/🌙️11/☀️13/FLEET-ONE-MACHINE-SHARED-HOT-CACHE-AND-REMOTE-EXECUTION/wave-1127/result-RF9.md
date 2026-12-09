ready to land: AP1d2 and SC2s4 (queued at head, precheck OK). NOT ready: SR2k (removed from the queue, needs a redesign onto live's pinned-implementation approach).

# RF9 result (12/08), batch B013717 refusals

## AP1d2 (/Users/ueli/semio-wave-sp/1207/AP2/d)
- Cause: the staged `land/🟦️.ts` was built from a land file without AP1a2's `observe` diagnostic (read-back reason `read back: <sha12> <n> B, inode, mtime`), although stage.json recorded live's hash (f5c9930c) as base. Landing it would have dropped `observe` from live and the AP1a2 read-back test (`🔁️read-back`, "keeps both, and refuses an edit that removes the landed hunk") expects it; the refusal text turned into `missing-placeholder:apply.verify-failed:observed`.
- Fix: tree `land/🟦️.ts` re-derived as live + only the `tolerateLanded` hunks (doc, parameter, skip line). Now `live -> stage` differs only by those three hunks. flow, batch and the read-back test were already live + AP1d2 only.
- Proof (foreground): `repo stage typecheck` passed (58 files); `repo stage test` read-back 3 pass, `land/🧪️tests/🟦️.ts` 78 pass, 0 fail.
- Queue: AP1d2 first (AP5a depends on AP1c2,AP1d2). Precheck: AP1d2 OK.

## SC2s4 (/Users/ueli/semio-wave-sp/1204/SC2/s4)
- Cause: its own new test expected the typescript lane of the cargo edit-health proof as `{files:[],directories:[..]}`; live's `editHealthCargoScopeV1` (unchanged by the stage) emits `above:false` there too. Test wrong, not code.
- Fix: expectation now has `above:false` on the typescript lane (the claim "unchanged by the shared selection" is exactly live's output).
- Proof: `repo stage test` of `📋️used/🧪️tests/🟦️.ts` 2 pass 0 fail; `repo stage typecheck` passed. The read-back red in the cumulative run was AP1d2's (above).
- Queue: after AP1d2, SR2k slot. Precheck: SC2s4 OK.

## SR2k (/Users/ueli/semio-wave-sp/1206/RS75/SR2k): not ready
- Typecheck refusal cause: stage `closures/🟦️.ts` removed `requireCurrentGraphClosureImplementationV1` while live (since the stage rebase) had added one more call in `retireBuildGraphOptionalGroupsHeadroomV1`; merged cleanly but left the call. Fixed by removing that call, rebased closures, observation `.mjs/.d.mts` and fixture; `stage typecheck` then passed (48 files).
- Then live moved again (peers landed the pinned-implementation design: `implementationPinnedV1()` in 30+ library files plus new tests, `sourceInventoryLoadFailureV1`, `refuseBuildV1` imports). The stage (older design: delete the restart-required guards) now conflicts with live in Store, `📋️data/📥️load`, `💾️storage` mjs and the data tests (real semantic conflicts, not line conflicts). Dropping those four files cascades (59 typecheck errors incl. `📥️load/🟨️.d.mts` drift, owner-checkpoint tests, owner-isolation test import).
- Decision: SR2k is superseded in intent by live's pinned approach (the guards are no-ops when pinned). Removed from the queue; stage dir left in its current, inconsistent state (4 files dropped, backups in the RF9 scratchpad only). Dependents still naming it: LR2b (`LP1b,SR2k`), RT1h (`RM1k,SR2k,GP1a`): their owners must drop the dependency or restage. A redesign would need to remove live's pinned checks and tests in all those files (new lane).
- Two tests of the stage (`closures/🧪️tests/🔢️batch`) fail on an AST scan with `Received value must be an array type` (bun on both stage and the same live code); not examined further. The census test could not run (overlay `st-SR2c` mount EBUSY).

## Notes
- Precheck takes 3-6 minutes now (queue ~360 rows). Peer broke the live repo CLI for ~3 min (duplicate `refuseBuildV1` import in `🕸️graph/🧮️derived-nodes/🧩️closure-kinds/🟨️.mjs`, fixed by the peer).
- Foreground commands over 180 s are moved to the background by the harness; I waited on them with file monitors inside the turn.
