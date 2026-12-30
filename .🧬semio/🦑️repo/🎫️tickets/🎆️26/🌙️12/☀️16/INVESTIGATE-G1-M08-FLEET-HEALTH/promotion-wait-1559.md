# Promotion Wait Investigation

In the inspected local checkout, current install commands ask the sealed promoter for a current tree. The exclusive lock retry is cancellable and checks whether a leader lives, but policy bounds a demanding wait at 90 seconds; a live promotion held for five minutes is therefore classified fallback. That does not satisfy the requested long-running busy-promotion scenario. The former observed busy failure cannot be attributed to this exact bound without its original full logs.

Added language-neutral promotion-vectors.json and promotion-wait.test.ts covering a short live holder, a live holder after five minutes, and a missing holder. The long-live-holder expectation specifies that the stage continues to wait. The test is pending through the repository MCP test interface; the partially replicated tree and memory admission have prevented earlier test runs. No shared production code has been modified.

After the live tree and its tests are coherent, reproduce the failure, set a bounded and cancellable wait appropriate to real promotion duration without allowing a dead holder to block indefinitely, validate concurrent promotion and cancellation, and verify native-stage readiness.

The MCP test-file call timed out after 300 seconds without a verdict. Capacity status during the call showed its agent waiting while other admitted work held memory. Do not treat the timeout as a failing or passing regression; confirm that the process is gone before a retry and rerun after capacity and the live tree allow it.

## Observed Busy Refusal at 16:50

During a read-only fleet mesh request, nested snapshot promotion reported that process 94019 held promotion and no sealed kernel snapshot could be adopted after 166 seconds (`promotion-in-flight`); it said a command requiring the current tree would stop with exit 75. A ledger entry reported the same after 172 seconds. The overall mesh read succeeded, so this is not an overall command failure. PID 94019 was no longer live when checked after the command completed; this does not establish whether it finished or failed. The read returned server ancestry/native SHA-256 `59aec60ccc7dbe6676d4203a643eb34960ed470d0c10c28a9c753eec3ae1d106`, verified against its returned bytes, while the local file then hashed `0bbadf4f3b5925f1accbc2322e4f0ec5dc2d10e4d6d530a254aabb528b0aaacc`. This difference is consistent with the active replication backlog and does not by itself identify which version should win.

At 16:52 the server and local promotion policy bytes both hashed to `9bc6c46e86208cfbf301a8be4b67961d462756fa5b625ca0af2530ec6abe6e54`; the returned server bytes were hash-verified. Both configured a 90,000 ms demanding follower bound and a 1,800,000 ms leader bound. A fresh MCP run of the ticket regression has been started and remains pending; no verdict yet.

The later MCP test request also timed out at its 300-second tool boundary without a verdict. Its observed test-file PID 9606 was no longer live, and its capacity record was absent. The same repo test-file operation was then started via the repo CLI, whose persistent process can outlast the MCP boundary; it is currently waiting for capacity and promotion and has not produced a verdict.

## Regression Result at 17:00

The persistent repo test-file run captured source snapshot `42dc97be6616` and completed: two cases passed and `long live promotion` failed, expected `wait` but received `fallback`. The runner reported that all 409 files used were unchanged on the live tree. A fresh read-only server comparison of the policy and implementation is in progress before editing; no change has yet been made.

## Concurrent State at 17:12

The fleet read returned hash-verified server policy `9bc6c46e86208cfbf301a8be4b67961d462756fa5b625ca0af2530ec6abe6e54`, matching local policy. Server promotion source was `570cc8b4afe748fe57dc8e1229a4d8c2800d1cf5481a89c35e461d576f2bb973`, while local promotion source was `a9ad510a293107df172bd87af95fde26258f6a84154504a78f36048dcd340103`. The local diff includes strict current-source capture and receipt changes, so neither version can be overwritten safely without reconciling its owner and replication state. Replica status now reports synchronization off; `.cache/f/sync.json` states `intent: deliberate`. The reason and actor are not established. The integration test remains live.

## SQLite Lock Regression at 17:17

