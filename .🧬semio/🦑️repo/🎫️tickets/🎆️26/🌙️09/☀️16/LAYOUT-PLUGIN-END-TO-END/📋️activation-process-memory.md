# Activation Process Memory

At 07:23 on 2026-12-04, a read-only `ps` sample of activation PID 61470 and descendants showed approximately 124 MB for the front door, 202 MB for the captured executor, 408 MB for Nx PID 25435, 123 MB for its executor, 62 MB for the native owner, 156 MB for the canvas-font script and 68 MB for reapers, about 1.1 GB RSS total. Nx is the parent of the still-running canvas-font target. RSS does not prove which objects are reachable; this sample does not support a multi-GB retained planner heap in this process tree.

The Nx backend calls `context.release()` before invoking Nx (`🏗️build/🔧️tools/🧶️nx/🔌️backend/🟦️.ts:36`), releasing graph custody. No supported route to release the active Nx process while preserving its in-progress target and receipt execution was identified. No process was signalled and no build was started.
