# 🫱️ Every lent unit leaves a line (31 December 2026)

Stage: `~/.local/share/semio/every-lent-unit-leaves-a-line-stage`, after `a-worker-without-its-sandbox-takes-no-units-stage` and `lent-work-runs-behind-the-machines-own-stage`. **Nothing was run** (no test, typecheck or stage run). Done: single-file syntax check, `stage-reach.py`, `stage-sum.py`, the Python model alone against the case file (lines and kept days equal), the script on the hub (answers "no record", as expected before landing).

Sum: `4c56e0cf9c4b625937fbf64c76b784e23e7bb0691e7fa44e3950d765ce65a8f0` (9 files). `stage-reach.py`: clean, no native input; 2 landing steps.

## What existed already (read on the hub)

No record names every lent action and its end.

| Where | What it holds | Why it does not answer |
|---|---|---|
| `.cache/f/sidecars/build-scheduler.counters.json` | per origin `offload.<m>`: `offloadedIn`, `offloadedOut`, `refused` | cumulative counts, no action |
| `.cache/f/sidecars/build-scheduler.operations.json` | journal of open operations (id, action, platform, requester, worker, running ms) | gone when they end |
| `.cache/f/sidecars/build-scheduler.log`, `.log.1` | refused, declined, retried (action prefix), summaries | `assigned` and `completed` are not logged; 1 MiB rotation |
| `.cache/f/offload-counters/{out,fellBack,refused}` | the hub's own requester ticks | a byte per event |
| `.cache/b/r/m/u/x/offload.jsonl` (requester's unit cache) | `atMs, crate, key` (unit key), `origin` (worker), `milliseconds`, bytes, phases | only the units this machine asked for; other requesters' `.cache` is closed |
| metric `exec.offload.in` | catalogued | said to be never written (not checked further) |
| cache server `fleet/provenance.jsonl` | `y` (key), `o` (producer), `t`, `f`, `u` (unit) | no reader |
| cache server `fleet/consumption.json` | `producer>consumer`: `hits`, `units` | no keys, cumulative |
| cache server `.retention/evictions.jsonl` | drop rows with `lastReadMs` | no reader, only dropped entries |

## What changed (paths below `RE` = `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution`)

- `RE/🗓️scheduler/🫱️lent/{🟦️.ts,🧬️schema/🔣️.json}` (new): the record. One line per attempt on a worker, `.cache/f/sidecars/build-scheduler.lent/<UTC day>.jsonl`; 7 days, 32 MiB a day, 4,096 lines waiting, appended every 5 s in the background; a failure is said once.
- Fields: `at, operation, attempt, action, requester, worker (origin), kind (unit | test | operation:<name>), crate, declaredMegabytes, peakMegabytes, niceness, waitSeconds, runSeconds, executionSeconds (the command alone), end (completed | failed | refused | cancelled | lost), exitCode, code, cause, key`. No command line, message or path.
- `RE/🗓️scheduler/🟦️.ts` (base live): 7 added lines and calls (option `lent`; hand-out, heartbeat, report, finish, requeue).
- `RE/🛰️sidecar/🗓️scheduler/🟦️.ts`: opens and closes the record.
- `RE/👷️worker/🟦️.ts` (base: the text of `lent-work-runs-behind-…`): the report gets the optional `ran {niceness, crate, peakMegabytes}`; the nice value is read from the started process after it was lowered.
- `RE/🟦️.ts`: `ran` is added to `TaskResult` for TypeScript only, like `need.withheld`, so the schema compiled into the native program stays.
- Tests: `RE/🗓️scheduler/🧪️tests/🫱️lent/{🔣️.json,🟦️.ts,🐍️.py}`.

Script: `what-an-opening-brought.py <worker> <from ISO> <to ISO>` in this folder, from the checkout root on the hub.

## Restored later by another machine: cannot be read today

The record's `key` is the action key under which the scheduler stores the result. Other machines restore a compiled unit under its **unit key**, published by the requester. Two things are missing, and the script says so instead of estimating:

1. The unit key in the line: the action does not carry it (the requester would have to send it outside the action digest).
2. A line at the cache server for the first read of a key by an origin other than its producer: `consume(…)` in `🌐️remote-cache/🧾️provenance` has key and consumer but only adds to the pair counts. The consumer to leave out is the requester and the worker.

## Tests to run (not run)

```
RE/🗓️scheduler/🧪️tests/🫱️lent/🟦️.ts
RE/👷️worker/🧪️tests/🪜️behind-its-own/🟦️.ts
RE/👷️worker/🧪️tests/🟦️.ts
RE/🗓️scheduler/🧪️tests/🟦️.ts
RE/🗓️scheduler/🧪️tests/🤝️handoff/🟦️.ts
RE/🧪️tests/🟦️.ts
```


Red on live (module, schema and test laid on live without the scheduler, worker and `🟦️.ts` changes): in "the scheduler writes one line for a lost worker and one for the worker that completes the action", `expect(memory.lines().map(…)).toEqual([["g1-m01",1,"lost",5,…],["g1-m02",2,"completed",7,10,<key>]])` gets `[]`; "a real worker reports the nice value…" never gets a line; the `ran` shape is refused.

## Doubts

- **Order of landing:** a worker with this code sends `ran`; a scheduler process that still runs the old code refuses the report, and the worker then reports the task `failed` (code 14). The hub's scheduler must have restarted with the new `RE/🟦️.ts` before workers get the new worker file. `stage-reach.py` puts both in step 2: split the worker file into a step of its own.
- `key` says the write of the result was admitted, not that it succeeded.
- `runSeconds` is hand-out to end (with transfer); `executionSeconds` and `niceness`, `crate` are absent from older workers; `niceness` and `crate` are also absent for a lost or silently cancelled task.
- An operation restored after a scheduler restart whose worker never returns gets a line with an empty `worker`; `waitSeconds` of a restored one is 0.
- `workers-offer-their-execution-program-stage` also changes the scheduler sidecar, and `room-is-judged-at-the-units-size-stage` and later ones the scheduler: they rebase on this.
- g1-m12 holds an unsent old copy of `RE/🟦️.ts`.
- Existing tests that build a `TaskResult` or the scheduler were not searched for new expectations.

## Split in two, 31 December, 05:33 (the parts above describe both together)

The landing risk named above is why: a worker that sends `ran` to a scheduler still on the old code gets its report refused, and the job counts as failed.

| Order | Stage | Sum | Bases |
|---|---|---|---|
| 1 | `every-lent-unit-leaves-a-line-stage`, 8 files: the record, the scheduler, the shape that accepts `ran` | b613cc73… | all live; needs no other stage |
| 2 | `a-worker-says-how-a-lent-unit-ran-stage`, 2 files: the worker sends nice value, crate and peak | 0f0daccd… | after `lent-work-runs-behind-the-machines-own` and 1 |

**Stage 2 may land only after the hub's scheduler has started anew with stage 1.** Proof: the hub's process of the scheduler is younger than the landing of 1, and `.cache/f/sidecars/build-scheduler.lent/` holds a line.
Until 2 is live, nice value and crate are missing in the lines; everything else is there.
Tests queued: 1 alone (4 files); both on top of the four stages before them (`lent-units-in-six-CHECK-ONLY-stage`, 3 files). Nothing has run yet.
