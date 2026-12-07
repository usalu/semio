# Worker Memory Pressure on December 6

## Live Worker and Fleet

The local worker is `g1-m11`. At 03:47, macOS `top` showed `fseventsd` PID 101 at a 34 GiB physical footprint, including 31 GiB compressed. The next largest process was the replica supervisor at about 1.24 GiB. At 03:54, the same `fseventsd` process still held 34 GiB, the replica supervisor was about 1.09 GiB, and the worker's warden mirror reported 27,561 MiB of swap on a 16 GiB host. These samples identify the dominant footprint. They leave the event producers during this daemon's uptime unattributed.

The local warden was in enforce mode and correctly reported `fseventsd`. The read-only permission check `sudo -n -l /usr/bin/killall fseventsd` returned “a password is required.” An administrator on `g1-m11` needs to run `sudo /usr/bin/killall fseventsd` to release the existing daemon's retained pages. The local worker needs another live sample after the restart. This is host recovery. Sustained verification requires measurements with the current source running.

The 03:54 store mirrors were fresh from 15 workers plus the coordinator. Workers `g1-m10` and `g1-m16` reported danger. Workers `g1-m01`, `g1-m03`, `g1-m08`, and `g1-m11` reported guard. Workers `g1-m05` and `g1-m13` had stale mirrors, approximately 55 minutes and 8.2 hours old respectively. The `g1-m09` memory mirror was missing. The worker set therefore remains partially unverified.

The fleet-status command timed out on its memory reader while direct reads of the existing mirrors on `/Volumes/semio-store` worked. A partial read previously generated missing-warden warnings for workers whose memory records were still being read. The summary now suppresses inferred absence when the memory source timed out and still shows explicit absence, stale records, and the reader failure.

## Code and Verification

The HTTP content client shared by the worker and scheduler left refused CAS and action-cache download bodies open. Each request also used a native composite abort signal tied to its owner beyond the request lifetime. Under repeated requests, the original code cancelled zero of 64 refused bodies and a later owner abort still reached all 256 completed request signals. Both cases failed before the fix and passed afterward.

The client now disposes of refused bodies and gives each attempt a disposable deadline. A successful response transfers the deadline to its body consumer. Stream completion, early discard, cancellation, and timeout release that ownership. Cancellation during a pending stream read also unlocks the body. Batched existence checks unlink their shared cancellation signal when the batch settles. A streamed upload has no automatic transport replay and can only be retried by an owner with a fresh source. The daemon watchdog uses the same scoped deadline helper for its subprocesses.

38 targeted tests passed across content retry and cleanup, the shared deadline, warden integration, refusal propagation through a real local worker cluster, daemon parsing and policy, and fleet memory findings. The deadline suite includes the Python asyncio oracle and a 20,000-operation listener and post-GC heap regression. The daemon policy fixture was checked with Ajv and a Python oracle. The macOS 600 MiB live `top` comparison was excluded while the host was already swapping.

The initial red tests ran through `repo test-file`. Green targeted tests ran through the repository's Bun tool registry after the snapshot-based rerun queued or stalled under pressure. The repository typecheck waited for a 4 GiB capacity grant and was stopped while the host was under memory pressure. Fleet rollout, cross-platform live soak, and recovery of the unavailable workers remain open.

## Readiness Writer Under Repeated Store Stalls

At 03:56, `g1-m05` had a current `ready-wedge.json` watchdog notice and a readiness record almost 58 minutes old. Its last workspace stage reported a peak of 9,465 MiB. At 03:59 the readiness and memory mirrors were still one hour old. The fresh watchdog notice establishes that the launcher was able to report a restart decision. The cause of the Windows share stall and the outcome of that restart remain unverified.

The readiness writer treated a timed-out private write as complete for scheduling even when its native filesystem call or cleanup was still pending. The next heartbeat could start another attempt. The regression held two native-write stand-ins open across their deadlines. The old implementation started each of the next three writes while both were still pending.

The writer now accounts for at most two unfinished preparations per target, even when the publication queue is temporarily idle. Once both are occupied, it retains only the newest queued value. A different target can still publish. When one operation and its cleanup finish, the latest queued value proceeds. A late write can finish only at its private temporary path. Ordered publication and the existing rename and direct-write fences are unchanged. Repeated timeouts no longer multiply outstanding operations for these recurring readiness and memory records.

All 35 targeted readiness tests passed through the repository's Bun tool registry. They cover bounded preparations across idle gaps, progress on another record during the stall, latest-value recovery checked against SQLite, late rename safety, the heartbeat watchdog, and background refresh. The Windows worker has yet to publish a fresh mirror with this build.

