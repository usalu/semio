ready to land (all 13 resolved stages re-based onto live at 01:50, queue lines unchanged; H467c obsolete and removed): see per-stage table. Checks: git merge-file 3-way, hand merges, node --check on every .ts/.mjs, JSON parse on every .json. No overlay boot, no tests run.

# RV3 (wave 1203/12): queued stages that could no longer merge onto live

Method: per conflicting file, the stage intent was merged into the CURRENT live file (3-way where the base was found, otherwise by diffing tree vs live and applying only the stage's hunks), the result written into `tree/`, live copied to `base/<sha>`, `bases[path]` set to that sha. Where a stage is stacked on an unlanded stage, `bases[path]` is that stage's tree file (copied to `base/`), as before.

| Stage | Verdict | What |
|---|---|---|
| FR1 | resolved (done first) | `sidecar/ready/🟦️.ts`: kept live `drainGate`, added `attempt`/`attemptsSettled`; resident `host.mjs` and `plan.mjs` token-level 3-way (hold frame kept, live `snapshotPlanRootsV1` kept); 3 json/ts clean 3-way. All 19 files check. |
| H469 | resolved (stack) | Base was H448a's tree, unrecoverable. Now stacked on the resolved H448a5 tree: gates `🟦️.ts` = H448a5 tree + catalog import/port/owners-gate extension; adapters = 3-way over H448a's tree; projection and laws project.json clean 3-way. `bases` for gates and adapters = H448a5 tree shas. |
| L2 | resolved | Base found in `1201/L2/stage/base/<path>` (path-keyed); three files clean 3-way. |
| TO1 | resolved | baseline `🟦️.ts` tree already carried live (U3f) plus TO1: base set to live. baseline schema: live + `loadTimeoutPerCpuMinimum` and the 3 texts. gates `🟦️.ts`: live (K1e/U3f landed, `landUnansweredRowsV1`, stale-implementation guard kept) + `timedOut`, `landTimedOutTestNamesV1`, `host` port, `loadTimeouts` excuse. |
| D1 | resolved (stack) | gate and tests are stacked on R7b (not landed; live gate sha equals R7b base). Base now = R7b tree; D1 tree = R7b tree + diagnostic sink (32-line delta). Lands after R7b (queue `N4,U5,R7c`; R7c is lane dir RB1/R7b, in batch B004626). suites json and project.json clean 3-way. |
| SA1 | resolved | launcher `🟦️.ts`: live `heldStandaloneDirectory` plus the preflight consumption clause; 5 files clean 3-way. |
| N3 | resolved | base unrecoverable for 4 files: applied only N3's hunks to live (entrypoint fixture `check`, catalog `check` operation + `--strict` ops, help fixture rows, `script.ts` `check` door). suites json clean. |
| H445A1b | resolved | edit-health `🟦️.ts`: `awaitHealthyTreeV1` now uses `boundedWaitV1` and keeps live's hard bound (`read()` raced against deadline and cancel, aborted-at-entry). Schema: dropped the now unused `wait.broken`, `defer.waiting`. tests clean 3-way (they carry stage wording). Wait module files stay stacked on H445A0c (shas match its tree). |
| H448a5 | resolved | 7 files clean 3-way; adapters imports kept both (`BUILD_HOST_CAPACITY_POLICY_V1` and owner registry); tests token-level 3-way. |
| H445B | resolved | build-guide.md: stage's new row plus live's reworded capacity row; limits texts clean. Wait tests stay stacked on A0c/A1b. |
| H488 | resolved | base unrecoverable: live uploader + `markOfferedV1` in the expired and root-key-conflict branches; test gets the stage assertion. |
| PS1 | resolved | base unrecoverable: tree minus live-newer hunks; only PS1's three hunks applied (collector owner import, `--owner` doc, watch lifetime/owner end). |
| H481b | resolved | component-pass import line: live storage-gate names plus `cargoProfileOwnerRegisteredV1`; profile `🟦️.ts` clean 3-way. |
| H467c | OBSOLETE | Live already holds the same wiring: materialized-bundle uses `runResumablePhasesV1`, `diskPhaseStoreV1`, `phase-receipts/<generation>`, `sourceClosureDigestV1`, and the disk-store files landed with PR1/PR1c (00:38). The stage would replace them with a competing implementation. Queue line removed; `L11c` after-column rewritten `H479b,H467c` -> `H479b`. The `🧪️tests` delete is dropped with the stage (PR1b conversion stays). |

## Risks
- Nothing ran: syntax/JSON only. First real check is the train's land gate.
- Stacked stages (H469 on H448a5, D1 on R7b, H445A1b/H445B on H445A0c) need a re-base if their parent lands in a different shape (the train's `--rebase` handles it as before).
- H445A1b changes `awaitHealthyTreeV1`'s sleep-error handling: a sleep rejection ends as `cancelled` (bounded primitive), live rethrew when the caller signal was not aborted.
