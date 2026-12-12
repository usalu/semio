# Acceptance gates after tool-code promotion

Promotion completed as dd3901737c30. The command intentionally ran only promotion. The sole normal Stdio replay then started as 20261210T132740037Z-24059-kiddd4. A 13:28:57 UTC probe confirmed its process alive. Fresh disk estimates passed, but the live broker reported 181 MiB available for placement, below the replay's 1,403 MiB gate. A different live MCP staging owner was already compiling with the Rust image held. No second replay was started.

A Warden host collection using the corrected tool stack completed with exit 0 in 20261210T132719375Z-23585-rc6byt, proceeded through the collection and verified tool registry and Cargo home integrity. The controller credited zero freed host bytes. The earlier removed-export failure is absent from both this actual command and the bounded current source search. A separate idle collection finished 0 with Rust lease timeout, dependencies reclaim failure and the graph serving-store protection.

The exact browser source hold remained live. The cold browser receiver candidate removes its dependence on a running predecessor and passed staged combination and focused custody tests. The native frontend still needs the workspace materializer projection and an admitted build and ordinary launch before this receiver can be relied on. See [cold receiver staging](browser-cold-receiver-staging-1329.md).
