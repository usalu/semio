# Host warden killed idle doors and queued runs

## Evidence

Source: `~/Library/Caches/semio/host-capacity/warden/alarms.jsonl` (454 alarms) and the run logs in `🗑️generated`.

- Kill path A, memory safety law (`🪓️memory-safety`), 2026-12-06 17:26 to 17:35: 11 cancels with trigger `suspended-compressed`, all of kind `bun-eval` (the repo door) or `granted`, holding 241 to 696 MB each. Host at the time: 3.8 to 7.3 GB available, pressure `warn` or `normal`, swap-out 0 MB/s. Examples: `actor-fix-4.log:22148`, `relay-final-a19.log:405`, `shard-driver-run10.log:504`.
- Kill path B, the `unadmitted` cancel of the decision (`🟦️.ts`), 15:04 to 15:16: 314 cancels (SIGKILL, kind `bun-eval`, 300 to 800 MB) of runs that waited for a capacity grant. Level was `guard`, available memory 6.7 GB, pressure `normal`: the run was refused 20 s after it started to wait and then ended.
- Kill path C: `swap-ceiling` 15 cancels, `swap-churn` 8 (git reads), danger victims chosen smallest-work-lost first, not largest first.

## Cause

1. `suspended-compressed` took every subject suspended 20 s or longer at depth 1 (guard), with no footprint floor: a suspended door was terminated without checking what it held, whether the compression was ours, or whether the host was under pressure. The compressed line was always live: 50 percent of 16 GB host-wide compression (the Claude app, fleet daemon and repo hosts hold most of it, `compressedOwnedMegabytes` 2194 of 4961 MB now) alone raised depth 1.
2. At depth 2 a suspended subject was exempt from the victim floor and suspended ones went first, so the doors the guard had paused one tick before were the victims, not the largest consumers.
3. A run that holds no admission (doors, launchers waiting in the queue or for compiler image headroom) was an `unadmitted` cancel target and a tier-0 danger victim (nobody booked its memory), so a queued run died before any rustc started.
4. The victim run heard nothing when the door itself died: the message "ended with SIGKILL by the host memory warden" is printed by the parent that observes a child (death note); nobody observes the door.

## Fix

- `🌊️pressure`: `queuedRunV1` (kind needs admission, gate granted none) and `compressedOwnedV1` (our share of the host compression reaches `memoryOwnedShareBasisPoints`, new policy value 2500; unknown counts as ours).
- `🪓️memory-safety`: the compressed ceiling counts only compression of our own processes; every victim (suspended-compressed and danger) must have a footprint (resident plus compressed) at least `memoryVictimFloorV1(policy, reach)` (`memoryVictimMinimumMegabytes` 128 or 5 percent of the distance, derived from the schema); queued runs are never victims; order is last-resort/infrastructure last, then largest footprint, then suspended first, then least work lost per MB.
- `🟦️` decision: `kills` excludes queued runs (so overdue, limit, danger and cap-less paths never end them); the `unadmitted` cancel became a suspension (queue) of the refused run, resumed by the normal calm/grant flow.
- `📣️notice` (new) plus `🔁️loop`: after every cancel the lines of the alarm (English and German) are appended to the `output.log` of every still running run record whose process is a signalled pid, the door included. `🌊️pressure` and `📣️notice` are now in the warden code digest (`Sources`), so a running warden hands over on change.
- Python oracles `🧪️tests/🐍️.py` and `🧪️tests/🪓️memory-safety/🐍️.py` follow the same law; there is no Rust counterpart of these laws (`⏸️pause/🦀️.rs` only covers pauses).
- Fixtures: five cases in `🧪️tests/🪓️memory-safety/🔣️.json` (largest first and tiny door spared, tiny suspended spared, queued run spared, foreign compression ignored, own compression relieved) and two decision cases in `🧪️tests/🧫️fixtures/🔣️.json`; expectations are written by the Python oracle. The panic replay fixture was regenerated (suspended builds under the floor are now kept).

## Verification

`bun test` in `🧪️tests` (repo bun 1.4.2): 73 pass, 1 fail. The failure is `victim table ... underService` in `🦺️victims-and-backpressure`, caused by the parallel `underService` mark edit in `🟦️.ts` (`markWardenSubjectsV1`) whose oracle model is not updated; it is unrelated to this change. New tests: `🪓️memory-safety/🟦️.test.ts` invariant (floor, admission, ownership, largest first), `📣️notice/🟦️.test.ts` (output written to the door run only).

Sealed tool: the sealed copy at `~/.l/3f08/s/repo` held its own copy of the warden sources, so a promotion was needed and done (`SEMIO_REPO_SEAL=promote repo`, exit 0). Afterwards `repo cargo --store=shared --configuration=prototype -- check -p semio-framework-trace` waited in the capacity queue for about 15 minutes (host tight) and passed (exit 0) with no warden message and no SIGKILL; before the fix such runs died in the queue.
