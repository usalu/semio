# Hub lock check

The referenced Cargo build failed after a long capacity wait because `--locked` refused to update `🌎️hub/Cargo.lock`. The lock was subsequently modified around 22:45 local time and now hashes to `347d44325c7c2f9f496d5e9f287a93ebbc3b452900eddde74bb6d914b780cad8`; its working-tree diff against local HEAD is 5,689 insertions and 2,366 deletions. The old failure therefore does not prove that the current lock is stale. A light Cargo metadata attempt was refused by the compiler-ingress policy. The sanctioned `repo cargo --store=shared --configuration=prototype -- metadata --locked --offline --format-version 1 --manifest-path 🌎️hub/Cargo.toml` waited for host capacity; it was cancelled to avoid competing with release. No current Cargo resolution result was obtained and no lock was changed. A raw manifest-to-lock comparison is not conclusive because Hub lock resolution excludes dev dependencies of non-workspace dependencies.

## Live release-mode fetch

The governed, online `wasm32-wasip2` fetch finally ran and reproduced the locked-resolution failure under `20261226T222553141Z-44366-ymi6i6`. At observation, the live Hub lock still had the exact digest `dac2be747eb0fa9006f1fa7ddde2bbea541b35f5283542fac5b6ed757d3fc4d2` that was published from the earlier immutable snapshot. The current lock therefore needs fresh resolution for the complete live workspace. The repo-managed `cargo update --workspace --offline` request is queued under `20261226T234057185Z-77819-rousl0`. It targets the existing resolution and workspace changes.

The Sourcing manifest declares an async macro dev dependency that does not occur in its lock record, but Sourcing is not a member of this Hub workspace. Its dev-only dependency is therefore not evidence of this failure. All explicit Hub members had their non-optional direct dependencies represented in the existing lock during the static comparison under `20261226T234225036Z-82214-e1ovyu`. Cargo remains the authoritative resolution check.

The reachable-path scan compared 4,457 current manifests with the earlier snapshot and found new non-optional dependency edges in six Block crates. The new `semio-s-plugin-block-hubs` path package is also absent from the existing Hub lock. The 2D and 5D model crates add UI contract, the 3D and 5D reader crates add Stdio artifacts and Block hubs, and the 3D and 5D writer crates add the Block plugin and hubs. These declarations changed after the descriptor snapshot and are concrete discrepancies in the live complete Hub resolution. Receipt `20261226T234307661Z-83963-25isoj`.

## Shared-worktree lock update

The queued updater never reached Cargo and was cancelled under receipt `20261226T234057185Z-77819-rousl0`. The repository refused the non-compiling update with its governor explicitly switched off, so the governed ingress remains required.

The shared workspace then supplied live Hub lock digest `19ece46e7c21ae37aa2d572ac6c68ab19b2daeddaf5da50db0f05da85d6cc697`. Compared with the earlier snapshot, it adds exactly the Block hubs record and changes exactly the six identified Block packages. Registry records and checksums stayed the same. The corresponding records agree with the existing Block browser bridge lock. The coordinator made no lockfile edits. See receipt `20261226T235227425Z-9630-igg3s0`. The governed locked target fetch against the updated worktree is queued under `20261226T235234024Z-9891-6rhnh9`.

The current Hub lock passed the governed locked fetch for `wasm32-wasip2` under `20261226T235234024Z-9891-6rhnh9` with exit code 0. That verifies dependency resolution for the browser component target without changing the lock.
