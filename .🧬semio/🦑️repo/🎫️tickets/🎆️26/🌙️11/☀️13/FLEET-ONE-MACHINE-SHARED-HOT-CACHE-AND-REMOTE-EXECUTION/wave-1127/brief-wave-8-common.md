# 🧭 Wave 8 Common Lane Brief (11/30)

Same rules as W/brief-wave-7-common.md (read it), plus:
- Read W/worker-feedback-wave-8.md (your row) and W/brief-lane-rules.md incl. addenda 03:05 (overlays by copy/clone, hash live bases), 06:50 (never `repo land batch`), 13:10 (logs only in T/🗑️generated/<LANE>/ or the scratchpad).
- Prove with `repo land check <stage-dir>` (applies nothing; the baseline gate excuses live-red tests). The cas volume currently fits ONE land overlay: run your land check only when `df -h ~/.cache/semio/cas` shows ≥ 13 GiB free, else wait (foreground loop ≤ 9 min) — H379 will make overlays clones.
- Stages only; the sole lander is H380. Finish with a READY/NOT READY line in W/coordination.md and W/result-<LANE>.md.
