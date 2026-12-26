# 🎟️ Typecheck booking and hub admission, 2026-12-25

Stage: `~/.local/share/semio/typecheck-booking-stage` (16 files). Prepared only: nothing landed, no gate, no cargo, no restart.
`LIB` = `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build`, `HC` = `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity`. Line numbers are of the live tree.

## A. Who started the typecheck

A local agent on g1-server through the repo MCP `typecheck` tool. Not a land check, not a remote job.

Measured (`ps` ancestry of the grant holder while it was still alive, 22:18 CET):

    Claude.app 65160 > claude session 87808 (started 21:11:18) > repo mcp 87869
    > repo typecheck --json --no-importers -- <ShellHost files> 79303 (22:06:56)
    > door / door-kernel 79308, 79690, 79699 > checkout /Users/ueli/.l/3f08/s/repo 81371, 81813
    > grant holder 81823 (22:08:07)

- Run record `.cache/f/runs/20261225T210656396Z-79303-ckwq05` is that command.
- Its selection configuration `workspace-c935f35a5d4359cd9dec0722.tsconfig.json` (written 22:08:12, under cache `5ae39e9ffb63`) lists 7 files and extends `/Users/ueli/.l/3f08/s/repo/tsconfig.json`.
- `.l/3f08/s/repo` is the door's frozen checkout of an ordinary command, not only of land checks.

Inferred: tsc 82043 belonged to holder 81823 (your observation; the process had exited when I looked).

## B. Why 2048 MB

Small selection, declared 1024 MB, ratio capped at 2.0.

- `LIB/🔬️typecheck/🛂️capacity/🟦️.ts:13`: at most `compiler.small.maximumFiles` (40) files is class `gate-typecheck-small`, declared `compiler.small.megabytes` = 1024 (`LIB/🔬️typecheck/🔣️.json`). Larger is `gate-typecheck`, declared `gates.typecheck.megabytes` = 2048.
- `HC/📐️estimates/🟦️.ts:223-236`: `sizeGateRequestV1` scales the declared size by a learned *ratio* (strategy `ratio`), and line 110 caps the ratio at `estimates.maximumRatioBasisPoints` = 20000. 1024 x 2 = 2048.
- The learned record is `~/Library/Caches/semio/host-capacity/estimates.json`, class `gate-typecheck-small`: 16 samples, peaks 1879 to 7321 MB.
- The child's peak **is** measured (process tree of the holder, `HC/🎫️gate/🟦️.ts:768` and `:938`, `keepPeak`). The measured peak is stored and then not used for sizing.
- Second fault: `🛂️capacity/🟦️.ts:14` learns the ratio against 2048 (`defaultMegabytes`) even for small runs, then applies it to 1024.
- Reproduced with the live estimates and policy, samples before 21:08 UTC:

| class | ratio | booked | measured peak + 25 % |
|---|---|---|---|
| gate-typecheck-small | 20000 | 2048 | 9049 |
| gate-typecheck | 20000 | 4096 | 10279 |

- File count says nothing about the program size: tsc loads the whole import graph, and the "small" class peaks as high as the large one.

Heap: `LIB/🔬️typecheck/🧠️heap/🟦️.ts:9` gives min(12000, max(4096, 0.6 x host)) = 12000 on the hub, unrelated to the grant.
**And it is not enforced at all here:** the compiler runs under Bun (`process.execPath`), which ignores `--max-old-space-size`. Measured: under `NODE_OPTIONS=--max-old-space-size=64`, Bun 1.3.14 allocated to 327 MB resident and exited 0; Node with the same script died with "Reached heap limit" (134).

## C. When the hub accepts remote work while overloaded

Practically always: **the load ceiling can never be reached.**

- `LIB/🌐️remote-execution/🌡️load/🟦️.ts:96` refuses with `load` when `load >= cores x loadPerCoreCeilingPermille/1000` = 10 x 1.5 = 15.
- `HC/📡️sampling/🟦️.ts:284-286`: `load` is not the load average but the number of busy cores (busy share x cores), so it is at most 10. 10 < 15 always.
- Measured: `sample.json` `load: 10`, `cores: 10`, while `sysctl vm.loadavg` said 56 to 60.
- `repo remote-execution status`: g1-server `concurrency 8, running 0, headroom true, refused 0, offloadedIn 48189` (since the scheduler started 20:33 UTC for `refused`; `offloadedIn` is cumulative).
- The test `🧪️tests/🔥️cpu-headroom` stays green because it injects a load of 37.01 that the sampler cannot produce.
- Inferred: the gate's own `load.perCoreCeiling: 4` (40 cores on the hub) is unreachable for the same reason.

