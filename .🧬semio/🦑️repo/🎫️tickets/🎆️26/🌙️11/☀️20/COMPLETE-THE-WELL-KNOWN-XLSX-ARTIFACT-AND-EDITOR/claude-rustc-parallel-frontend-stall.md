# Compiler stall watchdog (2026-11-28)

Defect: a `rustc` (`-Z threads=0`) sat 2.5 h at 0% CPU under `repo run`; the gates waited silently. The coordinator found the surrounding task tree was SIGSTOPped and orphaned by the host warden while rustc was state S, so the latch wait may be jobserver starvation, not a proven rustc deadlock. No evidence of a real rustc deadlock exists, so there is NO silent retry with `-Z threads=1`; the rustflags are unchanged.

Design (extends the existing wrapper `unit-cache/📜️script.ts`, whose `run` spawns every rustc):
- `🧯️stall/🟦️.ts`: process-table sampling (`ps`; PowerShell CIM on Windows), tree and ancestors, `StallWatchV1`, tree kill.
- Policy in `🧬️schema/🔣️.json` `Policy.stall` (idle 300000 ms, poll 5000, progress 50 ms, exit 124); `SEMIO_UNIT_CACHE_STALL_MILLISECONDS` overrides, `0` disables.
- Stall = whole rustc tree gained < progressMilliseconds CPU for the window and no tree process is state T (a warden-stopped tree is legitimately idle). Ancestors stopped does NOT excuse it, so the observed case surfaces.
- Result: tree killed, exit 124, bilingual stderr line `stalled: ... process states (pid:state) of the tree ..., of its ancestors ...`, plus a `stall` lane event (reason = tree states).
- Test: `unit-cache/🧪️tests/🧯️stall/🟦️.ts` (fake zero-CPU compiler killed and failed, busy compiler untouched, watch logic, Python oracle for CPU-time parsing).
