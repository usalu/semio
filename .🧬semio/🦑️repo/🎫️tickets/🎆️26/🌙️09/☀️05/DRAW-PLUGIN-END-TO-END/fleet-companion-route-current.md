# Fleet Companion Route Current

The current `repo test-file --remote-only --dry-run --json --lang=en` resolves `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🥣️companion/🦀️.rs` to `repo cargo --store=shared --configuration=prototype -- test -p semio-s-artifact-draw-drawing-editor-tests --lib`, without a test-name filter. The December 2 archive recapture recorded this companion starting 75 tests; this is historical, not a current verdict. Verify the actual count and final Cargo result. The companion covers only the first of the two editor companions, not the full registered Drawing Script.

The candidate command, from the checkout root, is:

```sh
repo test-file --remote-only --json --lang=en -- '✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🥣️companion/🦀️.rs'
```

This path-based route offers a whole test on a Ready same-platform replica and validates its cut, file digest and returned structured result; strict remote-only fails rather than falling back locally. The individual window-laws file routes to the production editor crate instead, so it is not a suitable selector. The dry-run gives a 900,000 ms base budget; the runner stretches native Cargo funding under its policy to a maximum 7,200,000 ms, while the actual offered budget depends on runtime stretch and slack. The command has no worker or headroom override. No worker eligibility, actual duration, 75-test result or remote execution was established. Fleet status showed worker memory unavailable, and `repo fleet schedule --plan` reported no fleet store. No work was submitted.

The typed `repo fleet run` catalogue separately allows `test-file` with paths, JSON and bail, default 3,072 MB and 1,800 seconds. It allows a headroom argument but cannot carry arbitrary test filters, environment or Draw model custody. The exact Wasmtime model and descriptor cannot be inferred from this route; no remote exact AOT issuance/adoption operation was found. Existing `wasmtime-fleet-refresh-dec02.md` records that limitation.

## Submitted Companion Run

Remote-only session 28426 captured requester snapshot `731b09e5573d` and started the Cargo test phase on worker `g1-m14`. The worker captured its own checkout as `3820a2fd1444`. The route checks the selected file and replica cut. These two root hashes differ, so the final result will be attributed to the worker snapshot. A terminal receipt and full test census are still pending.

The worker progressed past tool preparation and began streaming Cargo compiler output. No terminal verdict had been emitted at the last live poll. The exact existing browser publication still had neither trusted Wasmtime AOT cache slot on the local host. The remote test-file route does not convey that publication and its descriptor to a remote Wasmtime job.

Worker `g1-m14` subsequently printed 11 `Invalid AdmitRequestV1: /emitsLink is required` messages during Cargo compiler admission. The requester resumed fleet wait/running transitions and had no terminal structured result at the checkpoint. This error is a scheduler wire-generation failure. It provides no verdict on the editor tests. Fleet Readiness can represent the prior serving generation during a refresh, so Ready by itself cannot establish a fix. See `fleet-generation-selection-dec03.md` for the worker placement and transcript audit.

Session 28426 exited 1. Its structured response had one failed file and no executed test census. Final fleet status for the fallback placement was `no-idle-machine`; the requester required remote execution and did not run locally. Worker `g1-m14` had already reported repeated `emitsLink` admission errors. The local component publisher continued through 295 compiled and 15 reused with no completed stage. The separate repo Cargo scheduler owner is under repair before another remote attempt.

A subsequent census found one Ready macOS worker, `g1-m07`, while `g1-m14` was still refreshing. A new remote-only request, session 98743, captured requester snapshot `f07b9861336a`. It is independent of the retained Wasm publisher. No local fallback or new local compiler was started by this retry.

Session 98743 exited 1. Its structured response again had one failed file and zero successful tests, attributed to `no-idle-machine` after placement on the only compatible Ready worker, `g1-m07`. The worker memory warden refused the operation. No terminal Cargo test census was available, and no local test ran.

A further census briefly showed `g1-m07` Ready and calm, so session 33903 made one new remote-only offer. The requester snapshot was `4c9b82673e2d`. The command exited 1 with `no-idle-machine` from the worker capacity admission. Its structured response had one failed file and zero successful tests, with no worker Cargo test census and no local fallback.

A further census showed both g1-m07 and g1-m14 Ready; g1-m14 reported 6,109 MiB free and calm after workspace refresh, with source attestation still refreshing. The remote-only retry was submitted as session 91948. At the first observations it was still capturing the requester snapshot. No worker execution or acceptance is inferred from this attempt yet.

Session 91948 captured requester `e0abd4dba06c` and worker `5c2905bb9459`. Worker g1-m14 secured the 1,536 MiB test grant and reached Cargo. Around 150 seconds into that phase it emitted `Build scheduler source proof changed or executable is stale` (reference `e409a702`). This is a new scheduler admission failure, distinct from a native editor assertion. The worker did not report a test census at that checkpoint.

