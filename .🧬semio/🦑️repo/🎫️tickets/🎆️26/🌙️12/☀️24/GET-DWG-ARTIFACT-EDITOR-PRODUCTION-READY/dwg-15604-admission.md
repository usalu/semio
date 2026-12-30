# 15604 initial admission

Official run `.cache/f/runs/20261228T125806294Z-109-4mq50x/output.log` shows 113 focused checks passed across 24 files, followed by five owned static-pack drift checks passed. It then waited for the 2048 MB preflight grant. The native capacity sample identified request `tp2bWD1ASTp57aSY8N75hA`, PID 451, with `root:dev playground:preflight` in the same session as the earlier DWG owner; it was memory-bound. Other waiters are not identified as DWG by their labels. A snapshot of 1303 MB reachable and empty idle-grants/deadlocks is a point-in-time accounting result. No build, queue request or process action was started.

The prior ordinary run report `wBk9rF2/r/report.md` recorded one failed unit, the E0063 already documented in `dwg-82488-emission-frozen-error.md`, and no component staged; no later prepared cut exists from that pass.
