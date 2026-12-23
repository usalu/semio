# Second wave, step 2: geometry, mounted into /private/tmp/r5

Nothing was compiled (no cargo build/check/test). Every Rust edit is unverified.

## Mounted
| Item | Source | What happened |
| --- | --- | --- |
| Stroke selection and shape outline (`strokeSelection`, `strokeShape`, stroke position on shapes, inspector rows, session options, notices) | `notes-stroke-outline-phase3`, `apply-stroke-fault-notices.py` | Applied by hand (the note's section B). Two new crates registered. |
| Move tool picks the layer under the pointer, zoom tool | `notes-picking-zoom-phase3` | Applied by hand. Two new crates (`semio-framework-surface-paint-auto-pick`, `-zoom`). |
| Undo restores the moved selection | `notes-transform-gaps-phase3` gap 3 | History-companion ledger mounted in plugin stores, typed-operation publication, revalidation, trait hook and the raster app. |

Already in the tree (not touched): wgpu transform chips and Tab, vertical skew, pivot, keep proportions, view aids, geometry commands, the surface-paint admission split.

## Numbers and shortcuts
| Item | Value |
| --- | --- |
| New mutations | none |
| **Next free for content** | **binary tag 32, proto field 33** (unchanged) |
| Config proto `RasterPaintTools` | three new fields `stroke_width`, `stroke_position`, `stroke_opacity` after the last one; `RasterViewAids.auto_select = 6` |
| Tool `zoomCanvas` | key `z`; `RASTER_TOOLS` has 23 entries |
| Commands | `strokeSelection`, `strokeShape` appended to `RasterCommand` (95 rows, 95 proofs, 9 layer-bake contracts) |
| **Changed colour shortcut** | `nextBrushPreset` `.` to `n`, `previousBrushPreset` `,` to `shift+n` |

The colour keys were broken: both shells split a chord list at `,`, so the chord `,` was dropped, and `,` / `.` are the rotate keys of free transform. The shortcut table test failed on it; it passes now.

## Adapted against the notes
- The content renderer had changed since the note (`filled`, `shift` for bold text); the position and clip logic was fitted to it.
- `RasterStrokePosition` got the same derives as `RasterTextAlignment`, plus `ALL` and `name()`.
- Both crate manifests of the stroke were `Cargo.toml.staged`; renamed.
- `editor-commands` lib tests would have been 200 bytes over: the stale `RasterCommand` docstring was shortened (now 259 bytes headroom; lib 6 KB).
- Lock files edited by hand (root, `🧰️framework`, raster).

## Checks
- Bun: stroke 19, config 22, layer-content 43, view-aids 2+3, auto-pick 27, zoom 4+3, transform 4, history companions 5, SQLite 9, content render 5, shortcuts 2; all raster-folder TS tests 100 (the one failure was the shortcut chord, fixed). All pass. Tests needing packages ran with a temporary `node_modules` symlink to the live checkout, removed again.
- Crate limits re-measured for the raster plugin, the UI, pixels, surface and plugin crates.

## Over limits
- `semio-framework-surface-paint` lib tests: 275180 bytes / 5264 lines (before this step 266274 / 5056, already over). The lib itself is within limits. The growth is `🕹️navigation-tool` and the host edits.
- `semio-plugin-decl-surface` lib tests: 263582 bytes (was already over, now 332 bytes more from the trait hook).

## Not mounted, and why
- Mutations `transform-selection` and `resize-document`, a `transform-image` filter, pixel previews of geometry jobs: never written.
- No registered-app law for "transform selection, undo, redo" (the note asks for one). The ledger has its shared cases only. It is session-local: after a reload undo does not restore the selection.
- Review findings without written code (`notes-review-first-wave`): moving several selected layers is refused, Escape does not cancel brush, move, guide or crop drags in wgpu.
- Screen-reader nodes for the wgpu transform chips: not written.
- Nothing was tried in a browser or native app. The new React overlay wiring and `pickLayerAtScreenJson` need a wasm build.

## Files changed
- `Cargo.lock`
- `✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/Cargo.lock`
- `✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/Cargo.toml`
- `✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎚️config/🖌️paint-tools/🦀️.rs`
- `✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎚️config/🖌️paint-tools/🧬️schema/🔣️.json`
- `✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎚️config/🦀️.rs`
- `✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎚️config/🧪️tests/🔬️unit/🟦️.ts`
- `✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎚️config/🧬️schema/🔗️.graphql`
- `✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎚️config/🧬️schema/🔣️.json`
- `✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎚️config/🧬️schema/🛰️.proto`
- `✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎚️config/🧬️schema/🟦️.ts`
- `✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎚️config/🧭️view-aids/🧬️schema/🔣️.json`
- `✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🦀️.rs`
- `✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🧪️tests/🧫️fixtures/tools.json`
- `✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/✏️edit-layer-content/🦀️.rs`
- `✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/📦️packages/🦀️rust/Cargo.toml`
- `✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/🔤️layer-content/🟦️.ts`
- `✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/🔤️layer-content/🦀️.rs`
- `✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/🔤️layer-content/🧬️schema/🔣️.json`
- `✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/🔤️layer-content/🧵️work/📦️packages/🦀️rust/Cargo.toml`
- `✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/🔤️layer-content/🧵️work/🦀️.rs`
- `✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/🔭️view/📇️contracts/🦀️.rs`
- `✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/🖌️set-paint-tool/🦀️.rs`
- `✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/🦀️.rs`
- `✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/🧭️view-aids/🦀️.rs`
- `✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/🧭️view-aids/🧪️tests/🔬️unit/🦀️.rs`
- `✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/🧭️view-aids/🧪️tests/🧫️fixtures/🔣️.json`
- `✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📌️panels/🔍️inspection/🔤️content/🦀️.rs`
- `✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📌️panels/🔍️inspection/🦀️.rs`
- `✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📌️panels/🔍️inspection/🧭️view-aids/🦀️.rs`
- `✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📦️packages/🦀️rust/Cargo.toml`
- `✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🔁️action-bridge/🦀️.rs`
- `✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🔌️app-assembly/📦️packages/🦀️rust/Cargo.toml`
- `✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🔌️app-assembly/🦀️.rs`
- `✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🔌️app-assembly/🧪️tests/shortcuts.json`
- `✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🖥️app/🦀️.rs`
- `✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🗣️terminology/🦀️.rs`
- `✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🔬️unit/🔁️wire-and-action-bridge-laws/🦀️.rs`
- `✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧰️scene-helpers/🦀️.rs`
- `✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧵️retained-commands/🦀️.rs`
- `✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/🖼️content-render/🦀️.rs`
- `✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🪶️sqlite/📸️snapshot/🗄️.sql`
- `✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🪶️sqlite/📸️snapshot/🟦️.ts`
- `✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🪶️sqlite/📸️snapshot/🦀️.rs`
- `✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/📢️fault-notices/🔣️.json`
- `✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/📐️layer-model/🦀️.rs`
- `✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/📢️fault-notices/🦀️.rs`
- `✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🔤️content/🔗️.graphql`
- `✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🔤️content/🔣️.json`
- `✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🔤️content/🛰️.proto`
- `✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🔤️content/🟦️.ts`
- `✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🔤️content/🦀️.rs`
- `✏️s/🔌️plugins/🖨️raster/🧪️tests/🧫️fixtures/🔏️publication-authority/🔣️.json`
- `📋️build-owners.json`
- `🧰️framework/Cargo.lock`
- `🧰️framework/Cargo.toml`
- `🧰️framework/🔨️modules/🖱️ui/🎬️scene/🎬️scenes/🖼️plane/🎨️paint2d-scene/🦀️.rs`
- `🧰️framework/🔨️modules/🖱️ui/🎬️scene/📄️documents/🟦️.ts`
- `🧰️framework/🔨️modules/🗺️surface/🎨️paint/⌨️keyboard/🦀️.rs`
- `🧰️framework/🔨️modules/🗺️surface/🎨️paint/🌐️wasm-session/🦀️.rs`
- `🧰️framework/🔨️modules/🗺️surface/🎨️paint/👆️auto-pick/📦️packages/🦀️rust/Cargo.toml`
- `🧰️framework/🔨️modules/🗺️surface/🎨️paint/👆️auto-pick/📦️packages/🦀️rust/📋️project.json`
- `🧰️framework/🔨️modules/🗺️surface/🎨️paint/📦️packages/🦀️rust/Cargo.toml`
- `🧰️framework/🔨️modules/🗺️surface/🎨️paint/🔍️zoom/📦️packages/🦀️rust/Cargo.toml`
- `🧰️framework/🔨️modules/🗺️surface/🎨️paint/🔍️zoom/📦️packages/🦀️rust/📋️project.json`
- `🧰️framework/🔨️modules/🗺️surface/🎨️paint/🕹️transform-tool/🦀️.rs`
- `🧰️framework/🔨️modules/🗺️surface/🎨️paint/🖥️raster-host/🦀️.rs`
- `🧰️framework/🔨️modules/🗺️surface/🎨️paint/🦀️.rs`
- `🧰️framework/🔨️modules/🗺️surface/🎨️paint/🧹️host-retirement/🦀️.rs`
- `🧰️framework/🔨️modules/🗺️surface/📦️packages/🦀️rust/📜️script.ts`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/⚙️EngineCanvas/🎯️targets/🧊️wgpu/🖌️paint2d/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/⚙️EngineCanvas/🎯️targets/🧊️wgpu/🧩️engine-surface-attach/🖌️paint-editor-and-composite/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🖌️Paint2dHost/✍️editing/🔄️transform/🟦️.tsx`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🖌️Paint2dHost/📏️view-aids/🟦️.tsx`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🖌️Paint2dHost/📏️view-aids/🧪️tests/🟦️.tsx`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🖌️Paint2dHost/🟦️.tsx`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🪪️WasmSessionLoader/🟦️.tsx`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/🧩️app/🎛️artifact-app-trait/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/🪟️surface/✏️artifact-editor-trait/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/🪟️surface/🖊️editor-app/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/🏪️stores/📥️staging/🧱️components/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/🏪️stores/📦️packages/🦀️rust/Cargo.toml`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/🏪️stores/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/🖼️render/📥️staging/🧭️interaction/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/🧾️typed-operations/📥️staging/📬️publication/📬️typed-operation-unit/🦀️.rs`
