# Graph service: `source.served` stall and the 3,449 s plan

## Evidence
- Client log `🗑️generated/cutz-3.log`: the editor-rs producer sat in `graph.host.connect` for ~940 s, then "no progress in phase source.served for 600 s while checking 1 implementation(s)" (candidate 1a38b8c4e08b, started pid 56668 / service pid 58577).
- Candidate log `host-1a38b8c4e08b.log` (temp dir `semio-repo/501`): started 19:46:00Z; 8 sealed-snapshot promotions (~9 s each); tool setup (rustup, nightly toolchain, cargo-nextest, watcher build, ~230 s); `access-proof` at 19:51:07.187Z; then no line at all except wrapper heartbeats until `shutdown cancelled` at 20:01:07.305Z, i.e. exactly 600.1 s later (the stall limit, `HostPolicy.startStallMilliseconds`).
- `source.served` is `profileMarkV1("source.served", ...)` in `🏛️sealed/📥️execution/🟦️.ts`: it marks the launch of the whole implementation command, which is the service itself. It never changes for the lifetime of a service, so the "phase" in the stall message is the label of the entire process, not a boot step. The client counted only non-heartbeat lines as progress; `service.start()` (key, listen, graph load, scan, watcher) wrote nothing, so a start that is slow but working looked identical to a hung one.
- Service 98917 (code 5c2ca7729fd1, `host-ce57d8eccc96.log`): one plan, 3449 s. Timeline by the service's own `still running after N s` clock: admitted at t=2231 after ~10 s of memory waits; attempt 1 cancelled by SIGINT at t=2901 (670 s lost); attempt 2 admitted t=2931 and re-admitted at t=3814 after "slice load measured 3314 MB but broker can give 2670 MB" (880 s lost, designed run-alone restart); attempt 3 t=3814..5655 (1841 s): 203 `grow the reservation 1758 -> 6572 MB` waits (host 16 GB, swap 7.1 of 8.2 GB used, load 10, 7-9 concurrent jobs), 634 owners inferred locally (`graph-phase:inference:N:634`) because 2045 of 2538 fleet owner looks were stale and 475 faulted (unavailable 426 / transport 49), 2299 `playground-components` rows, heap 3.8-4.3 GB; finally `selected-exchange waitedMilliseconds=1830647` (30.5 min waiting in the fleet exchange) before "plan answered".
- Dominant cost: the machine (swap, concurrent jobs, memory-reservation waits), three attempts that restart from scratch, local re-inference of owners whose fleet memo is stale, and the fleet exchange wait. Not source capture or hashing.

## Root cause
1. Boot of a service is silent between `access-proof` and `ready`; the client has no signal to separate slow work from a hang and judges at 600 s.
2. The client watched only the log of the first implementation it asked for. Progress in the log of an implementation it followed to (`identify()` candidates) was never read.

## Design (implemented)
- Schema `🏡️resident/🧬️schema/🔣️.json`: `Policy.bootProgressMilliseconds` (15000), `HostPolicy.bootCpuAdvanceMilliseconds` (100).
- Service (`🏛️service/🟨️.mjs`): `start()` is split into `boot(enter)`; every step logs `boot-phase <key|listen|graph|watcher|scan|load|ready>`, and a timer on the live event loop logs `boot-working phase=<p> elapsed=<s> cpu=<ms>` every 15 s until the start ends. A blocked loop writes nothing; a responsive one says where it is and what it spent.
- Client (`🚪️client/🛰️plan/🟨️.mjs`): `createStartProgressV1(path,from,cpuAdvanceMilliseconds)` counts `boot-phase` lines, a changed phase of `boot-working`, or a `cpu` advance of at least 100 ms between two beats; an idle beat is not progress. `connectHostV1` now keeps one progress reader per candidate implementation and reads all their logs, so progress of the implementation the tree moved to counts. A slow phase that works is no longer a stall; a phase that only idles still ends at `startStallMilliseconds`, a busy one at `startCeilingMilliseconds`.

## Not done (follow-up, needs its own design)
- Incremental plans: reuse the prior plan for unchanged inputs instead of re-inferring 634 owners and restarting whole attempts (cancel, run-alone regrant). Needs the owner-memo/fleet-adoption path (`graph-owner-heavy priorRows`, `[owners] adoption`) to accept stale-but-verifiable memos, and the selected-exchange wait to be bounded with progress.
- The exact step in which candidate 58577 was silent for 600 s cannot be recovered from the existing log (no step logging existed); the new `boot-phase` lines will name it next time. Candidates: graph load of the cut workspace under swap, or the scan.
- The wait message still names `source.served`; `bootPhaseV1` could prefer the latest `boot-phase` line.

## Files
- `🏡️resident/🧬️schema/🔣️.json`, `🏡️resident/🏛️service/🟨️.mjs`, `🏡️resident/🚪️client/🛰️plan/🟨️.mjs`
- Tests: `🏡️resident/🧪️tests/🧭️start-identity/🟦️.ts` (2 new), `🏡️resident/🧪️tests/🏛️service/🟦️.ts` (1 new, log and loadDelay options).

## Tests
`repo test-file`: start-identity 9 pass; service 38 pass; boot-phase 3 pass.