The later exact remote-only retry captured source snapshot 34bf968e6377. All 278 recorded caller paths matched live at return. It failed before an editor census because the content-store socket closed unexpectedly. A separate canonical status probe reached the scheduler in 154 ms and saw the content store answer, which establishes intermittent availability at different observation times. This retry did not record an executing worker or an editor assertion failure. Local queued component and regression jobs were preserved.

After adding bounded checkout CAS retries, the next remote-only attempt captured 492edd4c7680, passed preparation, and reached the remote worker. The worker failed during tool startup because it had the changed checkout client but lacked the new adjacent recovery module. The failure preceded Cargo and editor tests. The requested correction places the recovery in the existing client module so the worker receives the call and implementation together.

Integrated recovery passed all eight focused and existing tests. The exact remote-only rerun captured c7629d85de3c. It progressed through multiple running and waiting states past the previous missing module. Its terminal refusal was queue-timeout after fleet scheduling, with no editor census and all 278 tracked caller paths unchanged. Submitted the local full editor companion through managed Cargo with a 3,000 MiB request, preserving the existing component and focused Rust queues.

The typed fleet operation pinned to g1-m16 refused headroom after a recent Ready sample. Allowing any compatible macOS arm64 worker with a 4,096 MiB headroom threshold and a 3,072 MiB request briefly reported acceptance by g1-m14, then ended exit 2 with a worker-headroom refusal. Neither attempt returned a Cargo test result. The exact local fallback remains queued. The separate native cache audit found the earlier exact-package runner stopped before suite completion and its lane no longer exists.

The typed macOS arm64 route was also tried with the operation’s default 3,072 MiB headroom threshold and the same 3,072 MiB execution budget. Its live census had a calm Ready worker reporting about 6,018 MiB free. The run briefly reported g1-m01 acceptance, then terminated exit 2 with a worker-headroom refusal. It produced no Cargo test census. Local runner handles and their queue positions remained live.

## Named macOS editor companion retry after diagnostics

The fleet workers view reported g1-m01 Ready on macOS, 4,942 MB free, calm, with its replica in step and no live-origin-only file in its comparison. This exceeds the typed 3,072 MB request plus its worker-side 1,024 MB reserve at the sampled instant. Session 17035 submitted the full editor companion with one named Darwin ARM64 candidate. Scheduler and replica admission still apply. The local counterpart and the publisher retry remain live. The transcript is `🗑️generated/draw-editor-fleet-m01-candidate-dec03.log`.

### Named candidate terminal result

The named remote editor session 17035 exited 2. Its terminal transcript follows. The local requests still held their prior states and no local duplicate was submitted.

```text
g1-m01: declined (refused)
no worker could take the operation: No other machine has headroom: run the action locally (16 workers, 1 compatible (pinned to g1-m01), 2 with headroom)
```

### Second named candidate

Submitted session 3461 with the same full companion, 3,072 MB budget and Darwin ARM64 platform on g1-m06. The sampled worker was Ready and calm with 5,359 MB free, 833 MB swap and 65.99 GiB disk available. Its replica view was old, so exact source acceptance remains provisional until placement and worker validation. The transcript is `🗑️generated/draw-editor-fleet-m06-candidate-dec03.log`.

### Second named candidate terminal result

Session 3461 exited 2. No native test census was returned.

```text
no worker could take the operation: cache endpoint unreachable
```

### Cache endpoint recovery probe

Source audit places the cache health check before request creation, upload, or worker dispatch. The caller treats any non-200, network failure or timeout as an unreachable cache, with a 15-second probe timeout and a short decline memo. A targeted read-only check used the same repository cache resolver, established that both endpoint and instance were configured, and obtained HTTP 200 from its health endpoint within six seconds. No credentials or endpoint addresses were printed. Retried the named g1-m06 editor companion once in session 13978 on this new reachability evidence. Its log is `🗑️generated/draw-editor-fleet-m06-reachable-retry-dec03.log`.

### Candidate result after cache recovery

The managed retry exited 2. No native test census was observed.

```text
g1-m06: declined (refused)
no worker could take the operation: No other machine has headroom: run the action locally (16 workers, 1 compatible (pinned to g1-m06), 3 with headroom)
```

## Narrow authenticated scheduler load check

