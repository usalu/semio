# Native Cargo Boundary and PDF Queue

13 December 2026 at 23:06 UTC

The launcher build `20261213T225820069Z-37753-jnsm99` compiled the repaired native memory-admission and capacity-command crates. It failed while compiling the final repository CLI, which already calls the authored native Cargo source boundary. The owner had yet to mount the boundary module and expose the existing package-owner lookup as a manifest resolver.

The limits command now mounts the boundary module. The package resolver reuses the bounded owner-index lookup and returns repository-relative crate manifests, including when requested packages span workspaces. The shared fixture adds covered cases for valid packages and ambiguous, missing, or removed manifests. An independent Python check reproduced both expected results against both fixture trees. The Native Cargo fixture and the boundary module's existing tests still need managed Rust execution. [Boundary owner note](LIMITS-BOUNDARY-WIRING.md)

Both guarded changes are backed up with their preimages and postimages under `~/.local/share/semio/replica-recovery`. The two archive names end in `pdf-launcher-native-manifest-resolution-20261213-2305.zip` and `pdf-launcher-native-boundary-owner-20261213-2305.zip`. Their SHA-256 digests are `b056b23731862bec67a76975926b46f8857f2e6cb771886b202708285c61dccf` and `10e9f37eb59862a8dbcf757743beec30bbe78718c30481eb68988c0b86e0a53e` respectively.

The restarted launcher run is `20261213T230545578Z-55094-1mu2nr`. Its Cargo dispatch probe is `20261213T230608818Z-55947-6u6ijc`. The isolated editor and four-root graph checks are `20261213T230611127Z-55987-2tmyni` and `20261213T230611141Z-55988-x5hffm`. The full affected-lock job is `20261213T230613516Z-56084-xrkp8v`, guarded by the tested path-budget preflight. The isolated Wasm/browser acceptance job is `20261213T230615852Z-56198-eck0bw`.

The retained preview is still available. The final official launch remains gated on a complete canonical lock result, the guarded land and issuer-managed source cut, the connected peer report, and current English and German browser editor-core receipts. [Canonical lock and acceptance handoff](pdf-launcher-and-lock-handoff-2300.md)
