# ✏️ FEM 3D editor: Draw Solid (2026-12-23)

## What was wrong

The feature was half migrated and had never compiled (20 errors).

- `🫧️transient/🦀️.rs` declared its own `SetDraft` and mounted neither the prepared `🧬️mutations` folder nor the two codecs.
- The play app called `scene_with_progress`, which did not exist, and passed the utility id where the armed flag is expected.
- A wrong `UiDirtyScope` import, a `to_string` argument of the wrong type, a missing `HasStackLayout` import.
- The crate did not declare what the mutation derive names.
- Test code: the draft test read its fixture with `from_str`, which `semio-framework-pack-json` does not have; `🪟️window-config-ownership` lacked the field `contour_scalar`.

## What changed

All of it is `fem-draw-solid/apply.py <root> [--check|--revert]` (applied to live).

- The transient mounts `SetFootprintDraft` and both codecs; the model window has `scene_with_progress`.
- Manifest: `semio-framework-schema-state`, `semio-os-command` (from dev to normal dependencies, with `mutation-testing` for tests), `semio-os-store-one-item`; edges in the ✏️s, fem 3d and hub locks.
- New law over four fixture cases (raise the plane, draw, commit, cancel): apply, inverse, text and binary round trip, JSON compared with `serde_json`; plus the gestures that must reach those windows.
- The stand-alone fem 3d workspace lock was already stale before this change. Corrected in live with `cargo metadata --offline` (entries of crates no longer used removed, no version changed); `--locked --offline` passes. In the build copy it stays stale; nothing builds from it.

## Proof

- remote `check`, wasm32-wasip2, `semio-s-artifact-fem-3d-editor` and `semio-hub-fem-component`, from a clone of the build copy with the source and dependency changes: exit 0 (`🗑️generated/fem-draw-solid/204036/cargo.log`)
- remote `test --lib --filter=draw_solid` of the editor crate with the tests and fixtures: 8 passed, 0 failed, 12 filtered out, including the derive's payload law (`🗑️generated/fem-draw-solid/211845/cargo.log`, 21:33)
- `cargo metadata --locked --offline` of the hub workspace: exit 0

Not proven: no component was linked, nothing was run or clicked through in a shell; the other lib tests and the integration tests of the crate were not run.

## Files

- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🌐️any/✏️editor/🕹️interaction/✏️draw-solid/🫧️transient/🦀️.rs`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🌐️any/✏️editor/🕹️interaction/✏️draw-solid/🎮️commands/🦀️.rs`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🌐️any/✏️editor/🕹️interaction/✏️draw-solid/🖼️render/🦀️.rs`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🌐️any/✏️editor/🎭️modes/✏️edit/🪟️windows/🧱️model/🦀️.rs`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🌐️any/✏️editor/🖥️play-app/🦀️.rs`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🌐️any/✏️editor/📦️packages/🦀️rust/Cargo.toml`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🌐️any/✏️editor/🕹️interaction/✏️draw-solid/🧪️tests/🦀️.rs`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🌐️any/✏️editor/🧪️tests/🪟️window-config-ownership/🦀️.rs`
- `✏️s/Cargo.lock`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/Cargo.lock`
- `🌎️hub/Cargo.lock`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🌐️any/✏️editor/🕹️interaction/✏️draw-solid/🫧️transient/🧪️tests/🧫️fixtures/✏️set-footprint-draft/📐️raise/📸️snapshot/⬅️before/🔣️.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🌐️any/✏️editor/🕹️interaction/✏️draw-solid/🫧️transient/🧪️tests/🧫️fixtures/✏️set-footprint-draft/📐️raise/📸️snapshot/➡️after/🔣️.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🌐️any/✏️editor/🕹️interaction/✏️draw-solid/🫧️transient/🧪️tests/🧫️fixtures/✏️set-footprint-draft/📐️raise/🦠️mutation/🔣️.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🌐️any/✏️editor/🕹️interaction/✏️draw-solid/🫧️transient/🧪️tests/🧫️fixtures/✏️set-footprint-draft/🖊️draw/📸️snapshot/⬅️before/🔣️.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🌐️any/✏️editor/🕹️interaction/✏️draw-solid/🫧️transient/🧪️tests/🧫️fixtures/✏️set-footprint-draft/🖊️draw/📸️snapshot/➡️after/🔣️.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🌐️any/✏️editor/🕹️interaction/✏️draw-solid/🫧️transient/🧪️tests/🧫️fixtures/✏️set-footprint-draft/🖊️draw/🦠️mutation/🔣️.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🌐️any/✏️editor/🕹️interaction/✏️draw-solid/🫧️transient/🧪️tests/🧫️fixtures/✏️set-footprint-draft/🧱️commit/📸️snapshot/⬅️before/🔣️.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🌐️any/✏️editor/🕹️interaction/✏️draw-solid/🫧️transient/🧪️tests/🧫️fixtures/✏️set-footprint-draft/🧱️commit/📸️snapshot/➡️after/🔣️.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🌐️any/✏️editor/🕹️interaction/✏️draw-solid/🫧️transient/🧪️tests/🧫️fixtures/✏️set-footprint-draft/🧱️commit/🦠️mutation/🔣️.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🌐️any/✏️editor/🕹️interaction/✏️draw-solid/🫧️transient/🧪️tests/🧫️fixtures/✏️set-footprint-draft/❌️cancel/📸️snapshot/⬅️before/🔣️.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🌐️any/✏️editor/🕹️interaction/✏️draw-solid/🫧️transient/🧪️tests/🧫️fixtures/✏️set-footprint-draft/❌️cancel/📸️snapshot/➡️after/🔣️.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🌐️any/✏️editor/🕹️interaction/✏️draw-solid/🫧️transient/🧪️tests/🧫️fixtures/✏️set-footprint-draft/❌️cancel/🦠️mutation/🔣️.json`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/Cargo.lock (stale entries removed, live only)`
- `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️22/COMPLETE-SEMIO-MCP-CONTROL-OF-EVERY-ARTIFACT-EDITOR/fem-draw-solid/apply.py`
- `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️22/COMPLETE-SEMIO-MCP-CONTROL-OF-EVERY-ARTIFACT-EDITOR/fem-draw-solid/check.py`
- `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️22/COMPLETE-SEMIO-MCP-CONTROL-OF-EVERY-ARTIFACT-EDITOR/report-fem-draw-solid.md`
- `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️22/COMPLETE-SEMIO-MCP-CONTROL-OF-EVERY-ARTIFACT-EDITOR/report-editors.md`
- `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️22/COMPLETE-SEMIO-MCP-CONTROL-OF-EVERY-ARTIFACT-EDITOR/kept-files.txt`
