# 🧮️ Memory asked for a remote `cargo check`

Stage: `~/.local/share/semio/cargo-need-stage`, after `b7-source-stage` (which sits on `5a8-1-stage`) and `unit-timeline-stage`. Not landed. **Nothing was tested or typechecked: no red or green is proven.**

## Three faults and their fixes

| Fault | Fix |
| --- | --- |
| The measured peak was written below the temporary `memoRoot` of one run and deleted with it | one store function for writer and readers; the `memoRoot` parameter of the record is gone |
| A run stopped for lack of memory recorded nothing and was asked again with the same number | the typed cause teaches 1.5 × the requested MB (at least what it held, at most 16384) |
| A small warm run pulled the need down halfway | a workspace keeps its last 8 samples and uses the highest (`📏️measured/🧬️schema/🔣️.json`); test files keep their rule |

Found on the way: a failed `cargo check` (compile error) never reached the record, because the client returned on the fault first. It records now.

## Numbers (unchanged from the live tree)

| Case | MB asked |
| --- | --- |
| No record | 3072 |
| With a record | highest of 8 samples × 1.15, at least 2176, at most 16384 |

2176 stays: the schema says it is the fixed memory of the compiler broker and one compile unit. Hub samples (130 runs, 57 projects; 122 at or below 2176, 2 projects above 3072: 3400 and 4345) include warm runs, so they cannot refute that. The operation schema is not in the stage.

## What teaches, what does not

| End of a run | Typed cause | Teaches |
| --- | --- | --- |
| Worker stops it over its grant | `status.overGrant` (new) | yes, 1.5 × |
| Child killed, exit 137 | `result.cause.kind: "signal"` | yes, 1.5 × (same rule as compile units) |
| Cancel, time limit | `cancelled`, `timeout`, or a decline without `overGrant` | no |
| Refused at placement, preempted | refusal without `overGrant` | no |

The over-grant stop had no typed way to the requester, only a sentence. New chain: worker report (`status.overGrant`) → scheduler keeps it on the operation → server sends a `google.rpc.ErrorInfo` detail → offload client decodes it → remote operation client records it.

## A run beyond its request (read in the code, not run)

The request is the task's grant. Above the grant the warden queues an extra claim. With the machine above its free floor the run finishes. Above 110 % of the grant on a short machine (3 samples, 2 s apart) the worker stops it; the scheduler tries another worker with the same number or declines.

## On top of `unit-timeline-stage`

Six shared files (worker, server, scheduler, offload client, `🟦️.ts`, execution schema), merged three-way over their common base; their recorded base is now the unit-timeline version. Conflicts in worker, scheduler and offload client; both additions kept. `stage-overlap.py` shows no `BASE DIFFERS`.

| Scheduler case | `overGrant` in the answer | Their `refusals` list |
| --- | --- | --- |
| stopped, a later attempt completes | none (cleared on `completed`, and never attached to an OK status) | holds the `memory` refusal |
| stopped, then finally declined or failed back (codes 8, 14) | carried | — |
| cancelled (code 1) | none | — |

## Limits

- The next worker inside the same run is asked with the old number; the higher one applies to the next request.
- After 8 ordinary runs a taught sample drops out.
- The scheduler does not write `overGrant` to its journal: a restart between stop and answer loses it.
- A `rustc` killed inside Cargo ends as exit 101, not 137, and is not recognised by the kill rule.
- Two runs of one workspace ending at the same moment can lose one sample.

## Test files that must run

`O` = `…/🌐️remote-execution/🚀️offload/🛰️remote-operation`, `R` = `…/🌐️remote-execution`. Red = the named source file put back to its version below this stage (`unit-timeline`, else `b7-source`, else `5a8-1`, else live).

| Test file | Red without the change |
| --- | --- |
| `O/🧪️tests/🧱️workspace-peak/🟦️.ts` | `📏️measured/🟦️.ts` and client back: "fleet run records the peak of a check…" asks 3072 both times |
| same, "a warm run after a cold run…", "the ninth sample…" | old halving rule: the need falls below 4600 and 5750 |
| same, "a stop over the grant…", "a kill…", "a taught need…" | no teaching: the need stays at the earlier value |
| same, "a compile error teaches its peak" | record after the fault return: stays 3072 |
| same, "the over-grant stop … typed cause" | without the scheduler or server line: `undefined`; without the decoder the file does not load |
| same, "a cancel and a time limit…" | guard only: green with and without |
| same, "an attempt after an over-grant stop that completes…" | guard against `overGrant` on a success; red if `finish` attaches it to any status and the `delete` is removed |
| `O/🧪️tests/📏️measured/measured.test.ts` ("…a file never offloaded converges") | `📏️measured/🟦️.ts` and client back: the peak stays unrecorded |

Also run (changed code, not red proofs): `O/⌨️command/🧪️tests/placement-budget.test.ts`, `O/🧪️tests/📏️measured/floor.test.ts`, `O/🧪️tests/🟦️.ts`, `O/🧪️tests/🚑️no-result/🟦️.ts`, `O/🧪️tests/no-cut.test.ts`, `O/🧪️tests/waiting.test.ts`, `R/🧪️tests/✋️over-grant/🟦️.ts`, all of `R/🗓️scheduler/🧪️tests/` (unit-timeline's included), and the tests of the offload client and server.

Typecheck: every `.ts` file in the stage.

## Vectors

The Python model `🧱️workspace-peak/🐍️.py` wrote `🔣️.json` (imported by a wrapper against the stage, exit 0; `--check` not run): 9 histories of asks.

## Earlier runs and left-over folders

| Run | Result |
| --- | --- |
| workspace-peak test on a first red overlay | exit 130: cancelled after 2417 s while the overlay was still built; no test ran |
| `measured.test.ts`, same overlay | stopped on order; no test ran |

Not needed any more, left in place: `~/.local/share/semio/cargo-need-check`, `cargo-need-red`, `cargo-need-base`, and `cargo-need-compose.py` in this folder (all hold old content).
