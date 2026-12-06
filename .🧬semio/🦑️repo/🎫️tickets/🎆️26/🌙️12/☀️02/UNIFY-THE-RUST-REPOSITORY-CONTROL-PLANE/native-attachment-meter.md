# Measuring native process attachments

The meter sums the union of authenticated roots and descendants. It counts a shared descendant once. The physical ledger measures outside its write lock, reopens the same bound store and verifies that the complete row still matches before writing. If the roster changes during sampling, the next heartbeat retries. Unknown memory is represented as null.

Six capacity estimate tests passed on macOS. Three tests ran in an isolated ARM64 Linux 6.18.60 guest in 1.83 seconds. They exercised overlapping roots, two real live children and creator birth ordering. The guest exited successfully. Python and recursive SQLite agreed on 11 footprint cases, and a separate SQLite expression checked five birth-order cases.

The Windows implementation uses a process handle for both process creation time and charged memory. A snapshot cutoff guards against PID reuse. The entire estimates test executable cross-linked for x86_64-pc-windows-gnullvm. A separately linked production meter imported GetProcessTimes, K32GetProcessMemoryInfo, CreateToolhelp32Snapshot and GetSystemTimePreciseAsFileTime. Its executable SHA-256 was 7b50559e2020da8b3fb261256d724173d8a1598a13d43f439e72658d6a356351. Native Windows runtime verification remains open.

The public macOS attachment and overlap results are in [the attachment report](native-process-attachments.md). They cover admission, measurement and retirement. Independent ordinary owner scopes with overlapping base trees still require investigation.
