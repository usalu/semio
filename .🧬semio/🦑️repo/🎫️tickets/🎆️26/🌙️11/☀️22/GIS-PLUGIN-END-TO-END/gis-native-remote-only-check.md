# GIS Native Remote-Only Check

On 2026-12-02, `repo test-file --help --lang=en` described the suite's native caller grant and local process route but exposed no remote-only or fail-closed option. `repo fleet status --section offload --lang=en` reported 3,455 offloaded units and 44,203 local fallbacks, including 340 deadline fallbacks. A longer deadline therefore does not establish a guarantee against local compilation. Do not launch the native Map and Terrain test files on this host while local compilation cannot be admitted safely.

`repo fleet status --section fleet --lang=en` reported 16 machines, with macOS workers g1-m10 and g1-m14 idle and advertising one test-file slot each at the snapshot. This is availability information, not a reservation or proof that the native Cargo work is eligible or fail-closed. The host memory section reported pressure warning and 3,703 MB swap.

`repo remote-execution --help --lang=en` documents a separate fail-closed path for hermetic Bazel actions when `SEMIO_REMOTE_EXECUTION_ENDPOINT` is configured; an unreachable service fails the build. It does not establish that the canonical `repo test-file` native suite runs as a hermetic Bazel action, nor that an eligible endpoint and compatible worker are available. No supported true remote-only command for this particular verification was established. The documented `remote-execution workers` command starts a worker and is not a status query. Status and fleet checks can be repeated with:

```sh
repo fleet status --section offload --lang=en
repo fleet status --section fleet --lang=en
repo fleet status --section memory --lang=en
repo test-file --help --lang=en
repo remote-execution --help --lang=en
repo remote-execution status --lang=en
```

The last status command was cancelled during source admission on the pressured host; no endpoint availability was verified. No native test was run as part of this check.

## Map v2 Worker and Retry Trace

The Map v2 log shows g1-m01 compiler output followed by repeated generic queued and executing messages. It does not identify a later worker or state why output from g1-m01 ceased. A lack of streamed output alone does not establish that the worker stopped: the checkout-test worker's chunk stream stops on a failed write or after its 4,096-chunk limit, with remaining output returned at completion.

The checkout-test client moves to another candidate on `no-idle-machine`, `no-compatible-worker`, `queue-timeout`, `worker-policy`, or unmet worker needs; an actual test verdict returns directly. The underlying execution client can also observe the same operation transition from executing to queued and back when the scheduler requeues it. Scheduler heartbeat requeues an assigned task that the worker no longer reports after the lease. Thus worker loss can move work before the Cargo budget expires, but these generic stage messages do not prove that happened here. The execution deadline begins on first execution and is not reset when a scheduler moves the operation.

The readiness sidecar has a 600,000 ms stall rule for its stages, scaled by machine speed. This audit did not establish that it governs checkout-test children, and found no evidence that checkout-test automatically abandons a healthy running worker after ten minutes. No new tests or workers were started.

## Remote-only test-file route

`repo test-file --remote-only --json -- <checkout-relative-test-file>` is now an explicit bounded option. It uses the existing checkout-test worker offer with the existing validated Original and worker protocol, forcing an offer independently of the local host preference. A no-worker, capacity, transport or other local-fallback outcome becomes a failed structured file row and never enters local needs, admission or runner. An unavailable remote port and a non-runnable route also fail closed. Existing modes, including `SEMIO_TEST_FILE_OFFLOAD=always` preference, are unchanged; worker invocations still pass no remote-only flag and force offloading off. This capability does not guarantee an eligible worker or a passing test.

The neutral fixture covers absent workers, capacity refusal, lost response and successful remote verdict, with Ajv and SQLite checks. Targeted remote-only and forced-offer tests passed 6 tests / 38 assertions; the parser/catalogue tests passed 2 / 62 with an independent Python option parser; the real checkout worker forced-off test passed 1 / 32; and the bilingual full help snapshot test passed 1 / 203. The prior full remote suite passed 18 tests / 118 assertions with a 15-second per-test timeout; a later broad combined run was cancelled under current host load, so it is not claimed complete. The help now names runner-supported test files rather than only TypeScript/JavaScript. No real remote dispatch or native compiler was started.

A further focused fixture verifies that a remote-only capacity refusal does not inspect or provision declared local tools (1 test / 2 assertions). The independent Python argument corpus now includes both the accepted flag and rejection of a valued spelling. A repeat of the combined tests stalled under current load after two passing cases and was stopped by its owner; the isolated new check passed.

## Content Store Follow-up

Two subsequent remote-only GIS requests both returned `Content store unreachable` / socket close at `192.168.178.70:6094` after the shared source snapshot, as reported by the requesting agent. The earlier longer-budget Map retry also reported `Content store unreachable`, while the earlier 15:38 status probe reported the same endpoint reachable and authorised. These observations show recurrence with an intervening successful probe, but cannot distinguish a temporary owner outage from an intermittent transport or service fault, or prove the cause of either failure.

The current local fleet facts name generation 13 publisher `g1-server`, port 6094, with one cache candidate, `http://192.168.178.70:6094`; `selectedEndpoint` is null in that snapshot. The same facts identify the execution endpoint separately at port 8980. No second cache candidate or configured automatic failover is evidenced by these facts. Earlier ticket evidence describes fleet-facts endpoint discovery and signed machine identity; an operator endpoint override exists, but no alternative valid endpoint was established, so inventing one would not be a supported failover.

`repo fleet status --section cas --lang=en` reported the local host store with 4.4 GiB used and 9.0 GiB above its reserve, not the named remote owner's health. `repo doctor --only=caches,storage --lang=en` reported no errors or warnings locally. Neither clears the remote socket failure. A fresh `repo remote-cache status --lang=en` was cancelled during source admission on the loaded host before returning a probe; fleet findings and sources readers also did not return promptly and were cancelled. No worker, native test or repair was started for this follow-up. When capacity permits, the supported read-only discovery/probe is `repo remote-cache status --lang=en`; its successful response would still be a point-in-time observation rather than proof of sustained availability.
