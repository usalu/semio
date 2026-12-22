# Sidecar start-then-drain (fast-follow)

Built in a sealed clone; nothing but this report was written in the live tree. Not landed (land.py not run).
Manifest: `/private/tmp/claude-501/s/894398857286/scratchpad/ff/sidecar/manifest.json` (new bytes under `new/` beside it). `check.py 1 4`: every base matches.
All paths below are relative to `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🛰️sidecar/`.

## Findings

1. **Children were stop-first.** `ready`, graph, pool and spool exited with status 75 and were started again by the agent.
2. **Likely cause of the agent's downtime (found by reading the code, not measured).** `handover` was computed once at process start, while `SEMIO_SIDECAR_SUCCESSOR=1` was still set. Every agent that was itself a successor therefore drained (stopped taking work, up to 65 min) before asking for its successor. Fixed: it is read when the restart is due.
3. **Launcher failure reports gave the wrong reason.** Any `{reason}` that was not a restart reason printed "quiet period over". Fixed; the report now names the successor's first error.
4. **Closures were far too wide.** Static import closures: agent 3685, graph 3624, pool 3629, ready 3610, spool 729 files (707 shared by all five), so almost any edit restarted four of the five. Narrowed to the run-time closure (already used by scheduler and cache): agent 2548, graph 2382, pool 1359, ready 1398, spool 679.

## Design

Schema first: `🤝️handover/🧬️schema/🔣️.json` holds kind, ready signal, resource, handover text (EN, DE), drain bound, prepare and settle times, retry pause and the messages (EN, DE).

| Sidecar | Kind | Ready signal | Handover | Drain bound |
|---|---|---|---|---|
| agent | overlap (launcher) | `listening` | holds its children at their gates until all are prepared, registers as second worker, then `go` | restart schema (65 min) |
| ready | gate | `prepared` | no heartbeat, lease or record before `go`; old one finishes unadoptable steps and releases the lease | 330 s |
| graph | gate | `prepared` | old one finishes the held request and saves state | 30 s |
| pool | gate | `prepared` | old one ends children and removes its pid guard | 30 s |
| spool | overlap | `prepared` | new one sweeps at once; old one retired after 2 s | 10 s |
| scheduler, cache | overlap (launcher) | `listening` | port reuse, as before | as before |
| health | exit | none | stop first, not handed over | none |

- State machine: pure `sidecarHandoverStepV1`, driven by `createSidecarHandoverV1` in the agent's supervisor.
- Child protocol over IPC: `successor`, `prepared`, `go`, `retire`.
- Failed start (exit or silence for 300 s before `prepared`): the old one keeps serving, the report names the first error, retries after 15 s, 60 s, 4 min, then every 15 min. The launcher uses the same growth on its own base pause.
- Launcher wait for an agent successor: 600 s (was 120 s), because it now waits for the children.
- `ready`'s separate "supervisor code stale" exit is off under the hand-over (it was a stop-first path); the closure watch covers it.

## Files (base to new, sha256 prefixes)

**sidecar handover: schema, state machine and its vectors**

- `🤝️handover/🧬️schema/🔣️.json` absent -> 188fb2132a4f
- `🤝️handover/🟦️.ts` absent -> 761b64f24908
- `🤝️handover/🧪️tests/🔣️.json` absent -> 4a82cce6a157
- `🤝️handover/🧪️tests/🐍️.py` absent -> 905ee74d9058
- `🤝️handover/🧪️tests/🟦️.ts` absent -> 4fa48ec35624

**sidecar handover: restart-decision vectors**

- `🧪️tests/🧭️restart-set/🔣️.json` absent -> 2a4026692b5c
- `🧪️tests/🧭️restart-set/🐍️.py` absent -> c77f2c4f3ee7
- `🧪️tests/🧭️restart-set/🟦️.ts` absent -> 986e8bb50cc5

**sidecar start-then-drain: supervisor, launcher and roles**

- `🧰️shared/🟦️.ts` 71d89caf8998 -> 3be052e22839
- `🟦️.ts` b347cdd7149f -> f8314117616f
- `👷️agent/🟦️.ts` 64a1aa0c956b -> f5becb3a45e6
- `🏊️pool/🟦️.ts` f637a7f2c1ef -> 4f7fa838c1bb
- `📮️spool/🟦️.ts` fbd1d05eab85 -> 95b846d50556
- `🕸️graph/🟦️.ts` 9947ce3bf0e8 -> 833fb598fb94
- `🚦️ready/🟦️.ts` 75b245c4c862 -> 05baef57b3e9
- `🧪️tests/🫴️start-then-drain/🟦️.ts` absent -> 91d3edeb5c57
- `📈️metrics/🧪️tests/🟦️.ts` 0675b7216b34 -> bc92cb67e853
- `🧪️tests/🛟️handover-failed/🟦️.ts` 78498b46dc11 -> 07a7d1257c3a

**sidecar restart closures narrowed to loaded files (Rust reads this schema)**

- `🧬️schema/🔣️.json` 6c4950b43387 -> 49a4fae017ee
- `🧪️tests/🌳️runtime/🔣️.json` 9589072b2ee7 -> a46c467fcfc1
- `🧪️tests/🌳️runtime/🟦️.ts` dcadcef6336c -> 5d5c399bc795

