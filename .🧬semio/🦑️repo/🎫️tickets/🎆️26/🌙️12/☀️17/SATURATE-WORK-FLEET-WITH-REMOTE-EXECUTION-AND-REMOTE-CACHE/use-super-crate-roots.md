# Crate roots that began with `use super::`: decisions and verification

Status: the manifest gate is cleared. The scan over all crate roots (`🗑️generated/play/scan-roots.py`, result `scan-roots-4.txt`) is empty. `repo run @semio-tech/semio-tech-play:build --dry-run --language=en` passes the manifest gate and the import check. It then stops at a different refusal, `Closed physical compiler lock request required`, which comes from the build door and is not a gate matter.

Compile verification of the touched crates is NOT done. Every `repo cargo ... check` (shell and MCP `cargo`, `--store=shared` and `isolated`) panics before compiling with `inventory time bound` at `...💾️storage/🔒️enforcement/📦️budget/📥️opening/🏪️store/🍎️mounted/🦀️.rs:16`. The installed launcher `~/.local/bin/repo` (built 23:49) embeds a `🧹️cleanup/🎛️command/🧬️schema/🔣️.json` from before `maximumInventoryMilliseconds` was added (schema edited 01:59). Plain `cargo` is refused by the original-compiler ingress guard. The launcher must be rebuilt (repo owner), then run `repo cargo --store=shared --configuration=prototype -- check -p <crate>` for the crates in section 3.

## 1. Decisions (a: crate removed, file stays a module of its parent)

All were `#[path]` modules of a parent crate that also got their own `Cargo.toml`. In every case the parent includes the file as a module and nothing used the crate.

| Crate removed | Parent (module) |
|---|---|
| `semio-os-flow-host-errors` (`⚠️errors`) | `semio-os-flow-host-core` (`🧱️flow-host-model`) |
| `semio-os-flow-host-ports` (`🔌️ports`) | `semio-os-flow-host-core` |
| `semio-os-flow-host-widget-size` (`📐️widget-size`) | `semio-os-flow-host-core` |
| `semio-os-flow-host-clusters` (`🌳️host-evaluation-history/🗜️clusters`) | history module of core |
| `semio-os-flow-host-authoring-plans` (`✏️host-authoring/🧭️domain-plans`) | authoring module of core |
| `semio-os-flow-host-evaluation-receiving` (`📥️evaluation`) | `📥️receiving` crate (`pub mod evaluation_receiving`) |
| `semio-os-flow-host-preview-receiving` (`📥️preview`) | `📥️receiving` crate (`pub mod preview_receiving`) |
| `semio-plugin-decl-reserved-work` (`🏭️reserved`) | `semio-plugin-decl-app` (`👷️job/🧵️reserved-tool-job`, `mod reserved_work`; `ArtifactReservedWork`, `ArtifactReservedRequestJob`, `admit_reserved_work` are already `pub use`d in `semio_plugin_decl_app::tool_contract`) |
| `semio-s-artifact-raster-raster-editor-action-bridge` | raster editor root `#[path]` module |
| `semio-s-artifact-raster-raster-editor-store-preparation` | raster editor root `#[path]` module |

Each removal deletes `📦️packages` (the `Cargo.toml` and `📋️project.json`) and the workspace member. Other edits:
- Root `Cargo.toml`: 8 members removed (7 flow, 1 reserved).
- `semio-os-flow-host-core/Cargo.toml`: the dependencies on errors, ports and widget-size are removed. They were unused, because the root declares those modules.
- `🧪️tests/🪟️surface-fixture`: the `Cargo.toml` dependency and the redundant glob `semio_plugin_decl_reserved_work::*` are removed. `tool_contract::*` of decl-app already provides it.
- `🪝️mounts/📜️wp2-declaration/🦀️.rs`: the same redundant glob line is removed.
- `semio_plugin_decl_reserved_work::admit_reserved_work` / `ArtifactReservedWork` call sites in `🧪️tests/🔬️plugin-runtime-plugin-builder-contract-foundation/🎛️test-app-artifact-app/🦀️.rs` and `.../📋️clipboard-and-retained-command-fixtures/🦀️.rs` now point to `semio_plugin_decl_app::tool_contract::`.
- Raster `Cargo.toml` (`🖨️raster/🗿️artifacts/🖨️raster/Cargo.toml`): 2 members removed.
- Root `Cargo.lock` was already regenerated consistently (the 8 packages are gone, no edit from me).

