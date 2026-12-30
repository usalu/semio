# Prototype source selection comparison

Compared managed cut source rows 8102e58d8c15 and 61236661e64e for 36747 unique paths selected by existing prototype module source receipts. Missing snapshot rows compare as absent. External secret paths were excluded.

| Prototype module | Selected paths | Changed paths |
| --- | ---: | ---: |
| 🌀️procedural | 30869 | 13 |
| 🌊️flow | 25198 | 8 |
| 🎨️flow-extension-draw | 13567 | 4 |
| 📃️flow-extension-list | 13534 | 4 |
| 🔤️flow-extension-primitive | 13538 | 4 |
| 🧊️flow-extension-brep | 23070 | 7 |
| 🧮️flow-extension-math | 13541 | 4 |

Unique changed paths: 17.

## Changed path groups
- ✏️s/🔌️plugins/🌀️procedural/🗿️artifacts (3): `✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🌀️generation2d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🪟️windows/👁️preview/🦀️.rs`, `✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🌀️generation2d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/🧬️generate/🪟️windows/👁️preview/🦀️.rs`, `✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🌀️generation2d/🏅️standards/🔖️1/🪆️subsets/✳️any/👁️viewer/🎭️modes/👁️view/🪟️windows/👁️preview/🦀️.rs`
- ✏️s/🔌️plugins/🌊️flow/🗿️artifacts (1): `✏️s/🔌️plugins/🌊️flow/🗿️artifacts/🌊️flow/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🪟️windows/👁️preview/🦀️.rs`
- ✏️s/🔌️plugins/🗄️stdio/🗿️artifacts (7): `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🔺️mesh/🚪️io/📤️export/📦️packages/🦀️rust/Cargo.toml`, `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🔺️mesh/🚪️io/📥️import/📦️packages/🦀️rust/Cargo.toml`, `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🖊️drawing/🚪️io/📤️export/📦️packages/🦀️rust/Cargo.toml`, `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🖼️image/🚪️io/📤️export/📦️packages/🦀️rust/Cargo.toml`, `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🧊️brep/🚪️io/📤️export/📦️packages/🦀️rust/Cargo.toml`, `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🧊️brep/🚪️io/📥️import/📦️packages/🦀️rust/Cargo.toml`, `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/📜️artifact-definition.json`
- 🌎️hub (1): `🌎️hub/Cargo.lock`
- 🧰️framework/🔨️modules/🖱️ui/🎬️scene (1): `🧰️framework/🔨️modules/🖱️ui/🎬️scene/🎬️scenes/🖼️plane/🔲️canvas2d-scene/🦀️.rs`
- 🧰️framework/🔨️modules/🖱️ui/🔤️typography (2): `🧰️framework/🔨️modules/🖱️ui/🔤️typography/🧩️component/🖼️glyph-rasterization/🦀️.rs`, `🧰️framework/🔨️modules/🖱️ui/🔤️typography/🧩️component/🧵️text-wrapping-and-font-fetch/🦀️.rs`
- 🧰️framework/🛍️products/💻️os/🔨️modules (2): `🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🖼️preview/🎬️payload/🦀️.rs`, `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/🔌️plugin-app-impl/🦀️.rs`

This is a planning comparison only; release products are unpublished and reuse requires matching the actual release receipt.