At 03:59, the local host reported 28,437 MiB of swap in use. The current mirror still identified the same 34 GiB `fseventsd` process and the local sudo permission check still required a password. The `g1-m13` record remained stale and `g1-m09` remained absent.

## Local Events and Worker Blob Transfers

The local event census samples the home directory with one temporary macOS FSEvents subscription. The first 25-second window delivered 208 notifications. The second 30-second window delivered 125, with no dropped-delivery or rescan flags. It counted 33 notifications within the workspace, all from cache or replica bookkeeping, and none from snapshot lanes. These windows establish that no event flood was visible in the sampled trees while the same `fseventsd` PID still held 34 GiB. Historical load and activity elsewhere on the volume remain outside the samples. The input script is `local-event-census.py`.

The worker's blob cache wrote directly to a stream and waited only for `drain` when the destination applied backpressure. An asynchronous destination error could leave the transfer waiting and its pending-fetch entry occupied. Removing the destination directory between source acquisition and stream open reproduced an unhandled `ENOENT` in the old implementation. The transfer now uses the standard stream pipeline, aborts the upstream source on destination failure, removes the partial file, and releases the pending fetch so a retry can succeed. It also stops reading when the received bytes exceed the declared size. Completed blobs still pass length and SHA-256 verification before publication.

47 tests passed in the combined worker, content retry, refusal propagation, and readiness writer suites. The new fixture covers a failed destination with a pending upstream read, a successful retry verified by a second SHA-256 implementation, and an oversized source closed before it can continue producing bytes. The local test run covers both copying from the worker's local store and fetching from the content service.

At 04:04, `g1-m11` had a fresh ready record and 27,681 MiB of swap in use. Its warden continued to report `fseventsd` PID 101 at 34 GiB. The read-only sudo permission check again required a password. The `g1-m05` and `g1-m13` readiness mirrors were around 66 minutes and 8.4 hours old respectively. The `g1-m09` mirror was still absent. The administrator recovery and sustained fleet verification remain open.

## Scheduler Preparation and Input Lease Lifetime

The scheduler's execution queue limit was applied only after action metadata, cache lookup, and the complete input tree had been read. In the regression, two blocked reads occupied the intended preparation capacity while three more distinct requests still reached the store. The preparation limit is now declared in the policy and schema. The scheduler allows eight unique preparations concurrently by default, joins duplicate requests already in progress, and returns resource exhausted for additional work without retaining it as an operation. The execution queue keeps its existing bound. This reduces store and scheduler work during outages. Live fleet throughput with the default bound remains unmeasured.

Each preparation now owns its abort signal. Cancellation and shutdown abort the associated reads. A preparation holds its slot until all its work settles, including sibling directory reads started before a failure. The adversarial fixture deliberately leaves a cancelled read pending and verifies that the scheduler only admits a replacement after that read settles. The admission fixture was cross-checked with SQLite.

The adoption regression also reproduced an input lease that remained in the scheduler after a returning worker supplied an older operation ID during preparation. Late cleanup now uses the original owner. A lease already held by a queued action follows the adopted operation, and each lease has its own operation-specific store key so releasing it cannot shorten a retry's lease.

51 scheduler and local remote-execution integration tests passed through the repository's Bun tool registry. They cover admission during an outage, cancellation, sibling-read lifetime, lease adoption, worker loss, and normal wire execution. Production rollout and fleet-wide sustained verification remain open.

At 04:12 the local host reported 28,651 MiB of swap and the current warden again showed the same 34 GiB `fseventsd` PID. The read-only permission check still required a password. The coordinator reported calm. The readiness data for `g1-m05` and `g1-m13` remained stale, and `g1-m09` still had no memory record.

## Completed Scheduler Responses

The scheduler retained each completed operation, its result and its subscribers' operation state in the live table until an individual 60-second timer fired. Under a completion burst the retained result count and bytes depended on throughput. A small typed-array result also kept its full backing allocation alive. The scheduler now removes completed operations from the live table at completion and retains only compact terminal snapshots for reconnecting clients. Defaults are 60 seconds, 4,096 entries and 64 MiB of accounted payload and metadata. The existing sweep expires snapshots and idle reservations, so neither needs a timer per entry. A result that exceeds the replay budget still reaches a connected caller. A reconnect after eviction receives the existing unknown-operation response.

