# 🛰️ Fleet-only units on the hub (agent `growth`, 26 December)

Stage: `~/.local/share/semio/remote-charge-stage` (8 files), after `common-batch-6a-stage`. Not landed.

## Measured (pid 13512, about 17:21)

- The 618/645/663 MB requests come from the installed native broker: the predicted `rustc` peak less the grant, as `--hold-capacity-growth-v1` children.
- They belong to the three clients with a local `repo rustc` child. The seven clients that waited on workers asked for nothing. The premise "a remote unit is charged like a local one" does not hold.
- Offload log (`.cache/b/r/m/u/x/offload.jsonl`): `pack_error` 17:10:22 and `value_edit` 17:14:02 `infrastructure, deadline 30000 ms`; `job_park` 17:16:39 `queue-timeout, connect`.
- Since 17:05, all units: 111 remote runs, 9 of those deadlines, 2 queue timeouts, 1 failed offer preparation.
- Ten clients: the job pool of that Cargo run is capped at 10 ("1 of 10 job(s)"), and each waiting wrapper holds one token. No light-slot limit is set; `SEMIO_OFFLOAD_FLEET_SLOTS=42`.

## Cause

Fleet-only already forces the offer (`fleetRequired`), but any failed offer fell back to a local compile.

## Change (TypeScript only, `🗃️unit-cache/🛰️fleet-only`)

- A decline that can pass (workers restarting, queue, cache, upload) is offered again after 5 s, doubling to 60 s, for at most 10 minutes. Then the unit exits 75 with the `[admission-tempfail]` tag, so `repo cargo` runs the build again.
- A decline no worker can lift, and ineligible units (proc macro, build script, crate type, not `.rs`), compile locally with the usual admission and growth. They lend nothing.
- While it waits for a worker, a wrapper puts its job token into the pool and takes it back before it compiles or ends.
- `script.ts` and `core.ts` are a three-way merge with 6a (no conflicts).

## The bound is per machine

- One directory for all runs, checkouts and stores of the user: `<host capacity directory>/offload-lent` (here `~/Library/Caches/semio/host-capacity/offload-lent`): one marker per lent token (`<pid>-<nonce>`) and the start of the wave (`since`).
- Allowance: 4, plus 4 every 15 s, at most 24, at most the free fleet slots, at most what memory above 4096 MB carries at 128 MB per client. A lender writes its marker first and withdraws if the markers then exceed it, so racing runs lend less, never more.
- A dead holder: its keeper takes the token back and removes the marker. If the keeper dies too, the next lender removes the marker because the pid is dead. A reused pid keeps a marker counted (lends less).

## Every way out, SIGKILL included

- Each lent token has a keeper: a small `sh` process, reparented out of the wrapper's process tree, that waits for the end of the wrapper's input pipe. A take-back, any exit and any signal close that pipe; the keeper then reads one token and removes the marker.
- What Cargo does when a client is killed: it reports the unit failed and releases the token it held for that job. It knows nothing of the lent one, so without a keeper the pool keeps one token too many until the run ends. With `--keep-going` it goes on; without it, it waits for the running units and ends.
- The take-back is not immediate: the keeper queues for a free token beside Cargo, which has units waiting.
- Not covered: the keeper itself is killed (one surplus token until the run ends). No lending on Windows (named semaphore).

## Proof with a real Cargo

Scratch workspace of 12 empty crates, stand-in wrapper that sleeps 3 s per unit and uses the staged module, `repo tools exec --light cargo -- build -j 2`. The run had one job: without lending never more than one unit ran at once.

| run | most units at once | wall time of the unit phase |
|---|---|---|
| no lending | 1 | 41.7 s |
| lending | 5 (7 of 12 units lent) | 23.1 s |
| one client SIGKILLed after a bare lend | 2 until the end | 25.8 s |
| one client SIGKILLed with the keeper | 2, back to 1 about 6 s later | - |

In a first keeper run the pool was still at 2 when the 12 units ended; in the logged second run the keeper got its token at the first try after 6 s. How long a take-back takes under load is not measured, and a lender that finished waits for it too.

## Tests

- `🛰️fleet-only/🧪️tests`: 3 pass: placement and allowance vectors against a Python reference; exit vectors (take-back, exit without it, SIGTERM, SIGKILL) on a real fifo; the shared allowance of two runs.
- 42 existing wrapper test files, one at a time, on 5a3 + 6a + this stage: 34 pass. The other 8 fail the same way on 5a3 + 6a without this stage (proc-macro source paths, startup trace, two in the main suite, cutoff, metadata, worker-fit gate timeout, incremental, registry). One further timeout in the main suite did not repeat on a rerun alone.
- **Not run:** typecheck (forbidden for now), no end-to-end run of the real wrapper in fleet-only mode.

## Limits

- The bounds are policy numbers, not measurements. 128 MB per client is about twice the largest of nine sampled clients (37 to 65 MB).
- Upload capacity is not measured: the cap of 24 and the ramp stand in for it.
- Waiting clients are not booked one by one; they are processes of the Cargo grant's tree.
- A requeue is a unit failure to Cargo, so the run ends once its running units finish, and starts again.

## Overlap

- `6a`: merged into this stage. No shared file with `growth-loop-stage`, `dispatch`, `upload` or `cache-wedge`.
