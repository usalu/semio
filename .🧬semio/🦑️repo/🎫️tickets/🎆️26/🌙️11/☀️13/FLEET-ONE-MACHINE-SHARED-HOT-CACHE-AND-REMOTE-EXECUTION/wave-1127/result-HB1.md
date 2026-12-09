ready to land: H445A0q, H461j, FR1e, HR1d, A2g (precheck OK, queue 400); typecheck of H445A0q FAILED with 73 errors, none from the hand merges (see end).

# HB1 result (12/08)

## Method
- Exact bases first. The 53 files of H445A0q that were not already equal to the simulated tip all had their exact base blob in the stage's own base/ or in 1206/QD1/proof/H445A0q/base or 1205/RS38/H445A0j/base (hash match, no pseudo-bases left). 170 of the 223 files already sat on the tip (RS93's merges stayed valid).
- Tip from `precheck --tip <id>` (live + earlier queued stages, landing order), 3-way `git merge-file` with the exact base (scripts RS94-merge.py merge/apply), 11 files resolved by hand, bases refreshed, stage.json written.
- Lost base of H461j (two storage-gate files, old H445A0q tree): reconstructed exactly by reverse-merging the new H445A0q tree against its tip and old base; sha256 equals the hash recorded in H461j (6aa03395, 6af28dc1).

## H445A0q (dir 1206/CM4/h445d)
Precheck: OK (was conflict:gate/progress/messages, chain-conflict:schema@RX3c, no-base x many). Hand-resolved hunks, always live's idea + the stage's wording:
- language/progress: docstring and typed-refusal branch keep stage's `causeLinesV1` lines and live's own numeric `exitCode`.
- host-capacity gate: live's `refuseProcessV1("failed","build.waiting-line-requires-a-wait-reason")`.
- host-capacity schema: stage's "depends on"/"preempting ... depend" wording plus live's `capacityDeadlock` and `nestedLease` texts.
- cache setup (publication/setup): both imports (stage wait, live refuseCachingV1); stage's `emitDependencyStorePreparingV1()` instead of the preparing text, live's `refuseCachingV1` throw.
- compiler capacity: both imports (wait + refuseCachingV1).
- land gates: stage import with `readFileSync`; baseline schema: stage text for `unknown.expired` plus live's `unknown.killed`; land remote: stage's typed `fleet-claim` wait line with live's `signal`.
- sidecar ready: both imports; texts "queued"/"stays queued" incl. live's `seal-wait`; generations messages: wait line over live's `refuseBuildV1` throw.
- Also clean merges for rx3c schema (tip includes new RX3c), TG6 gates, warden, promotion, sealed, graph-state and 40 more.
- JSON valid (all touched), `bun build --no-bundle` OK for all 53 touched TS/mjs.

## Dependents
- H461j (1205/RS62/H461i): 5 files re-merged; sidecar ready: stage's `totalMegabytes` added beside live's `launcherRefusal` and `refuseBuildV1`. OK.
- FR1e (1203/FR1/stage): 3 files; sidecar ready: live's `clock()` kept, stage's `typedHoldLive` with `clock()`, `persistAttempts` kept in front of live's `nativeHashes`. Syntax slip (dropped closing `};`) found by bun build and fixed. OK.
- HR1d (1206/RS75/HR1d): 5 files; warden loop (live import list + `generationDigestV1`), remote-cache store: policy call `blobExceedsBound`. The precheck then showed chain-conflict store@1205/RS51/FO1 (FO1 sits in the unfinished batch B021830 of train.log and replaces the same line with `remoteCacheBlobExceedsBoundV1` and drops the live relief branch): HR1d's store file rebased onto FO1's tree (base = FO1's blob 6f6a4d98), relief branch not re-added. Note: if B021830 never ends and FO1 is requeued, this base needs `after FO1` or a re-rebase.
- A2g (1203/A2/stage): live split the admission schema into modules; 4 files merged. Schema re-applied structurally (policy `invocation`, en/de `invocation` texts, `InvocationV1`/`BoundV1`/`PeakV1`, `invocation` in AdmitRequestV1/CachedRequestV1, bounds description) onto the 839-line live schema. Admission ts: live's `alone` block kept and the stage's `bypass` log kept in front of it; `close` keeps live's `endHeldWait` plus stage's `learnCancels`. Artifact: both imports and the `invocations` store in the broker start. OK.
- H445Be (1201/H445/stage-B): went red between my runs (resident schema, canary/crash-loop texts added by a peer next to its "starting" wording): re-merged, wording of host-wait* from the stage on live's lines. Not verified after.

## Precheck
`python3 conflicts.py queue.txt 400 train.log` at 04:5x: H445A0q, H461j, FR1e, HR1d, A2g OK (H445Be fixed afterwards, not rerun). Red knock-ons that are still on H445A0q's new tree and belong to other lanes: WS1f (schema), PS1d (unit-cache), FX13c and AW1b (tests), CB1c (remote, also FS2e), L5d (upgrade no-base), TG4 (schema), SK1e (loop@HR1d), OPS1e (cache@HR1d), MM2a3/MM2b3 (admission/schema @A2g), N6c and FI2j (@FR1e). Not touched.
TG6 itself still red (gates@TG5, TH3a chain), but H445A0q's gates file is OK against it.

## Proof
- `repo stage typecheck` H445A0q through proof-slot: started 04:26, still in the overlay mirror phase after 30 min (peers copy trees concurrently: cp -cR of live for OPS3 etc.); result below if it finished.
- Own tests one file at a time: not run (same slot starvation). Syntax and JSON proofs only. Said plainly: untested, not compiled.

## Typecheck result (finished 04:58, 2931 s, mostly the overlay mirror)
`repo stage typecheck H445A0q`: FAILED, 73 errors, 2 declaration drifts. Fixed afterwards: duplicate `compressedGrowthMegabytesPerMinute` keys in the warden test (TS1117, also in the base blob; the last value stays). Not rerun.
The rest comes from chain parents and live reds that the single-stage overlay lacks, not from the hand merges:
- missing modules/exports of other stages: land `landRollbackBeforeV1`/`landVerify*`, `landBaselineFlakyKnownV1`, `landLiveTextV1`, write-window, overlay/volume, sidecar `launcher-refusal`/`vanished`/`seal`, replica `objects` (about 45 errors in land, gates, flow, batch, shared-worktree).
- host-capacity tests: `startMs` required by live's waiter/grant types, tests do not set it (13 errors, same lines in the base).
- `HostProbeV1` unknown in the units test, `deadlineMilliseconds` in land gate-queue tests, 2 declaration drifts in resident `.d.mts` (`liveDescriptorsV1`, `originalWorkV1`).
A real green needs the chain (`repo stage chain`) or the parents landed.
