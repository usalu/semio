# 🔒 Run-many Lease Self-Deadlock (2026-12-15)

## Observation
- An orphaned `repo run-many --projects=@semio-tech/norm-din4108,@semio-tech/norm-din4108-rs,repo-mcp --targets=build` (pids 2370→2371→2375→2407, ppid 1, started 03:05) held a capacity grant of 7 jobs / 7310 MB for 11.6 h while observing only about 1.2 GB.
- Run log `.cache/f/runs/20261215T020549672Z-2371-zr6vyl/output.log` (18 MB, 68k lines): `nx:received-graph` waits **exclusive** on lease `native-fixed-image:.cache/b/n`, which is held **shared** by process 13619, its own nested `run-many` child (same session `a3fba9d52db0.d`). The child reports "working on nx:graph-inventory, last progress 53 s ago", but its nx process (78254) had no children and about 0 % CPU.
- Effect: every later cargo request on this host waited with "this host already runs as many runs at once as its memory carries … held back by the host itself". The PDF component check timed out after 25 min without starting.

## Action
- Sent SIGTERM to the whole orphaned tree (2370, 2371, 2375, 2407, 2570, 13619, 13640, 78254). It was a hung build with nothing unsaved.

## Long-term fix (lease + capacity)
1. **Re-entrant leases by process ancestry:** a parent requesting exclusive access on a resource that its own descendant holds in shared mode must either upgrade in place or fail fast with a deadlock diagnosis. It must never queue behind its child.
2. **Liveness must mean progress:** `last progress N s ago` currently counts heartbeats. It should count observed work (child processes, CPU, bytes written). After a bounded stall it should release the grant.
3. **Capacity grants for orphans:** a run whose originating client is gone (ppid 1, no MCP or CLI caller) and that has shown no progress for more than T should be cancelled by the warden. A grant should be reaped when reserved memory is far above observed memory for hours.
