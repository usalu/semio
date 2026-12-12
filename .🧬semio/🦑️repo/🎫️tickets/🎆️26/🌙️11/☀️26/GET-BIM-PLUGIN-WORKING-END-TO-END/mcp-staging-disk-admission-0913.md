# Disk admission before native MCP staging reservations

The current `repo dev mcp stdio` source now passes binary preparation through the normal heavy build disk admission before taking a retained staging memory grant or provisioning the native build prerequisites. The disk policy already measures host and Rust image space, estimates Cargo growth centrally, and uses the existing cancellation signal and progress writer. The staging wrapper waits until memory has been released before settling any deferred disk relief. Lightweight source-identity work and runnable child targets retain their existing admission paths.

The implementation reuses the normal disk policy, including its bounded wait and subsequent recovery checks. A successful preflight is not a permanent reservation of disk blocks. Cargo still goes through its downstream admission. An already running sealed MCP invocation cannot pick up this source change.

- Red regression `20261210T091206382Z-90963-r7oj23` showed that the staging wrapper skipped disk admission and deferred relief.
- Green regression `20261210T091309336Z-17574-65r9ti` passed six tests and 34 checks. Four neutral cases compare against a SQLite oracle. The composite cancellation case uses the real disk admission with measured-state ports representing a constrained host and a healthy Rust image, and fails if staging or its memory gate starts.
- The existing heavy admission test `20261210T091247776Z-8574-4j0ztb` confirmed that the normal policy waits for Rust image capacity for heavy work.
- The browser publisher and the independently held source cut `5f47d07cc8c22f8015836e29c9339a5df1602e97f4651a768741796f7ce87e32` both remained live in `20261210T091105375Z-65923-k7xuds`. The current independent hold started at 08:34 UTC for 120 minutes, so expiry of the prior hold near 09:14 UTC does not end custody. The native and browser acceptance runs still awaited memory in the contemporaneous probe, and registered Stdio still awaited host disk space.
