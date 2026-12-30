# Typecheck compiler partition retry

`🗑️generated/release-1226/kept-readback-semantic.log` records a normal source-snapshot typecheck (snapshot `750836153eb3`, 1,792 inputs checked unchanged), stopped while generating `@semio-tech/framework-os-shell-rs:typegen`, not a TypeScript semantic result. The target's `🧰️framework/🛍️products/💻️os/🔨️modules/🖥️shell/📦️packages/🦀️rust/📋️project.json` calls the package script's `typegen`; `🖥️shell/🧪️tests/🔬️rust-package-commands/🟦️.ts` invokes an admitted Cargo test to render the generated input.

The compiler location is not inferred from the source snapshot's filesystem. `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/🟦️.ts` selects the optional exact dedicated `SEMIO_RUST_PARTITION_DIRECTORY` first; otherwise it resolves the declared strict Rust partition `.cache/b/r` through `machinePathV1`, with leases at `.cache/b/l/m/data`. `🏃️process/🏗️build/🏠️machine-state/🟦️.ts` accepts an absolute short `SEMIO_MACHINE_STATE_DIRECTORY` and maps those cache tails into that state root. An explicit dedicated Rust directory is a separate strict contract: on Darwin its exact placement is derived from the declared state and HOME (`📦️budget/📂️paths/📍️placement.ts`), not an arbitrary override.

On Darwin `🏗️compiler/📥️preflight.ts` checks the existing actual compiler custody and rejects a fold-safe backing. The same refusal text is also produced at directory allocation and when opening the compiler, so this log alone does not establish which exact check emitted it or the actual backing path. The default backend selector in `🏃️process/📦️artifacts/🏗️native-build/💾️storage/🔌️backends/🧬️schema/🔣️.json` prefers `kernel-quota` (mounted image on Darwin), but an existing anchor and scoped/environment selection also affect the backend; the error alone is insufficient to identify the selector that won.

The supported retry is the same public command and eight live-tree paths from the logged `[implementation] repo typecheck …` line, with the verified case-sensitive machine state declared at the outermost launch:

```sh
SEMIO_MACHINE_STATE_DIRECTORY=/Volumes/SemioBuild/state repo typecheck \
  '🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/📥️kept-readback/🟦️.ts' \
  '🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/📤️document-transfer-tabs/🔶️scope/🟦️.tsx' \
  '🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🔒️identity-document-ports/🧰️identity-port-types/🟦️.ts' \
  '🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🗄️shell-uri-documents/🔸️open-document/🟦️.ts' \
  '🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🧵️backbone-worker/📬️document-event-messages/🟦️.ts' \
  '🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🔒️identity-document-ports/📎️hub-port-and-document-backbone/🟦️.ts' \
  '🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🔒️identity-document-ports/📎️hub-port-and-document-backbone/🧷️port-admission/🟦️.ts' \
  '🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/💾️kept-view/🪟️window-configs/🟦️.ts'
```

This leaves normal source snapshotting and issued capacity/lease checks enabled. It captures the current live source anew; it does not assert the old snapshot remains identical. The successful pinned release used that same state root, but this audit does not prove that the current live snapshot can reuse its compiler custody or that the retry will pass: the command must verify actual ownership, available storage, source and case at execution. Do not select an arbitrary dedicated Rust path or change backend/limits to hide a refusal. No retry, provisioning, or build was run here.