The red regression reproduced a tiny result retaining a 32 KiB backing buffer. The green tests cover byte and entry eviction, expiry by the scheduler's clock, preservation of live delivery and compacted replay bytes, and removal of expired idle-reservation rows. SQLite independently checked the retained suffix in the language-agnostic fixtures.

53 scheduler and remote-execution integration tests passed through the repository's Bun tool registry with a 15-second per-test budget. A run with the default five-second budget timed out in the existing worker-loss integration case, which finished in 5.1 seconds on the successful rerun. The earlier unmodified-budget run also passed. The scheduler's runtime lease settings were unchanged.

At 04:15, the local host still used 28,310 MiB of swap and the fresh `g1-m11` mirror still showed PID 101 at 34 GiB. The sudo permission check required a password. The `g1-m05` and `g1-m13` mirrors were stale and `g1-m09` remained absent. Near 04:16, the live coordinator mirror showed that the running scheduler digest differed from its on-disk digest. The new limits therefore remain unverified in production.

## Publishing Finished Results Under Cache Pressure

A successful worker response remained in the scheduler's executing state until its action-cache write finished, even after the worker freed the execution slot. More workers could finish tasks and retain additional full results while that store was stalled. A stalled publication also exposed a finished task to the scheduler's worker-loss retry path. The regression held one cache write open and reproduced a successful result that the client could not receive.

Worker success now completes immediately. The scheduler admits optional background action-cache publications up to eight writes and 32 MiB in flight, with a 30-second per-write deadline. Requests beyond either publication bound retain their successful execution response and skip the optional cache write. A pending publication is available to an action-cache read and to repeat Execute requests with cache lookup enabled. Graceful shutdown drains admitted writes within the configured budget. Immediate close cancels them.

The local integration run exposed a scratch-directory ownership race. The test runner removed the cache's scratch directory before the cluster shutdown hook finished. The focused preload trace confirmed that file deletion could precede scheduler shutdown, and the standalone probe confirmed that the scheduler awaited the cache response when the directory stayed available. The integration harness now owns its sandbox until the execution and cache servers stop, including on partial startup failure. The default disposal behavior for other sandboxes is unchanged.

55 scheduler and local remote-execution integration tests passed with the existing load allowance of 15 seconds per test. The tests verify successful delivery during a stalled cache write, reads while publishing, separate concurrency and aggregate byte limits against a SQLite oracle, and graceful and immediate shutdown behavior.

At 04:22, the local host still used 28,441 MiB of swap and its current warden still reported the same 34 GiB `fseventsd` process. Sudo authorization remained unavailable. The live coordinator did not report the on-disk scheduler digest as current. The latest whole-fleet verification remains incomplete.


## Worker Maintenance and Shutdown

Each completed action could start another work-directory retirement while an earlier scan was still pending. Blob pruning ran on a separate timer and could overlap those scans. The worker now owns one maintenance pass covering both operations. Triggers during a pass share its promise. A new pass becomes eligible 30 seconds after the previous one settles. Shutdown cancels and joins the active pass. The worker starts heartbeating before the first background scan.

The blob cache now retains eviction candidates only, sorts them only when over its disk budget, and rechecks access time in each deletion batch. An input read between listing and deletion is protected. A dry run leaves stale temporary files on disk. A regression reproduced their removal before this change. The retirement fixtures use the same process identity records that workers write, including the recorded start time. The language-agnostic maintenance fixture uses SQLite as its scheduling oracle. The retirement suite checks survivors with Python.

A worker could also retain a completed action and its private root during shutdown while an unreachable scheduler held its report request open. The regression held the HTTP request until cancellation and reproduced missed shutdown. Result reports and reconnect delays now follow the worker's abort signal, and report attempts use one transport deadline. The final deregistration has a separate five-second budget. The regression verifies the report is cancelled before deregistration.

85 tests passed across maintenance and retirement, worker execution, scheduler state, and local remote-execution integration in three runs through the repository's Bun tool registry. The 10 maintenance and retirement tests were rerun separately after the host warden suspended and cancelled a combined run. The independent worker and integration run passed 37 tests, and the scheduler run passed 38 tests. Production soak and native Windows and Linux execution remained unverified for these changes.

At 04:41, fresh mirrors still showed g1-m05 reporting current agent and readiness processes. The coordinator's scheduler reported its running digest matched its disk digest, while the cache role still differed. The g1-m11 agent and readiness roles reported their running digests differed from disk. The local warden remained at guard, with 29,927 MiB in swap and the same fseventsd PID 101 reported at 35,840 MiB. The read-only sudo check still required a password. The g1-m13 records were about nine hours old and g1-m09 had no memory or code mirror.
