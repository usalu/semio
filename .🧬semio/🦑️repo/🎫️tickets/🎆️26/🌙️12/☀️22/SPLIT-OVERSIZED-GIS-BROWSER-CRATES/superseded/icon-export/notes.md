# ✂️ icon-export split

## Seam
New lower crate `semio-renderer-wgpu-icon-drawing`, folder `…/🖼️IconRenderHost/🎯️targets/🧊️wgpu/🖊️drawing` (sibling of `📤️export`, same depth).
It owns the request model (`📐️request`), request admission (new `🛂️validation/🦀️.rs`, cut from `🎬️scene`) and the whole `📤️export/📐️svg` tree (files stay in place).
The export crate keeps scene preparation, raster, GPU, preview, asset source.

## Numbers (measure.ts, worst row)
- before: icon-export 197612 bytes, 4556 lines (over)
- after: icon-export 73919 bytes, 1643 lines, 8 files; icon-drawing 130240 bytes, 3060 lines, 12 files (feature testkit). All rows ok, 0 errors.

## Visibility
- `validate_request`, `ValidatedIconExportRequest` and its 3 fields: `pub(super)` -> `pub`
- `IconSvgExport::dimensions` (wasm32 cfg): `pub(super)` -> `pub`
- `svg::tests`: `pub(super) mod` -> `mod`
- `fixture_vec3`: private test fn -> `pub` in testkit
- `IconExportFormat` now defined in `🛂️validation`, re-exported by the old root. No delegates.

## Re-exports (external paths unchanged)
Old root: `pub use …::request`, `pub use …::{IconExportFormat, IconSvgExport, IconSvgModel, IconSvgParts, IconSvgRejected}`.
Callers checked: 🎞️Scenes icon-render + svg-pane, icon-host, shell staging, renderer mailbox, their tests: all go through the old crate or `icon_host::icon_export`.

## Tests
`fixture`, `asset`, `request`, `fixture_vec3` moved from `📤️svg-export` to `🧪️tests/📤️svg-subject`, mounted only by the new crate as `testkit`
(`cfg(any(test, feature = "testkit"))`, optional deps). Old crate dev-depends on it for `🖼️svg-preview`.
The svg-export, line-visibility and section-drawing laws now run in the new crate.

## Manifests
Old: dropped linework, semio-plugin (deps), ui-scene-mesh, ui-scene-pass (dev-deps); added icon-drawing (dep + dev-dep with testkit).

## Coordinator must do
- Add member `…/🖊️drawing/📦️packages/🦀️rust` next to the export member in the root `Cargo.toml` and in `🧰️framework/Cargo.toml` (line ~1016); Cargo.lock; 📋️build-owners.json.
- Project name: `@semio-tech/os-renderer-wgpu-icon-drawing-rs`.

## Not verified
Nothing was compiled or tested; imports were checked by script and reading only. Lints (unused imports/deps) unverified.
`check.py` and `split.py` are in this folder (split.py regenerates the tree from live files).

## Files (see bases.txt)
- edited …/🖼️IconRenderHost/🎯️targets/🧊️wgpu/📤️export/🎬️scene/🦀️.rs
- new …/🖼️IconRenderHost/🎯️targets/🧊️wgpu/🖊️drawing/🛂️validation/🦀️.rs
- edited …/🖼️IconRenderHost/🎯️targets/🧊️wgpu/📤️export/📐️svg/🦀️.rs
- edited …/🖼️IconRenderHost/🧪️tests/📤️svg-export/🦀️.rs
- new …/🖼️IconRenderHost/🧪️tests/📤️svg-subject/🦀️.rs
- edited …/🖼️IconRenderHost/🧪️tests/🖼️svg-preview/🦀️.rs
- edited …/🖼️IconRenderHost/🎯️targets/🧊️wgpu/📤️export/🦀️.rs
- edited …/🖼️IconRenderHost/🎯️targets/🧊️wgpu/📤️export/📦️packages/🦀️rust/Cargo.toml
- new …/🖼️IconRenderHost/🎯️targets/🧊️wgpu/🖊️drawing/📦️packages/🦀️rust/Cargo.toml
- new …/🖼️IconRenderHost/🎯️targets/🧊️wgpu/🖊️drawing/📦️packages/🦀️rust/📋️project.json
- new …/🖼️IconRenderHost/🎯️targets/🧊️wgpu/🖊️drawing/🦀️.rs