The integration test held the entry SQLite exclusive lock and recorded a live holder. With command start at 0 and simulated current time 300,000 ms, the current-tree resolution failed with `SEMIO_IMPLEMENTATION_NONE` and reason `promotion-in-flight` before reaching its wait callback. This is the intended red result: earlier command time consumed the follower bound. The runner reports all 409 used files unchanged against the live tree; source snapshot `2a1c4ec1eb5f`.

## Local Fix at 17:19

After the two red regressions and an immediate hash check, updated only the current follower bound from 90,000 to 1,800,000 ms and set the lock wait start to the time the lock attempt begins. The local promotion file retained the concurrent strict-source changes. The two regression files are running through repo test-file; no green verdict yet. Synchronization remains deliberately off, so the changes are local and have not been reconciled with or published over the remote implementation.

## Targeted Tests at 17:24

After the local edit, `repo test-file` passed both ticket tests: the policy vectors had 3 passes and the SQLite holder integration had 1 pass. The runner verified all 409 used files unchanged against the live tree; source snapshot `04b071590a6d`. Existing bounded-wait tests, including their independent SQL comparison and policy schema validation, are running separately. Some unrelated sealed entries reported a refused import during setup; the two targeted tests nevertheless completed and passed.

## Schema Validation at 17:28

The existing bounded-wait suite failed because the policy schema capped the current wait at 120,000 ms. Updated the schema maximum to 1,800,000 ms and its existing boundary test to reject 1,800,001 ms and require the current wait to cover the configured leader lifetime. A fresh run of that suite and both ticket regressions is in progress; no result yet.

## Combined Test Result at 17:38

All three files passed on source snapshot `e6e891e762f1`, including the bounded-wait suite with schema and independent SQL model and both regressions. The runner reported that the promotion implementation changed during the run, so this is not a live-tree verdict. A fresh run of the same three files is in progress. At the subsequent check the local policy still had the 1,800,000 ms bound and the promotion call still started its wait with `now()`.

## Live-Tree Validation at 17:51

The bounded-wait suite and both ticket regressions passed: three files, zero failed or skipped. The runner verified all 4,197 used files unchanged against the live tree; source snapshot `d992a3ff0aad`. This validates the tested local state, not fleet publication or readiness. The server comparison remains pending.

## Server Comparison After Resume

The fleet read completed at 17:55, and each server payload was independently hash-verified. All four promotion-fix files differed from the local files: policy server `9bc6c46e86208cfbf301a8be4b67961d462756fa5b625ca0af2530ec6abe6e54` versus local `4074b6f707333443e3b115bc9f7b458ba7c9f9aa7c7ad1d413e76fffa3180a1d`; promotion server `643559b076aaacd5fb1b2e7179106c38bfdeb73360319ef01b24c9e0083e0ac9` versus local `0a227cc1cdcd9fb4ba166d5500aff1c9eb645cbcbca03650f01a3f6dddb6704c`; schema server `030fd02667b6d44259060dd59fe90fa523290c3391aa18d353ec12f3ad94cba7` versus local `c0262ff1a048d27ba248ec2025da601b6820ec5a2be1e12e6acc5e206884ea24`; bounded-wait test server `9b3128585cd4c131a024698ef79431a23b973b3644784792cf3a194c7db63d67` versus local `f7b678e7da22569196b25fda1595fd0b8197780c6c5bfcb3c1f7978564fe8b4b`. These are point-in-time comparisons; the fleet fix is not yet verified published.


## Server Check at 18:19

A fresh read-only gate request returned all four promotion-fix files from g1-server with bytes verified against their reported SHA-256. All four differed from the local files, and the server policy still had `currentMaximumMilliseconds: 90000`. The local fix therefore has not been demonstrated to have propagated and must not be reported as fleet-wide.


## Server-Based Reconciliation at 18:21

A comparison showed that the server promotion source contains concurrent exact-source validation and receipt handling that is absent or different locally. Prepared `🗑️generated/promotion-server-fix.patch` from the hash-verified 18:19 server bytes, changing only the wait origin, policy limit, schema bound, and corresponding test assertions. It has not been applied or tested. This preserves a reviewable route to merge the fix without replacing the server's concurrent implementation; re-read and reconcile the live versions before use.


