# 🛰️ Fleet-only units on the hub (agent `growth`, 26 December)

Stage: `~/.local/share/semio/remote-charge-stage`, after `common-batch-5a3-stage`. Not landed.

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
- A decline no worker can lift, and ineligible units (proc macro, build script, crate type, not `.rs`), compile locally with the usual admission and growth.
- While it waits for a worker, a wrapper puts its job token back into the pool and takes one back before it compiles or ends. Bound: ramp 4 more every 15 s, at most 24, at most the free fleet slots, and at most what memory above 4096 MB carries at 128 MB per client.
- The native binary is untouched and needs no change.

## Tests

- `🛰️fleet-only/🧪️tests/🟦️.ts`: 2 pass (shared vectors, Python reference, a real fifo pool). Vectors: remote certain, refused then local, build script, no free fleet slot.
- The four staged `.ts` files parse.
- **Not run:** typecheck (forbidden for now), and no end-to-end run of the wrapper. That `script.ts` and `core.ts` call the module correctly is checked by reading only. That Cargo starts further units for a lent token is inferred from the jobserver protocol, not measured.

## Limits

- The bounds are policy numbers, not measurements. 128 MB per client is about twice the largest of nine sampled clients (37 to 65 MB); no p95 over time was taken.
- Upload capacity is not measured: the cap of 24 and the ramp stand in for it.
- Waiting clients are not booked one by one; they are processes of the Cargo grant's tree.
- A requeue is a unit failure to Cargo, so the run ends once its running units finish, and starts again.
- If a wrapper is killed while its token is lent, the pool keeps one extra token until the run ends.

## Overlap

- `common-batch-5a3-stage` and `6a` change `📜️script.ts` and `📜️core.ts`. This stage is built on 5a3; `6a` needs a three-way merge (not tried).
- No shared file with `growth-loop-stage`, `dispatch`, `upload` or `cache-wedge`.
