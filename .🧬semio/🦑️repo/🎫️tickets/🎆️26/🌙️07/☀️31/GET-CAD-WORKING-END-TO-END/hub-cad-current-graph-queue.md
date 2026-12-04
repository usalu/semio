# Authenticated Hub graph queue

The current `watch-cad-managed-after-warm.py --label gated-2` owner PID 60321 has child PID 58751 running `repo run os-hub-ts:two-client-e2e --configuration=release ... --testNamePattern=authenticated CAD root`. Its log records source digest `d93e7b66e8ae` for a command reading the live working tree; that is not an immutable source snapshot. It was admitted to a 512 MiB host grant and requests a one-target graph plan. Its log reports one occupied slice worker and one load ahead, with no recent progress reported to this client.

The repository resident service status identifies host PID 58714, instance `981de6c291bd2457`, and two in-flight plans. Its only slice worker PID 58918 held the `selections/2f245baf...44acc64` scoped owner checkpoint. The resident service log identifies a selected compile closure of 625 owners, including `@semio-tech/norm-din4108-rs` (557), `@semio-tech/norm-din4108` (54) and `repo-mcp` (11). The same worker subsequently advanced the selected inference from 552 to at least 571 of 623 projects with intermittent memory-headroom waits. A paused or stale progress indication in the waiting Hub client is therefore not proof the active graph slice made no progress. The identity of the submitting client for that ahead plan was not established.

The current direct `repo test-file --dry-run` for the CAD root smoke still selects plain Vitest, no launcher, a 300-second budget and no owning table. That route does not create the Original signed Hub Script invocation required by the real isolated Host and release catalog publication. A direct BundleScript was previously refused for missing Original authority. No newly declared graph-free owner or authenticated alternate was found, and a synthetic catalog would not satisfy the gate. The actionable normal path remains the existing managed Hub owner after the single selected-slice queue advances, followed by its real release producer and authenticated test; the waiting owner must not be duplicated. No graph, process, server or cache was changed.


## Later live owner sample

The Hub stderr log continued beyond the apparent 1,142-second pause and reached 1,275 seconds at the sample. Watcher PID 60321 and its owned repo run PID 58751 were alive; no Hub test or terminal receipt was visible. The 21,600-second watcher timeout had not elapsed and the selected CAD test phase had not visibly started.

Resident host PID 58714 remained alive, but the previously observed slice PID 58918 was absent. The host log had reported multiple completed 623/623 selected inference passes, followed by a graph-plan memory upgrade wait from 5,238 to 7,682 MiB and then a new 6,553 MiB graph-plan wait. Current capacity listed that graph request waiting with negative effective headroom. There was no captured slice-worker terminal or reason, so its disappearance is not attributed to a kill, timeout or successful completion. The waiting client continues to report one load ahead; no intervention was made.


## Latest read-only capacity sample

The watcher PID 60321 and managed child PID 58751 remained alive; the child reported one resident slice load ahead at 2,597 seconds. Resident host PID 58714 remained alive, while earlier worker PID 58918 was absent. Capacity reported a graph-plan request for 6,553 MiB waiting with 4,507 MiB available and 1,117 MiB spare, while two Cargo orchestration grants were running. No captured terminal attributes the old worker disappearance to success or failure. The supported authenticated route remains the existing managed request; no graph-free Original-authorized alternative has been established. Progress depends on sufficient admitted graph capacity and completion or refusal of the ahead load. The waiting process has not emitted evidence proving that it loaded the new exact-test budget or that its parent grant can fund it. No process or graph state was changed.


## Resident forward activity

At a later sample the Hub request remained alive and queued at 3,578 seconds without a typed timeout. The resident graph-plan grant had grown from 3,229 to 4,370 MiB. Its live child PID 77168 matched the PID in the fresh slice-memory observation; scoped discovery advanced from 66 to 93 of 600, with five completed owner checks, 576 verified memo rows and zero restored owner checkpoints. The active owner was repo-mcp. This demonstrates activity in the ahead load, not completion of the waiting Hub slice. The queued attempt’s actual deadline was not established; the separate 3,600,000 ms native projection limit does not by itself prove a timeout for this queue. No processes or resource state were changed.


## Later resident activity

The same resident worker PID 77168 progressed from scoped discovery to reading owners in round two, at 333 of 3,600 with a five-second-old observation and 86.6% sampled CPU. The managed Hub child remained alive and queued one load behind at 4,218 seconds; the watcher had not started the Hub native launcher. No earlier nonduplicating route was evidenced while the resident worker was occupied. No new run was started.


## Shared build lease sample

The Stdio descriptor owner explicitly waited on Wasm-owned wrapper PID 43284 for `wit_bindgen_core`, with a bounded wait and reuse of the stored result, while its log also showed other units beginning compilation. The resident slice advanced to 681 of 3,600 in round two, and the Hub owner remained queued one load behind. Capacity was tight with warning pressure and negative spare. No supported action was established that would advance these existing stages without competing for the same resources or bypassing the shared-unit owner; wait for their own outcomes and assess a typed refusal if one occurs. No active owner was changed.


## Resident slice cancellation and Hub handover

The host warden reported cancellation of the ahead slice worker PID 77168 under critical pressure: its measured 6,955 MiB exceeded the 4,370 MiB grant by 2,585 MiB. The prior 713/3,600 round-two observation is stale and the worker is absent; the evidence is cancellation rather than successful completion. The resident host PID 58714, managed Hub PID 58751, and watcher PID 60321 remain alive. The Hub log now resets its displayed slice timer to zero and reports its minimal load is not fundable despite zero other loads ahead. Capacity showed no graph-plan grant or pending graph-plan request in that sample, only the resident’s small run grant. This is not a selected Hub launch or terminal result. No action was taken.


## Run-alone progress ownership

The resident slice-pool implementation emits the `alone-waiting` decision both while its current run-alone claimant waits for `running.size` to drain and while another request owns `aloneBy`; its displayed `used` is the number of running graph loads, not the number of host capacity grants. Zero therefore does not identify which request owns the exclusive turn or establish that the waiting Hub has submitted a broker request. The sampled capacity had no pending graph-plan reservation, 77 MiB spare and two active Cargo grants; it did not establish a stale reservation or a minimum above the host ceiling. The former 4,370 MiB graph grant had disappeared. The resident’s own `host-3267c4eec4f8.log` records PID 77168 SIGKILL after 1,984,838 ms, 6,957 MiB peak and 4,370 MiB grant. No capacity or process state was changed.
