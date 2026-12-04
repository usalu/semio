# Native Runtime Downloads

The Rust launcher selects the authored release row for the current host, tries the verified fleet source, and downloads an absent archive through the tools already used by the bootstrap installer. The native transfer port supports curl, Python 3 on Unix, and PowerShell on Windows. The launcher validates every redirect separately, keeps cleartext transfers on loopback, and uses the platform trust store for TLS through the selected tool. It bounds response bytes before accepting them and limits response metadata, attempts, and total time. URL diagnostics omit user information and query parameters. [curl transfer and redirect options](https://curl.se/docs/manpage.html)

Cold downloaders use the same per-release lease name as the existing provisioner. They check cancellation while waiting for the lease and receiving bytes, and accept a peer's published runtime only after verification. Both archive length and SHA-256 must match before extraction. The existing first-party ZIP decoder reads the exact authored member within its unpacked-byte bound. The launcher probes the executable version before it atomically publishes the executable and its receipt. A verified online download can seed the existing content-addressed fleet tier. Cached runtimes and fleet archives remain available when the inherited CARGO_NET_OFFLINE authority disables downloads.

## Verification

The full Rust CLI ran with both Go paths disabled. A loopback mirror served the actual pinned Bun archive behind a relative redirect. The launcher verified and installed it, published scoped package links in a clean workspace, ran an import through Bun and reused the installed runtime on its next call. The same fixture confirmed that a corrupt body and a foreign cleartext redirect were refused, that offline mode produced zero network requests, and that SIGINT stopped a stalled download and released the lease.

A separate cold invocation disabled fleet reads and used the authored GitHub release URL. The live HTTPS download passed independent archive and executable receipt checks. The provisioned executable reported Bun 1.4.2 and ran the same scoped import. [Cold-process harness](📜️verify-workspace-cold.py)

Twenty-one focused Rust tests passed. An independent platform URL and IP oracle passed 17 assertions. The Unix Python bootstrap port passed its single-hop redirect test. Live PowerShell execution requires a Windows host. An unavailable approved transport can still hand off to the existing provisioner when present.