## 2. Decisions (b: own crate root with real dependencies)

These two crates are genuinely consumed as crates, so each gets a proper root `📦️packages/🦀️rust/🦀️.rs`. The root declares the imports from real dependencies and `#[path="../../🦀️.rs"] mod ...`. `[lib] path = "🦀️.rs"` points at it. This is the same model as image decode.

- `semio-s-artifact-procedural-2d-store-preparation` (`🌀️procedural/.../🌀️generation2d/.../✏️editor/📬️store-preparation`).
  - The editor root (`✏️editor/🦀️.rs:140`) already imported it as a crate, but the dependency was missing and the module was not declared.
  - The new root imports the config, snapshot and mutation types and the kernel as `store` and `protocol`.
  - The two factory structs are now `pub`.
  - Added `[workspace.dependencies.semio-s-artifact-procedural-2d-store-preparation]` in `🌀️generation2d/Cargo.toml` and the dependency in the editor `Cargo.toml`.
- `process3d-edit-store` (`🏭️process/.../🧊️process3d/.../✏️editor/📬️store-preparation`).
  - `🕹️play` already uses it as a crate, while the editor included the file as a module; play needs the names to be `pub`.
  - Single source for the three byte constants `PROCESS3D_RETAINED_RAW_BYTES`, `PROCESS3D_CONFIG_FILTER_STORE_BYTES` and `PROCESS3D_CONFIG_STORE_MAXIMUM_BYTES`. They now live in the crate, as `pub const` with docstrings. They are removed from the editor's `🧵️retained-commands/🦀️.rs`, because the crate cannot depend on the editor.
  - The module's `pub(crate)` and `pub(super)` items are `pub`.
  - The editor root replaces `#[path] mod store_preparation` with `pub(crate) use process3d_edit_store::*;`.
  - The editor `Cargo.toml` gets `process3d-edit-store`.
  - The crate gets `semio-framework-value-native-decoding` (new `[workspace.dependencies]` entry in `🧊️process3d/Cargo.toml`).
  - The crate root imports the config, snapshot, mutation and kit types and `PROCESS3D_CONFIG_CONTRIBUTIONS_BYTES`.

## 3. Sibling crates the gate misses (`use crate::RasterImage`)

- `semio-framework-pixels-gif` (`🧰️framework/🔨️modules/🔲️pixels/🎞️gif/📥️decode`): nothing includes the file as a module, so `use crate::RasterImage` became `use semio_framework_pixels_raster::RasterImage` (an existing dependency).
- `semio-framework-pixels-jpeg` (`📸️jpeg/📥️decode`): the pixels monolith (`🔲️pixels/🦀️.rs:131`) includes the file as a module, so it keeps `crate::RasterImage`. The jpeg package gets its own root `📦️packages/🦀️rust/🦀️.rs` that re-exports `RasterImage` from the raster crate and includes the decode file as a module. `[lib] path = "🦀️.rs"`.

To check once the launcher is rebuilt: `semio-framework-pixels-gif`, `semio-framework-pixels-jpeg`, `semio-framework-pixels-image`, `semio-s-artifact-procedural-2d-store-preparation`, `semio-s-artifact-procedural-2d-editor`, `process3d-edit-store`, the process3d editor and play, `semio-os-flow-host-core`, `semio-os-flow-host-receiving`, `semio-plugin-decl-app`, `semio-plugin-surface-fixture`. Not compiled, so unchecked: the unused-import lints (workspace lints), and for the process3d crate the exact set of root imports.

## 4. Files

Created: `🧰️framework/🔨️modules/🔲️pixels/📸️jpeg/📥️decode/📦️packages/🦀️rust/🦀️.rs`; the `📦️packages/🦀️rust/🦀️.rs` roots of procedural-2d and process3d `📬️store-preparation`.
Edited: the sources and manifests named in sections 1 to 3.
Deleted: 10 `📦️packages` directories (7 flow, reserved, 2 raster).
Ticket outputs: `🗑️generated/play/scan-roots-3.txt`, `scan-roots-4.txt` (delete when done).
