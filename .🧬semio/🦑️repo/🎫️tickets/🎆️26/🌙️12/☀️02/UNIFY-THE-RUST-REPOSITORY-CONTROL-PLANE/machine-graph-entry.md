# Machine graph ownership at the public entry

The repository moved graph admission to its per-host service. Rust and Go still attempted to forward ordinary tasks to the retired per-worktree socket. Removing the live forwarding hooks and the native runtime’s former service-mode fallback keeps the public task on the current owner. The supported machine service status command still uses its bounded Unix socket or Windows named-pipe transport. An explicit retired build option now fails before graph or runtime preparation. Arguments after the task separator remain opaque.

The shared retirement test failed against the earlier launcher and passed after the change. The four contract tests passed 17 assertions. All Go launcher tests passed, including a real launcher port with the retired environment value and an opaque child argument. The three debug Rust process refusals took 11–17 ms. The Windows x64 console executable linked. An admitted native and retained-launcher public task fixture completed 129 assertions in 20.16 seconds with the retired environment value present. It exercised an actual task, two output streams, exit status, cancellation and process-tree cleanup.

The earlier [resident transport measurements](native-resident.md) describe a historical implementation. The active machine service has [its own status protocol](native-service-host-status.md).
