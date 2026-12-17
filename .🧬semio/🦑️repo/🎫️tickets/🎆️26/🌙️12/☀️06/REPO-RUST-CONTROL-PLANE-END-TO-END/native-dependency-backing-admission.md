# Native dependency backing admission

The supported MCP `dependencies ensure` call selected Semio, returned exit 1 in 2.9 seconds and never reached the publisher. The live loader could not resolve the workspace package needed by the dependency installer. The checkout's current package binding pointed into an absent managed generation. Sealed bootstrap could seed its own small tool package set, while the actual checkout binding still had no authenticated backing to use.

The native MCP doctor reported three `storage.backing-missing` findings for Dependencies, Diagnostics and Leases, plus an unpublished dependency generation. Core observation took 128 ms. Its suggested cache status command is read-only. The ordinary dependency publisher is still the declared recovery owner. The doctor's dead lease registry cleanup is a separate operation and gives no evidence that a physical namespace is eligible for reissue.

The Rust dependency entrypoint now checks the declared lease and dependency backing before handing an admitted request to the installer. A missing anchor with an existing publication receipt and no in-progress publication receives a localized storage diagnostic. First-time provisioning and a publication already in progress continue to their existing owner. Healthy stores need only the anchor observation on this check. This gate acquires no writer and makes no filesystem changes.

The native Graph and Dependencies doctor probes now require the authored directory partition shape and use the registered machine-state location. A leftover `m` directory by itself cannot supply a current Graph or Dependencies report. The observation follows the declared anchor and directory layout; it does not confer writer authority.

| Verification | Result |
| --- | --- |
| Native Rust doctor and physical filesystem tests | 12 passed in `20261217T025315754Z-60442-5y1bxj` |
| Independent host filesystem and SQLite oracle | Six physical cases and both authored languages in `20261217T025315754Z-60443-mschn5` |
| Current native CLI and both binary metadata | Green on macOS arm64 in `20261217T025201649Z-59365-266nf0` |

The six neutral cases distinguish an unprovisioned store, a complete physical directory, a missing published anchor, a stale predecessor directory, a complete published directory and active publication recovery. The metadata check used current sources with matched retained dependencies, and the isolated Rust and oracle tests exercised the final observation. A rebuilt signed executable still needs installed qualification. The missing physical publications and dangling checkout binding were observed and left to their owners. [Storage probe contract](doctor-published-backing.md) · [Lease ownership census](canonical-lease-namespace-ingress.md)
