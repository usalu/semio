# Status 2026-12-19 19:35 CET

## Progress
- No `🏢️semio-tech/🎡️play/dist` yet.
- Engines: graph, editor, surface (published earlier), flow (published 15:xx today). Puzzle engine wasm still compiling on the coordinator.
- Component passes: 0 of 28 finished. Hub subset failed twice (stale lock, now auto-refreshed), q1 local pass queue (p-10..p-17) running on the coordinator, remote `cargo build` passes on workers compiling but none returned yet (one failed with a real compile error in `semio-os-history-schema`).
- Remaining after passes: transpiler, `modules.ts`, `vite.sh`, second cached run.

## Fleet now (monitor 18:30–18:33Z)
- 23 machines: 14 free, 1 busy, 2 stale, 5 offline, 1 unknown.
- Remote executions running: 0–6 on 0–5 workers; ~403–425 W measured.
- Peak earlier today (remote cargo build): 17 builds in flight, 12 workers busy, 15 running actions.
- Coordinator: load ~53 on 10 cores, 80 GiB disk free (cache reserve 74 GiB).

## Blocking (each has an agent)
1. Remote passes compile almost all units locally on the worker (local-first admission) → 60–170 units/min, 1–3 h per cold pass; idle workers not used → nested fleet-first offload (`nested-offload-and-native-rollout.md`).
2. Outdated native `repo` on workers (unknown `build` verb) → native rollout (same agent).
3. Compiler partition lease contention (`Unavailable(LeaseTransaction)`) and stale hub `Cargo.lock` on workers (`compiler-custody-contention.md`).
4. Real compile error in p-17 + unreadable failure tails + ledger "single-link file" error (`p17-tail-ledger.md`).
5. Coordinator saturation (load 50–110) slows every local step; disk at the cache reserve.

## Resource use (honest)
- Not saturated: right now ~0–6 of ~170 fleet slots are busy and most workers idle. The fixes above (nested offload + native rollout) are what turn the running passes into fleet-wide work.
- Agents running: 4 (nested offload/rollout, p-17/tail/ledger, custody contention, local build driver).