## Native Retry at 18:25

The most recent native stage ended with exit 1. Its log shows promotions waiting over 100 seconds with the local 1,800-second bound, but later `repo run repo-mcp:install` fell back with `status busy` and could not adopt green generation `667df093162a`, whose payload did not satisfy this machine's signing requirement. This demonstrates that the local wait-bound change alone has not fixed the entire path.

In the current trampoline source, `stageCommand` and `currentCommand` are distinct and the promotion group's demand includes `current` only for `currentCommand`; ordinary readiness-stage promotions pass neither a demanding wait nor candidate-staging. The log's stage-fallback wording indicates that the running snapshot selected the readiness-stage branch, but the exact blocked entry and its lock-holder evidence still need to be established. Add a regression for the stage-demand path and preserve the distinction between waiting for a leader and demanding exact-current publication; do not weaken the machine's signing validation.


Added the language-neutral vectors `stage-demand-vectors.json` and ticket test `stage-demand.test.ts` for the distinct readiness-stage wait demand. It is running as session 12365; a red result must be collected before implementing. The separate snapshot runtime integration (session 36856) captured its source but is waiting to grow its tooling reservation; the retained-file inventory (70349) also remains live.


The rejection path is intentional validation: the green adopter restores or finds a candidate, checks its receipt and then invokes the machine's stable signing-identity verifier before publishing it. A rejection alone does not establish a signing defect; when promotion succeeds, the normal path can build and sign for this machine. Do not waive or relax this check. The precise reason this specific payload differs from the machine identity has not yet been established.


Added `stage-holder.test.ts`, a second readiness-stage regression using a real SQLite exclusive lock and a simulated clock. It expects the stage wait to continue beyond the ordinary follower limit while its holder remains alive. It has not yet been run; pair it with the demand-routing regression and retain the independent SQLite model when validating the fix. At 18:30 the replica had 82,162 incoming paths, sync enabled, and no completed shared-source trust verification.


A further line-by-line comparison found local changes beyond the wait fix: watchdog wait notifications and stricter handling of staged candidates, while the server has separate exact-source capture, lease-release, localized refusal, and receipt-preservation logic. Neither whole-file version subsumes the other. Any reconciliation must preserve both sets deliberately and test them; the server-based patch alone is not a complete merge of all local work.


## Promotion Holders at 18:36

The capacity ledger and native process ancestry showed that two promoters holding current implementation locks were children of this ticket's own stage-demand and stage-holder test runs: PIDs 93148 and 95645. Each retained its lock while waiting to grow a 273 MiB tooling reservation to 2,048 MiB. Cancelled only those two test supervisors (79242 and 88581) to release the locks and reduce interference with readiness and the already-running runtime test. Both commands ended 130; neither regression ran or yielded a red result. Subsequent process checks found both holder PIDs gone and no holder records in the implementation directories. The two regressions must be rerun together when capacity and the replica permit; do not infer a fix from these cancellations.

The observation shows an actual way a promotion can remain busy: a lock holder waits on resource admission. It does not by itself prove a deadlock or identify the original fleet-wide holder.


## Capacity Ordering at 18:37

The current resolver calls `dependencies.due?.()` inside the body of `withPromotionLockV1`. The phased tooling capacity implementation may wait there while growing its reservation. This matches the observed test-owned lock holders waiting on capacity. Added `promotion-capacity-order.test.ts`, which uses a second SQLite connection to require that publication-capacity admission not hold the exclusive promotion lock; it is unrun and must first demonstrate the issue. A candidate design is to perform admission outside the lock and recheck the selected snapshot and source after acquiring it, but it needs concurrency and cancellation tests and careful reconciliation with the server and local implementations. The observation does not establish that the original fleet-wide holder is the same case.