What decides today (`🌡️load/🟦️.ts:146-158`, `🛰️agent/🟦️.ts:58-83`, policy in `🌡️load/🧬️schema/🔣️.json`):

| criterion | value | effect on the hub |
|---|---|---|
| server role | origin ends `-server`, `coordinatorReservedSlots: 2` | 8 of 10 slots, nothing else |
| load | 1500 permille per core | never fires |
| memory pressure | critical refuses all; warn refuses above 1024 MB or while swapping | fires |
| memory | capacity ledger above floor min(max(15 %, 1536), 4096) = 4096 MB; gate classes by physically available memory | fires |
| placement | lowest (local + running)/cores + warn + 0.25 x load/cores (`⚖️placement/🟦️.ts`, `placementScoreV1`) | hub competes like any worker |

## The stage

### 1. Booking = measured peak (`🛂️capacity`, `🧠️heap`)

- `typecheckBookingV1`: measured peak (p90 + 25 %, at least 1024) once 3 effective samples exist; before that the largest peak + 25 % if above the first-run default; else `compiler.capacity.firstRunMegabytes` = 8448 (the existing measured `typecheck` need class), cut to what the machine can grant.
- The request carries `minimumMegabytes` = booking, so the gate cannot silently shrink it. A booking above the machine's room, or a top-level grant below the booking, starts no compiler; reason in English and German. Nothing moves the work to another machine by itself: the message says to run it on a larger one.
- Heap = min(declared heap, grant), and an inherited `--max-old-space-size` is lowered too. This binds Node only (see B).
- Learning is clamped to the machine's whole room (was 50 % of capacity, which would hide a 9 GB peak on 16 GB), and an overrun teaches even under pressure.

**Consequence to decide before landing:** with today's samples a hub typecheck books 9 to 10 GB instead of 2 to 4. The hub has 28672 MB above its floor, 20480 after the 8192 MB interactive reserve: **two typechecks at once**. That is what they use, but queues will be visible. On 16 GB the share is 9830 MB: 8448 and 9049 fit, a class that measured 10279 would be refused there.

### 2. The hub as last resort while strained (`⚖️placement`, `🗣️standing`, load policy)

- New policy: `coordinatorBusyCeilingPermille: 700` (7 of 10 busy cores), `coordinatorKeptMegabytes: 4096`. Both are choices, not measurements.
- The scheduler leaves a strained coordinator out only while another registered, non-draining, compatible, non-coordinator machine with enough physical memory exists. Pinned work and work only the hub can run goes to it as before. Standing state `reserved`, bilingual.
- "Another machine could take it" ignores whether that machine is busy now: the action queues for it (an `if-idle` request is declined and the requester builds itself). A permanently sick but registered worker (disk full, for example) therefore keeps work off a strained hub.
- The worker's own admission is unchanged. `placementWidthV1` and the `claimable` column do not apply the rule.
- The unreachable general ceiling (1500) is **not** changed: making it reachable would affect all 12 workers and needs its own measurement.

## Files

- `LIB/🔬️typecheck/`: `🔣️.json`, `🧬️schema/🔣️.json`, `🛂️capacity/🟦️.ts`, `🧠️heap/🟦️.ts`, `📖️texts/🔣️.json`, `🛂️capacity/🧪️tests/{🟦️.test.ts,🔣️.json,🧬️schema.json,🐍️.py}`
- `LIB/🌐️remote-execution/`: `🌡️load/🧬️schema/🔣️.json`, `🗓️scheduler/⚖️placement/🟦️.ts`, `…/🗣️standing/🟦️.ts`, `…/⚖️placement/🧪️tests/🏛️coordinator-yield/{🔣️.json,🧬️schema.json,🐍️.py,🟦️.test.ts}`

## Tests

Scratch copy of the affected folders, one `bun test <file>` at a time. New tests were red first (missing export), then:

| file | result | exit |
|---|---|---|
| `🔬️typecheck/🛂️capacity/🧪️tests/🟦️.test.ts` (with Python oracle and one real-gate admission) | 10 pass | 0 |
| `⚖️placement/🧪️tests/🏛️coordinator-yield/🟦️.test.ts` (with Python oracle) | 4 pass | 0 |
| `⚖️placement/🧪️tests/🟦️.ts` | 12 pass | 0 |
| `⚖️placement/🗣️standing/🧪️tests/🟦️.ts` | 8 pass | 0 |
| `🗓️scheduler/🧪️tests/` | 5 pass | 0 |
| the first two again over `common-batch-2-stage` | 10 and 4 pass | 0 |
| `🧪️tests/🧮️need-placement/🟦️.ts` | 4 pass 1 fail | 1, same with the three changed remote files put back to live |
| `🧪️tests/🏋️unit-admission/🟦️.ts` | 12 pass 3 fail | 1, same with the originals |
| `🧪️tests/🔥️cpu-headroom/🟦️.ts` | 2 pass 1 fail | 1, scratch has no locked Python; its oracle run by hand exits 0 |
| `🧪️tests/🌐️fleet/🟦️.ts` | did not load | 1, scratch copy incomplete |

The typecheck policy also validates against `#/definitions/Policy`.

## Not verified

- `repo land check`, `repo stage test`, `repo stage typecheck` (no type check of the staged TypeScript at all).
- `🔬️typecheck/🧪️tests/🟦️.ts` (runs real tsc), the fleet test, the main remote-execution and offload tests.
- Whether the two red files are red in the live tree too, or only in the scratch copy.
- No tsc was measured. The class peak is that of the holder's whole tree, which on 22:08 also held a `run-many typegen,generate` child, so it can be above the compiler's own.
- Nested typechecks (inside a parent grant, for example in land gates) keep the parent's size; which gates nest was not checked.
- The Rust typecheck path (`📊️library/🦀️.rs:91`) still takes the host heap without a grant.
- Whether the running scheduler picks the new placement up by itself after a landing, or needs a restart.
- Windows and Linux.

## Overlaps

- `common-batch-2-stage`: no shared file (16 against 33).
- `plain-action-serving-stage` also stages `⚖️placement/🟦️.ts`; its copy differs from live and its base is old, so it needs a rebase whichever lands first. `implementation-digest-1-stage` has the file too but equals live.
- No claim by others on any of the 16 files; my claims (`typecheck-booking`) are released so you can claim and land.

## Follow-up, 2026-12-26: the landing gate's TS2769

The stage was red in the landing gate and left the running landing. Both errors are `toEqual` receiving an expected type wider than the actual one:

- `🏛️coordinator-yield/🟦️.test.ts`: the actual `assigned` was inferred as `string`, the fixture's is `string | null`. Both sides are now declared `{name, spared, assigned: string | null}`.
- `🛂️capacity/🧪️tests/🟦️.test.ts`: the actual `source` was the three-value union, the fixture's is `string`. The actual is now declared with the fixture row's type.

No casts. **Checked by reading only.** Both edits are annotations.

Not done, to run when the hub is free:

1. `repo stage typecheck ~/.local/share/semio/typecheck-booking-stage`. No verdict yet: my first run hit my own 580 s limit (exit 130) while building the overlay, the second ran about 9 minutes, still in the overlay walk, and was stopped on the coordinator's request (it was still running when the request arrived, so I stopped it myself). It cannot go to a worker: `repo fleet run … stage typecheck <dir>` is refused on syntax (exit 1), and the stage is local to the hub.
2. The bun tests of the stage again (`repo stage test <stage> -- <the two new test files> <⚖️placement/🧪️tests/🟦️.ts> <standing tests>`), since the two test files changed. `repo stage test` also has the locked Python that `cpu-headroom` lacked in scratch.

Live state of the two red files, run on workers from pinned snapshots of the live tree: `🧮️need-placement/🟦️.ts` exit 1 (g1-m18), `🏋️unit-admission/🟦️.ts` exit 1 (g1-m11). So both are red on live. The fleet output names no failing test, so that they are the same 1 and 3 failures as in scratch is inferred. `repo land baseline --list` does not list either of them: the ledger does not know these reds.