The fleet status reader calls the scheduler’s `GET /v1/fleet/load`, then also reads cache claims, counters, and any linked key samples. The scheduler check returns a non-success status before those independent cache reads. A narrow read-only check reused the reader’s own scheduler resolver, signed fetch adapter, and closed FleetLoad validator. It printed only machine origin, platform key, headroom, worker state, age and pressure. At this point the scheduler returned HTTP 200. Its load table uses full platform keys (for example `macos-arm64-312cc5b2932fbb31`), unlike CLI platform selectors. Of the macOS ARM64 rows, only g1-m06 and g1-m11 advertised headroom. The scheduler listed g1-m06 busy and g1-m11 idle. A separate scoped readiness query showed g1-m11 still in workspace setup. Linux g1-m04 advertised idle headroom but remained in workspace setup on the latest workers view. No new placement was submitted. A scheduler headroom flag describes one input and is never a reservation.

### Candidate idle after a fresh scheduler sample

The signed load table changed from busy to idle for g1-m06 and still advertised headroom on a one-second-old normal-pressure row. Submission 77479 tried the same Darwin ARM64 editor companion using that concrete scheduler change. Ordinary scheduler admission and typed worker validation still apply. The transcript is `🗑️generated/draw-editor-fleet-m06-idle-dec03.log`. Local requests were left in place.

### Candidate result after the idle observation

The managed retry exited 2. No native test census was observed.

```text
g1-m06: declined (refused)
no worker could take the operation: upload
```

## Real companion retry with ranked candidates and CAS recovery

A fresh signed load snapshot listed Darwin ARM64 g1-m06 and g1-m07 idle with scheduler headroom and normal pressure; both were Ready in the recent typed replica candidate lookup. Submitted the full native editor companion once in session 41112 using `--on=any` and the live typed client, with its normal 3,072 MB budget and 1,800-second worker cap. This exercises the new candidate ranking, diagnostics, CAS recovery, and lease cleanup without forcing stale placement. Transcript `🗑️generated/draw-editor-fleet-ranked-cas-dec03.log`. No local job was cancelled.

### Ranked retry terminal result

The managed ranked retry exited 2. No native test census was observed.

```text
test-file accepted by g1-m07.
g1-m07: declined (refused)
test-file accepted by g1-m14.
g1-m14: declined (refused)
g1-m01: declined (refused)
g1-m03: declined (refused)
no worker could take the operation: No other machine has headroom: run the action locally (15 workers, 1 compatible (pinned to g1-m03), 5 with headroom)
```

### Named placement after renewed g1-m14 headroom

Two fresh signed scheduler reads showed g1-m14 idle, normal pressure and advertising headroom. It was also in the Ready Darwin ARM64 replica list. Session 10584 submitted the full editor companion with the standard 3,072 MB budget and 1,800-second worker cap while the corresponding local request remained in memory admission. This is one new placement sample based on renewed eligibility. The transcript is `🗑️generated/draw-editor-fleet-m14-ready-dec03.log`.

The named attempt exited 2 with `g1-m14: declined (refused)` and a terminal no-headroom diagnostic showing 16 workers, one compatible and two with headroom. It produced no Cargo test census. Local admission was unaffected.

### Action-sized headroom differs from generic fleet status

The scheduler itself constructs the terminal compatibility and headroom counts in the pre-dispatch branch. Its `placementIdleCountV1` computes separate compatible and headroom totals and only proceeds when their intersection has a candidate. The signed status endpoint reports an idle claim using the generic admission calculation without the action peak. A later fresh g1-m14 row was idle and generally claimable, with 3,035 MiB free, default-width one at 1,536 MiB, and a nine-second memory class cooldown. The typed editor action requires 3,072 MiB. This later row demonstrates the distinction but cannot reconstruct the exact historical refusal. Platform-incompatible Linux and Windows workers independently advertised headroom. The named status endpoint exposes current liveness and no historical reason. An independent agent is checking whether action-sized ranking can prefer appropriately funded candidates before the client cap while retaining safe fallback.

### Typed action peak now reaches scheduler placement

The previous client encoded peak zero in the submitted action even though the worker used the full `remoteBudgetV1` effective memory budget. The client now carries that same effective budget in the scheduler’s existing peak property, allowing the placement predicate and memory-class cooldown to evaluate the typed action. The prior 3,035 MiB row cannot establish the exact historical refusal. The full related suites passed 23 tests and 382 assertions, and the parent independently reran the four ranking tests with 25 assertions. A fresh signed census of 16 workers had no idle, generally claimable Darwin ARM64 row even reporting the action’s 3,072 MiB. No new worker command was submitted. See [the peak binding and test report](typed-operation-scheduler-peak.md).

### Live placement with the corrected peak reached cache preflight

At the later sample g1-m14 reported idle and generally claimable, 3,270 MiB free, no cooldown, and appeared in the latest typed Ready list. Session 54348 submitted the exact editor companion, with explicit 3,072 MiB headroom and 3,072 MiB effective request. It exited 2 with `cache endpoint unreachable` before scheduler placement. It provides no live verdict on the peak binding or editor tests. The local editor request remained in physical admission.

