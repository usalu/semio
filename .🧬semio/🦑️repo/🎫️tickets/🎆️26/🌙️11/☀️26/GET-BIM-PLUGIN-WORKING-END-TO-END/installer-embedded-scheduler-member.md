# Embedded Compiler Scheduler Workspace Authority

Native build `20261209T144657863Z-5469-t317vy` stopped during Cargo source preparation. The CLI’s platform dependency resolved to the embedded `semio-framework-repo-compiler-scheduler` manifest, whose package declares the root workspace and inherits its version, edition and Rust version. The root workspace omitted that path. The neighboring standalone `semio-build-scheduler` package is a different executable and has its own existing workspace exclusion.

Registered the embedded manifest exactly once in root `Cargo.toml`, preserving the standalone exclusion. Python tomllib resolved and verified the reverse owner and the complete manifest’s unique member list before the atomic edit (`20261209T144943614Z-8185-rofnko`). Bun’s independent TOML parser verified the registered member, CLI platform dependency path and reverse workspace owner (`20261209T145010750Z-8614-ky1z1g`). Managed native build retry `20261209T145010867Z-8616-yslsed` is active. The repair’s Rust compiler and native publication results remain pending. A separate concurrent author supplied the missing delete ledger file between the preceding installer failure and these source checks. Its compaction custody still requires separate review. [Ledger custody and proof limits](ledger-custody-protocol.md)


## Repository resolver authority

The first retry reproduced the source admission error. Cargo’s normal `members` list and the repository’s extra source membership rules serve separate checks. The root `workspace.metadata.semio.repository.member-manifests` glob grants authority only to the conventional `📦️packages/🦀️rust/Cargo.toml` path. This embedded package uses a different intentional manifest path beside the standalone scheduler.

Added that one embedded manifest to `member-manifests`, leaving the existing glob and exclusions intact (`20261209T145312592Z-11805-dn5nwg)). The actual repository functions `cargoWorkspaceForManifest` and `cargoWorkspaceMembers` then returned exactly this crate from the root workspace (`20261209T145331942Z-12085-zoibkn`). A new managed compile-only launcher build `20261209T145332194Z-12089-6b98y1` is active. It uses the existing sealed build driver, with the fresh project inputs admitted by the workspace resolver.
