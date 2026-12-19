# Host Commitment Leftover Blocks Every Later Birth

## Root cause
`withDarwinHostCommitmentV1` demands an absent target. A killed birth leaves its directory behind (image.json, fixed.dmg, receipt, maybe a mounted `m`), and for 2 of 3 situations nothing retired it:
- Child commitment (`birth/🛠️setup.ts`, funded Darwin compiler lane) passed no `leftover` at all, so any existing child directory failed `requireAbsent` forever.
- Parent commitment (`birth/🏪️parent.ts`) retired only empty or anchor-less directories; a dead birth that already wrote `image.json` or `fixed.dmg` was kept forever.
- The refusal was a bare `Error`, rendered as `Internal error ... (reference 0450c6a0)`.
- A dead birth that got as far as the `bound` event also left a bound ledger row for the same target digest; the reaper never touches bound rows and the retry check throws, so retiring the directory alone would still not have unblocked the retry.

The stack (`requireAbsent` called at line 99) is the post-leftover check, reached by both callers; the child path (no leftover) is the certain one, the parent path when an image was written.

## Fix
- `birth/♻️retire/💀️birth.ts`: `retireDeadCompilerBirthV1` returns `retired|mounted|held|published|kept`. Retires (remove empty, quarantine and dispose populated) unless an image is mounted at `m`, a live lease holds the image or mapping resource, a lane lock or open file uses it, or it carries the proof of a finished birth while its custody rows are published. Both callers use it; `leftover` is now required.
- `host/🧮️commitment/🚧️refusal.ts` + schema `$defs.Refusal`: `HostCommitmentTargetRefusedV1`, bilingual, names path and reason; registered as typed refusal `host-commitment-target` in the progress schema, so it renders without the internal-error prefix.
- `host/🧮️commitment/♻️abandoned.ts`: `own.absent` releases the bound own-target row (with its backing) once the target is proven absent.

## Tests
- `birth/🧪️tests/dead-birth.{json,test.ts}` (vector table, SQLite oracle, real directory), replaces `leftover.*`.
- `commitment/🧪️tests/🟦️.test.ts` + `🔣️.json` (mounted-leftover row, bilingual refusal), `♻️abandoned.test.ts` (own bound row).
- typed-refusals test sample.

## Not covered
A committed, mounted parent whose idle lease rows were swept still reaches the fresh path and is now refused as `mounted` (clear text instead of internal error); re-registering its custody before recovery is a follow-up.

## Follow-up: orphaned funded child fails the native stage (g1-m13, 22:20)
Error: `Exact original parent child allocation required: no funded child at …/p-16c1… below …/p/m`, thrown raw as `Cause:`.

### (a) Did the dead-birth fix cause it?
No. The reaper release touches only the account host-commitment ledger (`~/.semio-host-commitments`), never the parent's cleanup journal that holds the child allocations. `retireDeadCompilerBirthV1` only removes or quarantines an unmounted, unheld directory and refuses a mounted one without touching anything. The state (a child at `<parent>-<hash>` in the kernel roster, no journal allocation) is a birth or retirement that stopped half way, which my fix only made reachable further (births now get past the commitment).

### (b) Who threw it
`verifyPersistentManagedChildrenOnceV1` (`🧹️cleanup/🎛️command/🟦️.ts`, run by the persistent parent's strict recheck, i.e. before any birth). For a roster row the parent does not fund, `unfundedChildDecisionV1` returned `foreign` only when the image was attached now, else `other`; `other` + transient message = recorded as a concurrent change, retried, and the last attempt rethrew the raw error (the `orphanNotice` path only covered `ENOENT`). So a child whose image was no longer attached by the time of the check, or any attached no-allocation child, looped the stage forever; an attached one was refused as a foreign mount although it is the parent's own leftover. The tests and corpus (`🔣️.json`, python oracle) already specified `orphan`, but `🟦️.ts` had none of `retireOrphanChildV1`, `sweepOrphanSiblingDirectoriesV1`, `verifyChildRowsV1` (the source was older than its tests).

### Fix (`🧹️cleanup/🎛️command/🟦️.ts`)
- `unfundedChildDecisionV1(error,attached,live,final)` adds `orphan`: "no funded child" with nothing holding it, attached or (on the final attempt) detached. A live user stays `live`; duplicate or bare allocation refusals on an attached image stay `foreign`.
- `retireOrphanChildV1` (detach through the guarded image detach, refuse while anything stays mounted, remove the exact `<parent>-<hash>` sibling) and `retireOrphanChildOfRosterV1` (real ports; a child that cannot be detached becomes the declared bilingual `NativeStorageForeignMountError` refusal).
- `sweepOrphanSiblingDirectoriesV1`: once per process and parent, removes hash-named sibling directories that the journal does not fund and that are older than `orphanSweepAgeMilliseconds`, unmounted and unleased (covers the unmounted leftover).
- `verifyChildRowsV1`: the verify loop extracted with injected ports so it is testable; the production function now calls it.

### Tests
- `🧹️cleanup/🎛️command/🧪️tests/🟦️.ts`: 11 pass (decision corpus with python oracle, retire, sweep, verify loop).
- `💾️storage` folder: the same 22 failing/pass lines as with the HEAD version of the file swapped in (pre-existing failures incl. `parent observation changes after body`, `reader close failure is reported`, `body and close failures are both retained`, `closed reader with live writer`, Darwin-only backend, unsupported reverse transition); no new failure.

## Follow-up 2: the orphan decision never fired on the real refusal (g1-m13 23:04)
### Root cause
The only throw site of `no funded child` is `readNativeStorageMountedChildV1` (`💾️storage/🟦️.ts:358`); the other callers (`readNativeStorageCommittedMountedChildV1`, `🧱️fixed/🟦️.ts:215/228`, cleanup line ~293) first require exactly one journal row for the directory, so they cannot raise it; the verify loop in `🧹️cleanup/🎛️command/🟦️.ts` is the only path that meets an unfunded sibling. It threw because it classified the refusal by regex on `error.message`. The real error is a `RepoErrorV1` whose `message` is a machine line (`invalid native-build.storage.exact-original-parent-child-allocation-required-at {...}`), never the English prose, so neither the foreign/orphan decision nor the concurrent-change retry ever matched (they were only tested with hand-written English messages). The error was therefore rethrown raw on the first attempt (the log shows it within the capacity phase, no retries), which is why my first orphan fix looked inert.

### Fix
`parentChildAllocationRefusalV1` classifies by catalog key and `values.value` for a real refusal (`no-funded-child`, `duplicate`) and by the English text for a plain error; `foreignChildMountV1`, `unfundedChildDecisionV1` and `concurrentChildChangeV1` use it. An unfunded sibling nothing holds is now retired (detached and removed), a live one is tolerated, a duplicate or undetachable one gets the declared bilingual foreign-mount refusal. A detached child still held by a live lease stays a retried change (fails with the raw refusal only if the holder never ends).

### Tests
`🧹️cleanup/🎛️command/🧪️tests`: corpus gained 7 `repo-*` rows built with the real `refuseNativeBuildV1` error (decision, foreign flag, retry classification, python oracle) and the verify-loop vector now throws the real refusal; 11 pass. `💾️storage` folder: same failing set as the HEAD baseline (no new failures).