A later read-only check reused the exact cache resolver from shipment preflight, found both endpoint and instance configured, and obtained HTTP 200 on `/healthz`. At the same time the signed scheduler census showed no idle and generally claimable Darwin ARM64 worker reporting 3,072 MiB for the editor action. No reoffer was issued.

### Fleet load telemetry failed on a cooldown streak

A signed read-only probe classified `GET /v1/fleet/load` HTTP 500 as a FleetLoad schema rejection at `/machines/0/claim/cooldowns/0/streak`. The independent signed scheduler `/status` returned HTTP 200, version 1 with 16 workers, one platform, three queued and seven executing. The scheduler remained responsive. The source owner resets a refusal streak to zero after success while retaining the active cooldown interval, and its closed schema requires at least one, matching the observed pointer. A later signed read returned HTTP 200 and no funded idle Darwin row. No worker was submitted during the telemetry failure, and no service was restarted.

The cooldown wire schema now documents and allows the zero streak that represents reset after an action succeeds during an active cooldown. It still rejects negative streaks. The real scheduler projection regression reproduced the prior validator failure, then passed both the production validator and Ajv. The parent reran the scoped suite, which exited zero with 12 tests and 74 assertions. The shared source fix has not been verified against a restarted or refreshed scheduler deployment. See [the cooldown regression report](fleet-cooldown-projection-dec03.md).

## Funded cross-platform readiness recheck

The combined signed load and official replica census found two workers with idle capacity and zero ready funded peers. Linux g1-m04 advertised 6,941 MiB and Windows g1-m05 advertised 5,468 MiB at the load sample. The settled local store gate was healthy. The current Linux readiness record reported workspace stage, running, attempt 49. The Windows record reported tools stage, running, attempt 193. Both records and heartbeats were fresh, and both platform families matched their requested routes. The replica matcher requires ready liveness, so neither worker was eligible for the Draw native companion. The readiness stages are owned by the workers. No dispatch or corrective mutation was attempted from this machine.

## Windows editor placement readiness

The fleet load sample reported 10,152 MiB free on g1-m05. Its readiness record at 15:29:04 UTC explicitly reported `ready:false`, `state:running`, stage `tools` (4/5), attempt 195 and reason `adopted`. The stage had a running process and recorded no refusal or terminal exit. The typed remote `test-file` worker checks replica readiness before resolving a cut or applying an overlay. A source-on-demand submission cannot bypass that gate. No worker job was launched.

## Windows tools deadline failure

The g1-m05 readiness record moved to `backoff` at epoch milliseconds 1796313207064. It records attempt 196, stage `tools`, exit 1, refusal `stage-failed`, and the next retry at 1796314343908. The tail identifies a Windows compiler consumer and integrity recheck failing after the original resource loan deadline expired. It says compiler helpers can be built on a later compile, but a first-failure latch then closes process admission and the tools stage exits 1. An owner audit is tracing budget and settlement. No remote editor work was placed. Local publisher 82234 remains live in admission, and the active browser receipt still identifies prior Wasm `774d8130d453`.

## Linux and macOS workspace blockers

The g1-m04 Linux workspace is explicitly waiting on disk collection. Its readiness record reported 71,445 free inodes against a 100,000 minimum, with collection progressing through compile caches. The g1-m14 macOS workspace reported `fleet-building` while another worker builds the same workspace digest. Its recent failed attempt recorded a missing `remoteCachePressureBytesV1` export and 18 live source changes. The export path is being checked against the current source, since the remote tail alone cannot establish that the issue survives locally. No build was dispatched.

## Linux advances and macOS export verification

A later g1-m04 readiness record reached the native stage on attempt 50. It reported `memory-low` with 8,834 MB free and 1,267 MB needed in the displayed fields. The record establishes a stage transition and does not report a new inode count or an end to its collector. The earlier disk-guard stop remained in the historical tail.

The current remote-cache owner exports `remoteCachePressureBytesV1`, the current static server import resolves, and both lightweight runtime import checks passed. The old g1-m14 tail describes a different run. No source edit was needed. [Current export evidence](remote-cache-pressure-export-research.md)

The Windows helper exception includes an expired mandatory integrity recheck. The current custody APIs do not expose enough settlement provenance to safely defer that aggregate. The deadline must remain enforced until the owner can prove integrity and cleanup independently of the optional helper’s result.

## Required setup and optional warmup

The fleet tools stage now declares and validates required-only warm scope. It runs all required steps and preserves role and backend selection. Optional helpers are deferred before entering their custody path. Tool setup without that declared scope still runs optional warmup. Five focused tests passed with 45 assertions. No remote deployment or editor dispatch has been observed. [Readiness change and verification](WINDOWS-TOOLS-DEADLINE-AUDIT.md)
