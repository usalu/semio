# Process Termination Ownership

The tracked Go test completed and published its snapshot result, but both the native candidate and the retained frontend stayed alive. Each had an idle private reaper. Sending SIGTERM to those three confirmed private reapers removed the children and left all three frontend processes alive. A macOS sample put a Bun Pool thread and a Bun Worker in `openat`, while the main thread was idle. These were terminated only after their result publication and child settlement were recorded.

The standalone physical store probe returned `waiting-for-consent` on the actual blocked NFS mount and naturally exited zero. A separate direct `readEditHealthV1` on the same mount reproduced the terminal hang even after a timer won its promise race. The edit-health owner now settles the store gate before starting filesystem work. The probe regression uses Python's POSIX FIFO and subprocess interfaces to observe a real blocking kernel call and Bun's natural exit. The probe and store-gate suite passed 16 tests on macOS.

## Reaper Cancellation

A separate regression in the reaper could lose an already accepted cancellation. When the parent pipe delivered `add`, `stop`, and EOF, the sentinel removed the process from its pinned map, started graceful termination, and exited before the grace period finished. The old implementation returned exit zero with the stubborn child still running. After the change, EOF waits for accepted cancellations as well as still-pinned children. A release writes only to the same sentinel that accepted its registration. An unpinned PID is never terminated by a stop frame.

The process suite passed 19 tests and the scoped TypeScript check passed. The cases exercised a continuing overlapping child, later registration, actual natural parent exit, SIGKILL, and cancellation of a stubborn process across pipe EOF. The Windows job-table suite included portable tests. Its live Windows kernel case was skipped on macOS.
