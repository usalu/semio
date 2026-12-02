# Serial Browser Capacity Batches

`browser-serial-batch.py` runs canonical `run-forest-render.sh` scenarios serially under one outer capacity reservation. The light stage contains panels, docs, place, steps, transfer, history and viewer. The heavy stage contains historyedit, world, all six machine scenarios, interactions, cancel-load, load-trace and role-cycle. Three independent world chains remain separate. A batch or subset is evidence for its own cases; it does not by itself replace the complete 19-scenario gate.

Supply a fresh prefix, the stage, and optionally distinct case names from that stage. The selected cases run in canonical stage order; unknown, duplicate or wrong-stage names are refused. Set both expected identity pairs as `wasmSha256 provenanceSha256`. For example:

```zsh
repo capacity run --memory=1800 --cpu=1 -- python3 "$T/browser-serial-batch.py" fresh-prefix light panels place steps
repo capacity run --memory=2600 --cpu=1 -- python3 "$T/browser-serial-batch.py" another-prefix heavy
```

The helper requires the inherited grant identity and a matching plan with sufficient memory. It passes the same host ledger and grant environment to each child, sets a fresh scheduler directory per child, and requests the stage's matching memory from the existing child runner. The capacity source's inheritance path reuses a live parent grant; the inner explicit-memory command still validates the live retained reservation. Receipt and report checks cover the scenario digest, full step count, passing status, console errors and both publication identities. Each case has a fresh claim, supervisor log and original runner outputs; the batch JSON records pending, running, passed, failed or cancelled. Case failures do not stop the remaining selection; controller cancellation does.

The mock test checked default and subset membership, duplicate and out-of-stage refusal, fresh-tag refusal, serial continuation after failure, report identity rejection, cancellation, stage memory and preservation of the host grant and ledger while changing the nested scheduler directory. No browser was started by the test. The separate real parent/child capacity inheritance probe is owned by the coordinator; the mocks alone do not prove live ledger behavior.

The real 256 MB parent and child test completed with exit 0. Both commands reported the same live grant under separate scheduler directories. Existing explicit subset invocations remain supported; `run-grouped-browser-acceptance.sh` runs the full light stage under 1,800 MB and the heavy stage and three world chains under a separate 2,600 MB reservation for a fresh candidate.


## Preview Readiness

When `BROWSER_PREVIEW_PID` identifies the already owned preview supervisor, the batch checks that the process is alive and its `PROCESS_URL` endpoint (default `http://127.0.0.1:6022/`) responds before each selected case. It retries an unreachable endpoint for at most 300 seconds, configurable through `BROWSER_PREVIEW_WAIT_SECONDS` from 1 to 3600. The batch does not start a preview. A dead supervisor, timeout or cancellation records the current case as failed or cancelled without spawning a browser, and leaves later cases pending. With the PID unset the original behavior is unchanged. Caller-owned publication identity and served-activation checks remain necessary.

The Python mock suite passed readiness after a transient outage, timeout, dead supervisor, cancellation, per-case waiting and no-spawn on failed readiness, alongside the existing admission and receipt checks. No browser or preview was launched for the test.
