# r8: compile check of the "oversized edit kept locally" Rust

`/private/tmp/r8` = clonefile of `/private/tmp/r2-backup` plus only this change's Rust lines from the live tree (2026-12-23).
Nothing was compiled. The live tree was only read (this file is the one write). No manifest change was needed
(`serde_json` is already a dev-dependency of `semio-os-store-sync`).

## Host check (`--all-targets`), from `/private/tmp/r8`

| Manifest (`--manifest-path`) | Packages (`-p`) |
|---|---|
| `Cargo.toml` (root workspace) | `semio-os-store-sync`, `semio-os-store-sync-native`, `semio-os-store-sync-wasm`, `semio-os-mcp`, `semio-renderer-wgpu-shell-sync`, `semio-renderer-wgpu-shell-dock`, `semio-renderer-wgpu-shell-vocab`, `semio-renderer-wgpu-shell-tests-docs-2` |
| `🧰️framework/Cargo.toml` | `semio-framework-replication-causal` |
| `✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/Cargo.toml` | `semio-s-artifact-raster-raster-fault-notices` |

On the host `semio-os-store-sync-wasm` compiles **none** of the actor (it is `cfg(target_arch = "wasm32")`).

## wasm32 check (needed)

Root `Cargo.toml`: `-p semio-os-store-sync-wasm --target wasm32-unknown-unknown` (without `--all-targets`). This is the only
check that compiles the four wasm actor files.

## Files changed in r8

`S` = `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🔄️sync`

- `🧰️framework/🔨️modules/📡️replication/🚪️io/💾️binary/🔗️causal/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🔄️sync/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🔄️sync/📡️actor-message-bytes-status-and-events/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🔄️sync/🧭️backbone-retention-bootstrap-and-command-acks/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🔄️sync/🖥️native/🎭️actor/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🔄️sync/🖥️native/🎭️actor/📁️actor-folder-persistence-and-watcher/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🔄️sync/🖥️native/🎭️actor/🔌️actor-socket-types-bootstrap-control-and-folder-endpoint/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🔄️sync/🖥️native/🎭️actor/🎬️actor-construction-drive-and-commands/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🔄️sync/🖥️native/🎭️actor/📨️actor-hub-frames-acks-and-delivery/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🔄️sync/🖥️native/🎭️actor/🔗️actor-hub-link-and-bootstrap/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🔄️sync/🌐️wasm/🎭️actor/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🔄️sync/🌐️wasm/🎭️actor/📡️wasm-actor-protocol-and-spawn/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🔄️sync/🌐️wasm/🎭️actor/🚇️wasm-actor-relay-and-bootstrap/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🔄️sync/🌐️wasm/🎭️actor/🎛️wasm-actor-state-status-and-connect/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🔄️sync/🧪️tests/🏠️local-only-operation/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🔄️sync/🧪️tests/🧫️fixtures/🧫️local-only-operation/🔣️.json`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/🏠️workspace/🧪️tests/🔬️quick/📡️hub-relay-and-workspace-guards/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/🏠️workspace/🧪️tests/🔬️quick/🏁️child-heads-hub-commit-and-probe-pack/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🔃️sync/🧱️chrome-paint-and-navbar/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🔃️sync/🎬️shell-actions/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/⚓️dock/🧱️chrome-paint-and-navbar/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🧪️tests/🔬️wgpu-identity-directory-presence/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🧪️tests/🔀️wgpu-document-relay/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/📖️shell-vocab/🔎️window-sync-and-search-vocab/🦀️.rs`
- `✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/📢️fault-notices/🦀️.rs`

(`🏠️local-only-operation` test and its `🧫️local-only-operation` fixture are new, copied whole.)

## Where r8 deliberately differs from live, because of other people's newer code

- `ArtifactSyncStatus.blob_download` (payload download, another change) is absent. Live test literals and both `status()`
  functions name it; in r8 they do not. Only `local_only` was added.
- The test literals in the two renderer shell tests and in `🏁️child-heads-hub-commit-and-probe-pack` also get
  `blob_upload: None`: r2-backup already had that field without it in these literals.
- Not taken: `write_archive` returning the stored bytes (`commit_archive` hunk; the notes' hash-of-`Ok` compile finding
  therefore cannot appear here), `payloads` / `🫥️actor-payloads` / `payload_reference`, `semio_os_store_sync_folder`
  (r8 keeps `crate::lifted_sync`), `StoredReference`, `EDIT_MAXIMUM_BYTES`, the other new raster notices, and the new
  `operation` cases in the rebootstrap law.
- No line of this change needs any of that code, by reading.
- Not in live, so not in r8: the follow-up in `/private/tmp/r6` (`unshareable-edits.patch`), including its hub-hello law and
  refusal codes.

An error in a file or line outside the list above is likely already in r2-backup.
