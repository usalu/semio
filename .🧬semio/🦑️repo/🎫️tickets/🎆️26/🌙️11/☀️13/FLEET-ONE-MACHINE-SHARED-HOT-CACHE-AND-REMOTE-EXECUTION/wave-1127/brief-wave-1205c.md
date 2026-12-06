# 🧭 Wave 14 Brief (12/05 20:45)

Goal: remove the wave-14 blockers in `W/worker-feedback-wave-14.md` (your lane's row) with **clean long-term solutions only**. No workarounds, compat layers, flags that keep the old path, or "for now" fallbacks.

All rules and addenda of `W/brief-wave-1204b.md` apply, with the briefs it names: `W/brief-wave-1203.md`, `W/brief-wave-1201.md`, `W/brief-lane-rules.md`, `W/brief-wave-8-common.md`. So do the 07:50 chain-proof and 06:00 title addenda of `W/brief-restage-1204.md`. Short form:
- Never ask, and use no sub-agents.
- Run in the foreground. Detach long runs only with `nohup … & disown` and a log in `T/🗑️generated/<LANE>/`.
- Stage only; never edit live files.
- No git writes, no worktrees, no `pkill` or `killall`.
- Never fix by restarting.
- `cd` with `&&`, and use `/usr/bin/grep`.
- Heavy proofs (tsc, bun test, cargo, `repo stage chain`, overlay build) only via `T/🧰️scripts/proof-slot.sh <LANE> <cmd>`.
- Never touch an in-flight stage. Do not close the ticket. Delete only your own `T/🗑️generated/<LANE>`.
- CLAUDE.md code rules: schema-first, en/de, TDD with an independent oracle, emoji docstrings, no comments inside definitions, no legacy code, cross-platform (macOS, Linux, Windows, devcontainer).

Before any code:
1. **Dedupe.** `ls W/result-*.md` and `/usr/bin/grep -il '<keywords>' W/result-*.md W/coordination.md`. Then grep `T/🧰️scripts/H403/queue.txt`.
   - If a landed or queued lane already covers part of your theme, extend its tree files (stack and put its id in `after`) or build on live. Do not build a parallel module.
   - Write what you found as the first section of your result file.
2. **Find the real owning modules and call sites in live** (`🧰️framework/🛍️products/🦑️repo/…`). Wire what you build into those call sites. A library nobody calls is not done.

Deliver:
- **Stage** under `/Users/ueli/semio-wave-sp/1205/<LANE>/`, split into landable parts of 20 files or fewer, chained with `after`.
- **Precheck.** `cd T/🧰️scripts/H403 && python3 ../precheck/conflicts.py queue.txt 300 ../../🗑️generated/H403/train.log` prints OK for your stages.
- **Queue.** One atomic queue write per part, appended after the current priority section (re-read the queue and `train.log` right before; tmp + `os.replace`).
- **Result.** `W/result-<LANE>.md`, first line `ready to land: …` or `not ready: …`, with before and after measurements.
- **Coordination.** One line in `W/coordination.md`.
- **Report.** 10 lines or fewer.

If your theme is too big for one lane, stage the first landable vertical slice that removes the measured blocker. List the rest as numbered follow-ups in your result file.
