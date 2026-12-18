# Startup Capacity Investigation

The MCP source identity phase uses `withMcpBuildCapacityV1` with a retained command grant and an exclusive staging key. Its body runs the managed Rust toolchain identity and a Cargo fingerprint worker; the inspected path does not start an independently admitted `repo run` child. The staging prerequisite explicitly strips grant state before independently admitted children run.

Tooling publication requests its own retained 5120 MB batch grant. During this investigation the local broker reported 110 MB spare, with 4070 MB reserved but not yet resident, and a 5120 MB tooling publication ahead. This establishes capacity contention, but does not establish that the identity phase retains an idle reservation while its own independently admitted child waits. Removing either grant without proving ownership would weaken admission and warden accounting. No source change was made.

The attempted `repo tools exec rg` was itself queued behind tooling publication. The installed repo reported a contract/schema mismatch and a background reinstall. No running process was stopped.
