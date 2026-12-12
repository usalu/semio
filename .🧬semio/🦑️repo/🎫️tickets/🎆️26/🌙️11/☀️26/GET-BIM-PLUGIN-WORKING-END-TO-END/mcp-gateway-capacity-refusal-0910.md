# Serving through MCP staging refusal

The current gateway handled discovery and a tool request using the same real serving process while a separate refresh process exited with status 75. It logged one failure, made no replacement or publication-change check and settled the serving process once when client input closed. This verifies the actual warm gateway path with two test-owned Bun processes. It does not exercise disk or memory admission. The older shared production stage and the live OS MCP server were left running.

- [Executable scenario](mcp-gateway-capacity-refusal.mjs)
- [Language-neutral expectations](mcp-gateway-capacity-refusal.json)
- Repo run `20261210T090909436Z-16321-290psa` exercised the current gateway and returned 0.
- Independent Python SQLite run `20261210T090921761Z-20639-qcs7vr` verified six expected counters and both PID relationships against the repo transcript.

The scheduler audit found that the generic native child path waits for disk before execution but exempts an immediate executable named `repo`. The current issued MCP staging wrapper binds its memory grant and still has no physical disk preflight. Existing disk-admission fixtures cover fresh physical samples, the hard threshold and cancellation in isolation. The scheduler checks a shared job's deadline while it is queued. A running stage with two interests has no deadline that can release this exact lane without affecting both. The gateway check establishes continuity once a stage returns a refusal. A staging ingress regression must separately prove that disk refusal returns before spawning nested Cargo, and that recovery can retry from an admitted state.
