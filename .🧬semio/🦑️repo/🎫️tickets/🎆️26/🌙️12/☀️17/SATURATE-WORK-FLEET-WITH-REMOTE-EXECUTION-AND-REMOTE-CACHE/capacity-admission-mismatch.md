# Capacity admission mismatch (draw cargo request b0da0bf1)

## Symptom
Top-priority `cargo check` waited 30+ minutes printing `not enough free memory (need 2064 MB; 2252 MB spare ...)`: the printed spare exceeded the printed need.

## Findings (reproduced offline from `repo capacity status --json`)
Replaying the live ledger through `decideHostCapacityV1` gave `memory` although headroom was 6786 MB.
1. Deciding rule: heavy whole-or-queue admission (`wait.heavyBasisPoints`). The request asks 10 preferred jobs: whole need 514 + 10 x 1550 = 16014 MB, least need 2064 MB. It is heavy, so `admit()` refuses any reduced jobs with `memory`. The host can only ever give `reachable` = 10182 MB (15052 MB unmanaged by other programs), so the whole never fits and the request starves, while the line printed the least need (2064 MB).
2. Second block, found on the live host: 33 attached disk images (limit 32) made the soft reason `attaches` win once memory fit. The images were 29 leaked `.cache/test-sandbox/*/fixed.dmg` mounts of dead tests (no process held them); they were detached (now 6 attached).
3. The Rust queue (`queue/🦀️.rs`) shared the heavy rule; ported alike. (Rust was not compiled here.)

## Fix
- `hostHeavyWaiterV1(policy, cap, waiter, reachableMegabytes=Infinity)`: not heavy when the whole need exceeds what the host could give once everything of ours ended. TS decision, gate re-check and unreachable check pass `reachableMegabytes`; Rust `heavy_waiter` and the queue pass `b.drain`.
- A request that is still heavy (whole attainable) now prints its whole need in the waiting line, so printed need equals the deciding need.
- Tests: Python oracle (`🧗️ladder/🐍️.py`) and fixtures gained two heavy rows (reachable 10182 / 20000) and scenario I (critical 16014 MB whole on 9000 MB available admits 3 jobs, 5164 MB). TS and Rust ladder tests read `reachable`.

## Verification
- Ladder test: 9 pass. Replay of live state: top request is `reduced` (admitted) when attached images < 32.
- Capacity suite: 14 failures before and after the change (identical count, pre-existing: lane/spare-arithmetic, upgrade worlds, lane-loan fixtures); none caused by this change.
- Open: the leak of attached images by tests (nothing detaches on test failure) is not fixed; `attaches` still blocks at >= 32.

## Prioritize (coordinator clue)
`repo scheduler prioritize` persists correctly: the mark is `host-capacity/top-marks.json` (target b0da0bf1..., 6 h TTL) and `readWaiters` applies `applyHostTopMarksV1` on every read, so the decision (and `capacity status`) sees `top`. The queue file keeps the waiter's registered priority (`batch`) by design; it is never rewritten. The refusal with up to 3988 MB spare was the heavy whole-or-queue rule above, which applies to top requests as well. Not changed.
