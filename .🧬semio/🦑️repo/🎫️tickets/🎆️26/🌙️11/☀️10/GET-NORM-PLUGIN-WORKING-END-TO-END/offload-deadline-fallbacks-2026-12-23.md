# Units that fell back to this machine after an infrastructure error, EN 1996, 23 December

Source: `x/offload.jsonl` (lane `p871e8`), the unit cost records `c/*.cost`, `repo remote-execution status` and `repo fleet status --section=hosts` (both after the runs). Read only.

## Which deadline, at which stage

| | large (03:38-04:26) | small (04:27-04:37) |
|---|---|---|
| Fallbacks | 17 | 43 |
| Execution deadline 30 s (the floor) | 7 | 37 |
| Execution deadline 90 s (unit never measured) | 10 | 0 |
| Offer preparation over its budget (30 s, before anything was sent) | 0 | 6 |
| Summed wait of those units before compiling here | 1,221 s (median 92 s) | 2,018 s (median 47 s) |

- The deadline counts from the moment the unit **executes**. Queueing is not it (scheduler queue wait p90 0.9 s), download is not reached, and building and uploading the action comes before it (median 1.6 s large, 8.3 s small).
- The sums are unit seconds with up to 12 units waiting side by side, not wall time. 2,018 s over 12 jobs is about 3 of the small run's 10 minutes, an upper figure.
- Compiling the late units here is cheap: the recorded local cost of the 50 distinct late crates of both runs has median 6 s, p90 12 s; 3 are above 15 s.

## Which worker

Not recorded: a late unit's row names no worker (the client learns it only with a result). What the successful units show:

| Small run | Units | queue and execute, median | compile (run), median |
|---|---|---|---|
| `g1-server` | 19 | 25.5 s | 14.5 s |
| `g1-m06` | 3 | 35.7 s | 6.9 s |
| `g1-m07` | 1 | 38.9 s | 5.9 s |

In the large run the main workers were Mini-6 (194 units, compile 1.1 s median) and `g1-m10` (186, 1.5 s); the server took none. So the late units of the small run are concentrated where the server was the only large taker. At 04:46 the server showed load 51.8 on 10 cores, 99 % CPU, 4.3 GB swap (measured after the runs, not during them). That the late units ran on the server is inferred, not proven.

## Upload rate and cache pressure

- Our upload rate: no evidence that it matters for the deadline. A late unit uploaded 4 to 74 blobs (`bytesUploaded` is a blob count, not bytes) and the upload phase is outside the deadline.
- Cache pressure on the server: no lost inputs (no `offload-reuploaded` row). Whether the cache server's own work slows the compiles on that machine is not measured.

## Why cheap units go out at all

`fleetFirstPlacementV1`: on a machine that is pressured, short of spare memory (below 8 GiB) or loaded, every unit that costs **1 s** or more goes to the fleet; only a calm "large build" compares with the measured round trip. On a 16 GB machine the spare-memory trigger is normally on (inferred; the trigger of a unit is not journaled). That night the round trip was 42 s median (small run) against 6 s of compiling here.

## What helps

| Setting | Verdict |
|---|---|
| `SEMIO_OFFLOAD_FLEET_FIRST=off` for a run | Acts at once, no code. Units then take a free local slot and go out only when this machine cannot take them. Fits repeat runs (small after large); **not** advised for a run on a new lane, where the large run's offload was fast (median 7 s) and carried 499 units. Effect not measured |
| `offload-slow-fleet-keeps-cheap-units.patch` | The durable form: once the measured overhead reaches 20 s, a unit cheaper than the round trip stays here whatever this machine's state. Below that nothing changes, and the estimate decays back (half-life 10 min), so offload resumes by itself. **Not applied**; type check without new messages, the Python model agrees on all 39 vectors, the TypeScript test has not run |
| Longer deadline | No: a late unit compiles here in seconds, waiting longer costs more |
| Another worker before falling back | No: `deadline` is not a retried cause, and a second attempt would add another 30 s |
| Fewer units at once | No evidence either way |

Apply: `git apply -p1 "$T/offload-slow-fleet-keeps-cheap-units.patch"`; reverse with `-R`. The wrapper that loads the rule is `unit-cache/📜️script.ts`; a run sealed before the apply keeps the old rule.