## Tests

New, all passing: state-machine, role, first-error and pause vectors with a Python model (4); restart-decision vectors with a Python model (1); process tests (9) covering zero failed requests across two replacements, an exclusive resource with one holder change, failed start, drain bound, the successor-agent regression, and the real `spool`, `graph`, `pool`, `ready` entries through their gates.
One extra manual check: the real agent started as a successor said `listening` after 18 s, after its three switched-on children were prepared (`ready` was off).

Existing suites: the whole sidecar test folder ran on a first version of the change, then a narrowed list of affected suites ran on the near-final version. The full set of about 180 files (mostly `ready` internals) was too slow to complete.

| Failing suite | Before (original files) | After |
|---|---|---|
| `🧪️tests/🟦️.ts` (agent joins a scheduler) | 1 fail | same 1 fail |
| `🧪️tests/🌗️foreign-wait` | 1 fail | same |
| `🧪️tests/🔒️role-closures` (census, `🛠️dev/🌱️birth`) | 1 fail | same |
| `🧪️tests/🕸️graph/🧯️overrun`, `📏️bound` ("python3 is required") | 1 and 2 fail | same |
| `📈️metrics` (matches a source line) | pass | failed once; agent line and test pattern updated, passes |
| `🧪️tests/💓️supervised` memory pressure | pass | passed in all runs but one (load average about 40); 3 of 3 reruns pass |

Strict parse check: ok for the changed TypeScript files.
No test covers a successful agent registration end to end, because that suite already fails.

## Rust

`🧬️schema/🔣️.json` is compiled into `🩺️doctor/🔎️probes/🦀️.rs` with `include_str!` (batch 4): **cargo pending**. Only `runtime.roles` and the description changed, and the probe reads `reloadWithinMilliseconds`. The new handover schema is not read by Rust.

## Estimated downtime saved (estimate, not measured)

| Sidecar | Now per 24 h | Per restart now | Assumed gap after | After per 24 h |
|---|---|---|---|---|
| ready | 39.3 min | 31 s | 1-5 s | 1.3-6.4 min |
| agent | 26.4 min | 43 s | about 0 s | about 0 min |
| graph | 10.9 min | 11 s | 1-5 s | 1.0-4.9 min |
| pool | 5.7 min | 11 s | 1-5 s | 0.5-2.5 min |
| spool | 1.7 min | 3 s | 0 s | 0 min |
| total | 84 min | | | 3-14 min |

Saved: about **70 to 81 min of 84 per day**. The gate kinds still have a gap: the old process's shutdown plus the new one's start work after `go`. The agent figure rests on finding 2 being the cause. The narrower closures should also lower restart counts; that is not included.

## Risks

- A new gate process that fails after `go` has no old one left; the normal crash restart applies.
- One child that cannot prepare keeps the whole old agent serving (intended), so agent updates wait for the fix.
- Two processes of a role live briefly; the successor is not admitted through the host capacity gate, so memory peaks on small machines.
- An agent hand-over still restarts all children, touched or not, now without the stop-first gap. Two `ready` processes overlap then, as before.
- Running launchers keep their old code (120 s wait, old failure text) until the replica daemon restarts them.
- graph, pool and spool error output now passes through the agent's pipe (as `ready` already did).
- Run only on macOS.

## Rebase onto the install window

Manifest: `/private/tmp/claude-501/s/894398857286/scratchpad/ff/sidecar/manifest.window.json`. Only three rows differ from `manifest.json`; their resolved files are `ff/sidecar/rebase/<0|1|2>/resolved`.

| File | Base (window) | New | Merge |
|---|---|---|---|
| `👷️agent/🟦️.ts` | 31d3f5d98f8d | 60b7bac9af74 | 4 conflicts resolved by hand |
| `🚦️ready/🟦️.ts` | 870fd2def222 | 4e9effeb3779 | clean; only the supervisor omission and the gate were added |
| `📈️metrics/🧪️tests/🟦️.ts` | 849d23da1f90 | b1e0bf9d7adb | `{roles,held}` |

Both designs in the agent:
- Every `superviseGraphChildV1` gets `{roles,held}`; off switches go through `agentRoleSwitchedOffV1` and `roles.decide`, and an off role also counts as prepared.
- `started` is recorded for each process that takes a role, `failed` for a child that could not be spawned or ended badly. A successor child that fails to start is not recorded, because the old child still has the role.
- A successor agent buffers its decisions and writes them when it takes over, so a successor that fails never overwrites the record of the serving agent. A spawn that throws now also fails the gate instead of leaving it open.

Tests in a copy of the window (framework and lock files from the window clone, plus the compile-gate rows, plus these rows):
- Start-then-drain, the sidecar suites listed above, role-state (3), roles-off (5), metrics (9), supervisor-reload and ready-drain: all pass, except `role-closures` and `foreign-wait`, which fail the same way without these rows.
- Ready main suite: 76/76 without these rows. With them, two full runs each had one failure, a different test each time (stall stop, stage adoption), on a machine at load about 40. Both pass twice when run alone.
- Manual check: a real successor agent said `listening` after 10 s, wrote no role record before that, and then recorded its own pid with `graph`, `pool`, `spool` started and `ready` off.
