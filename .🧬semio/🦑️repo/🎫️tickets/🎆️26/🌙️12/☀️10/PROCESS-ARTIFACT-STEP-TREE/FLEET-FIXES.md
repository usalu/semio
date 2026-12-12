# Fixes to the Fleet Tree Needed to Build the Process3d Editor (2026-12-11/12)

The converged tree (fleet `2dab52f85178` plus local work) did not compile the process3d editor test targets. These problems sit outside the process tree feature. I fixed them here because they block every editor build.

## 1. Stdio Executables Still Used the Removed Code-Address Identity

- **What happened:** fleet commit `2dab52f85178` replaced `ArtifactExecutableIdentity::from_function_pointer(*const ())` with `ArtifactExecutableIdentity::named(&str)`, a 64-bit FNV-1a hash of the explicit id that is equal in every build profile and process (`🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🪪️identity/🦀️.rs`). The stdio contract still called the removed function, so `E0599` broke `semio-s-artifact-stdio-contract-assembly`.
- **Fix:** `ArtifactExecutable::from_function_pointer(identity, fn as *const ())` becomes `ArtifactExecutable::named(identity)`, which derives the executable identity from the capability id. Files changed:
  - `✏️s/🔌️plugins/🗄️stdio/📇️registry/🧬️contract/🏗️assembly/🦀️.rs` (definition, plus the native codec executables)
  - `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📚️idml/🧾️artifact-declaration/🦀️.rs`: switched to `named`, and removed the `execute_replace_package` / `execute_replace_part` functions, which existed only to give a code address
  - `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧊️gltf/🦀️.rs`

## 2. Process3d Harness Query Depth

- **What happened:** `semio-s-artifact-process-process3d-harness` failed with `queries overflow the depth limit!`. Computing the layout of the `VcsArtifactApp` plugin-app async future is deeper than the default limit of 128.
- **Fix:** `#![recursion_limit = "512"]` at the harness crate root (`✏️editor/🧪️harness/🦀️.rs`). This is the same limit the editor crate already sets under test.

## 3. Machine Tooling, Not Source

The other fixes were to tooling, not source:
- Stale launcher, missing `SEMIO_MACHINE_STATE_DIRECTORY`, old-layout `.cache/b` records: see `CONVERGENCE.md`, "Launcher Reinstalled, Replica Back".
- `repo capacity run --memory` refusal: see `REPO-CAPACITY-BUG.md`.
- Disk at 5 GB free: I pruned lane build units older than 12 h, which freed about 29 GB on the host.

## 4. Dangling `semio-os-store-one-item-operation-wire` Dependency

- **What happened:** at 2026-12-12 04:42, `🏪️store/🎮️one-item/📬️publication/📦️packages/🦀️rust/Cargo.toml` gained `semio-os-store-one-item-operation-wire = { path = "../../📥️lifted/📦️packages/🦀️rust" }`. That manifest did not exist, no crate had that name, and no Rust code used it, so every build through the store failed with "A Cargo path dependency has no manifest". Nothing in the tree changed for more than 15 minutes afterwards.
- **Correction:** I first removed the line, then restored it. It belongs to another agent's store refactor that the replica was still delivering: `🏪️store/👷️worker/*` files arrived at 04:59, and `semio-os-store-snapshot-clone` already imports `native_source::take_seal_windows`, which has not landed yet. The process3d builds wait for that refactor to land instead of editing it.
