# Rust control plane checkpoint, 03:38 CET on 6 December

## Shipped in the verified development binaries

- Six provisioned tool verifiers now share Rust selection, probe capture and verdict rendering. The macOS English and German runs for the six installed tools matched the retained verifier through its verdict. One native pair took 5.55 and 6.31 seconds, against 24.54 and 30.51 seconds through the script. Ordered duplicates, missing receipts, a child signal, inherited bookings and cancellation between probes were checked. [Verifier report](native-archive-version-verification.md)
- The stale current graph and project file reports now use Rust through publication. The macOS fixture passed 126 candidate assertions and 50 predecessor assertions, preserving localized output and the prior report on cancellation or loss of source authority. [Graph publication report](native-stale-current-reports.md)
- Tool discovery now constructs only the wildcard paths a lookup consumes. In a real 512-installation directory it allocated 27,762 bytes to take the first path, down from 563,310 bytes. The final public binary preserved bytes and search order across early, late, missing and missing-interpreter cases. The physical regression passed on macOS and ARM64 Linux. A Windows AMD64 test executable cross-linked. JSON wall times varied under load. [Discovery report](wildcard-tool-discovery.md)

## Remaining work and release forecast

The older sealed macOS release completed after 74m14s. The signed ARM64 executable is 48,181,184 bytes, SHA-256 `2d6ecb8b5c54c55af2d0a600612357c2849939c7a53ea4e5e79b510021e4644d`. The source roster matched 274 first-party compiler package directories. Public English/German smoke checks and the official SDK's negotiated roots and precedence tests passed. Median warm dry-run process latency was 12.89 ms and structured initialization was 2.53 ms. This qualifies that sealed revision. The current Linux CLI is compiling separately for public guest qualification. [Release qualification](successor-source-custody-qualification.md)

Python and Python Oracle verification passed actual installed comparisons with uv in English and German. The marked macOS native runs took 1.63/1.53 seconds against 44.32/22.84 seconds through the retained verifier in one pair per language. [Interpreter qualification](native-python-version-verification.md) The graph owner is tracing native selected-project authority for public `inputs`. Selected Inputs authority remains open. Windows native execution remains outstanding. The full migration still lacks a credible finish date.

## Reusable development practices

The six-verifier work kept the frontend small by moving probe capture and authored verdict handling into reusable domain crates. Command execution and human-readable inventory can now request a resolution without paying to construct JSON diagnostics, while inspection exposes the complete attempted sequence. These two interfaces have shared fixtures, a deterministic allocation probe and public byte comparisons. Graph, tool and inventory teams reused frozen binary identities across qualification runs. Each result identifies the exact subject and whether it was exercised on a native OS, in a guest or by cross-linking.
