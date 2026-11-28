# Undo latency (status: blocked on build capacity, no root cause measured yet)

## Done
- The existing bench test `process3d_undo_latency` (editor `🧪️tests/⏱️undo-latency/🦀️.rs`: load Demo, Add Step, Undo, Redo, Undo again, each phase timed with wall ms, host turns, work units, copied bytes) failed to compile (`copied_bytes` usize vs u64). Fixed with `as u64` casts.
- `undo-bench.sh` now wraps cargo in `repo capacity run --memory=7000 --cpu=2` with a retry loop (exit file `🗑️generated/undo-bench.done`, output `🗑️generated/undo-bench-out.txt`). It is still queued in the capacity gate (waiting 2200+ s, the machine is shared by many agents; spare memory stayed negative).
- One earlier attempt failed on another agent's half-edited debug code in `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/🎟️context/🌉️call/🦀️.rs` line 188 (unbalanced `{{`); not mine.

## Code reading (hypotheses, unverified)
- The store already has a tail undo cache and a sqrt-stride prefix snapshot ring (`🏪️store/⚙️engine/🎞️live/📥️lifted/🏪️store/🎞️event-sourced-history-reprojection/🦀️.rs`: `tail_undo_cache`, `prefix_state_recorded`, `replay_window`, `report_replay`). Undo after Add Step should hit `tail_undo_cache` (fast path `(None, Some((current, recorded)))`). A 24 s first undo suggests that path is missed (e.g. tail cache dropped by adoption, `appended` false, or digest mismatch) and a Report replay from genesis (or from a far prefix) runs through the brep kernel, then the ring is warm for later undos (matches 0.5 s second undo).
- Next step once the bench runs: read `[BENCH]` lines (work_units, host_turns) for add/undo/redo; if undo work_units are far above add, instrument `advance_reprojection` (`from`, `horizon`) to confirm.

## Not done
Fix and performance law.