A stronger candidate for the lock-order change is a two-phase loop: acquire the lock to re-read the pointer and decide whether capture is still necessary; if capacity is not yet admitted, release the lock, await admission with cancellation, then reacquire and repeat the pointer/block checks before capture. Simply moving admission before every lock attempt would reserve publication memory even when a peer has already served the request. This design is not implemented and must be checked for leader races, cancellation, timeout accounting, and duplicate captures.


The unrun capacity-order regression now also exercises a peer publishing while admission is pending, requiring adoption without a duplicate capture, and cancellation of an admission wait while another SQLite connection can acquire the promotion lock. These test cases are intended to distinguish the two-phase solution from a simple unconditional reservation; their results are not yet evidence.


The current shared `sealedExactSourceV1` helper requires an exact-source receipt, a non-null tree, a capture time meeting the command start, and a fresh tree. The server promotion calls that helper for current-source adoption; the divergent local promotion uses a simpler receipt/time predicate plus a separate freshness check and extends strict handling to staged candidates. A reconciliation must retain the full witness and local staged-candidate behavior, rather than choosing either version wholesale.


## Grouped Regressions at 18:49

Started one managed `repo test-file` run for the capacity-order, stage-demand and live-lock-holder regressions (session 50897), replacing the earlier cancelled separate attempts with a single source snapshot and runner. It is currently waiting for host admission; no test result is implied. Monitor its promoter so it does not unnecessarily hold a lock while waiting for capacity.


## Native Retry at 18:52

The grouped regression runner acquired the door promotion lock while waiting to grow its tooling reservation. A new readiness native stage (PID 32053) then started and remained live. Cancelled this ticket's grouped runner (supervisor PID 33976) to release its lock and prioritize the native retry; the runner exited 130 before the tests ran. All three promotion regressions remain unvalidated and must be rerun when they will not interfere with setup. The earlier failed live-tree runtime snapshot regression remains valid.


## Regression Results at 19:15

The managed grouped run finished with four failing files against snapshot `a3545dadd400`; all 3,946 files it used were unchanged on the live tree. Three SQLite capacity-order tests failed because the promotion lock was held during capacity admission. The stage-holder test failed because a readiness stage timed out at the ordinary follower bound, and the stage-demand test showed that readiness does not request the longer wait. The Ajv mutation-union regression rejected all three standalone mutation schemas which the retained local version had included; its unknown-schema control passed. These are red regressions, not evidence that any fix works.

`🗑️generated/promotion-capacity-stage-proposal.patch` is a proposed targeted change against the local sources only. It adds a distinct readiness wait demand and releases the promotion lock before requesting capacity, then rechecks the pointer after reacquiring. It has not been applied or tested. The server and local promotion implementations contain independent changes; the proposal is not a reconciliation and must not overwrite the server version.

At 19:16 the replica still had 73,788 incoming paths, with no verified shared-source trust. The readiness check said `replica-catching-up`. Do not claim the worker is ready or all retained work has been reconciled.


## Fresh Server Comparison at 19:18

A read-only mesh comparison found the promoter identical on server and local, but both the promotion resolver and trampoline differ. The server trampoline contains a cancellable retry loop for busy current-source adoption that is absent locally; the local trampoline adds command-start exact-source checks and tracks individual failures inside the loop. A merge must preserve the server retry behavior and the local witness and failure tracking; the proposed patch against local does not do that. The server promotion resolver also has the exact-source witness, localized refusal, staged lease release, and receipt preservation described above. No shared source was changed by this comparison.


The current phased capacity provider memoizes its `due` promise, so parallel group entries share the same upgrade request. This is compatible in principle with releasing each entry lock before awaiting the request. The proposal still needs actual concurrent, cancellation, and source-witness tests; this source inspection is not validation.


## Independent Lock Holder at 19:43

A currently live local promotion holder, PID 58274, belongs to another Codex process tree, not this ticket. The capacity ledger reports that same PID holding a 256 MB tooling freshness grant and waiting to upgrade it to 2,048 MB. The holder record identifies one local implementation entry and the observed wait reproduces the lock-versus-capacity ordering problem outside this ticket’s earlier tests. It does not prove that the original fleet-wide holder was the same process, or that this holder would never complete. It was not stopped or modified.
