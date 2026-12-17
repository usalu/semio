# Native Cargo admission on the current Darwin checkout

The normal writer remains blocked by the original Rust partition at `.cache/b/r`. Read-only Repo run `20261217T032057515Z-87881-p3ta3d` accepted its published directory receipt and reported the following facts.

| Rust partition requirement | Published or observed value |
| --- | --- |
| Authored physical reservation | 103,080,263,680 bytes (96 GiB) |
| Original receipt physical bytes | 17,179,869,184 bytes (16 GiB) |
| Original receipt filesystem bytes | 17,178,820,608 bytes |
| Case mode required by the compiler | Sensitive |
| Anchor case mode and operating-system lookup | Fold-safe and insensitive |

The directory volume and placeholder share a device. The Darwin receipt matches the actual anchor device, inode and size. An upper-case lookup of an existing lower-case name supplied a read-only case observation of the compiler data root.

The production `withRepositoryCompilerStoreOwnedV1` opens the canonical Rust directory, rechecks its custody around the anchor read and rejects the fold-safe mode before compiler reservation, directory setup or the writer. `requireDarwinRustCompilerSubstrateV1` also requires the exact authored reservation. Generic directory attachment accepts valid fold-safe receipts for ordinary stores. Completing the release source inventory alone leaves both Rust substrate requirements unsatisfied. The [placement audit](macos-compiler-placement-authority.md) documents the separate persistent original-bound Darwin issuer that would be needed.

After host capacity recovers, the bounded public Cargo query is `repo cargo --store isolated --configuration debug -- metadata --no-deps --format-version 1 --frozen` from the workspace. The Rust Cargo command and the host-capacity TypeScript classifier recognize this as isolated offline metadata. It tests request parsing, registry and toolchain admission, and the isolated manifest query path. The normal compiler writer separately requires the canonical case-sensitive Rust partition. No Cargo command was started during this audit.

The earlier source observation `20261217T031538144Z-80545-a9aplj` entered two sealed runtime promotions, reporting 4,024 and 4,064 captured files before logging the outer 128 MB command in the capacity queue. The scheduler then held the command for rapid swap-out. This direct ordering establishes a promotion workload before the outer capacity admission. It leaves the Darwin telemetry that led to the system pausing Codex unverified.
