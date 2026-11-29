# 📋️ Agent Brief Addendum (2026-11-28 23:05, coordinator semio-22)

Read `📋️agent-brief-2026-11-26.md` first; all its rules hold. Changes:

1. The previous coordinator session is gone and its lanes are dead. Nobody else runs agents on this machine now; your lane continues the named predecessor reports.
2. Report file: `T/<lane>-2026-11-28.md` (first line IN WORK or FINAL). Scratch and logs: `T/🗑️generated/<lane>-*`.
3. Heavy runs still go through `repo capacity run --memory=<MB> -- timeout <s> ...` from `/home/deck/semio`. Request measured sizes (focused test crate 2500-3500 MB, whole workspace 4500 MB, component relink 6500 MB), not more: a too large request blocks every lane. If `repo capacity` itself stalls for more than 5 minutes, run directly while `free -m` shows at least 5000 MB available.
4. First compile the CURRENT tree. If a foreign half-finished edit breaks it (check file age), wait up to 10 minutes; if the file has been quiet for 20 minutes, repair it minimally yourself.
5. Disk: 30 GB free. Do not create new cargo target dirs; use the lane dir named in your task. Your own logs above 50 MB are deleted after you extracted the result.
6. Try to land batches: make several fixes per compile, run with `--no-fail-fast`, and never weaken a law, budget, threshold or test.
7. Before FINAL: no `[DEBUG]` of yours left, list changed source files, exact commands, exit codes and counts. Failures stated plainly. Do not touch `[DEBUG]` lines of other plugins' owners.
