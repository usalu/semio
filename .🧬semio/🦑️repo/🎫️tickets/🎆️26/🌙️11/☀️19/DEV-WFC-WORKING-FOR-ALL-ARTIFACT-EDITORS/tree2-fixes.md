# 🩹️ Changes in the frozen copy `~/.cache/semio-wfc/tree2` (24 December)

Paths as in the project. Own fixes as a patch against the machines' state: `tree2-own-fixes.patch` (`git apply` form, to offer to the authors).
Fixed before this list was started: terrain `stroke_limited`, jpg `progressive`, dxf `modern_entities`, dependency on `semio-s-artifact-stdio-dxf`.

| File | Source | Why |
| --- | --- | --- |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🔺️mesh/🚪️io/📤️export/🧵️serializers/🗿️artifacts/🖊️dwg/🔖️ac1024/✳️any/🦀️.rs` | own fix | import of `dropped`, `IoFidelity`, `Noticed` stood under `#[cfg(test)]` |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🔺️mesh/🚪️io/📤️export/🧵️serializers/🗿️artifacts/☁️las/🔖️1.0/✳️any/🦀️.rs` | own fix | `SemioTopology` not imported |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🔺️mesh/🚪️io/📤️export/🧵️serializers/🗿️artifacts/🧿️semio/🔖️v1/🧊️brep/🦀️.rs` | own fix | `out` read after move |
| `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🦀️.rs` | own fix | facade did not export `serializer_io_entry_of`, `deserializer_io_entry_of` |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📸️jpg/🏅️standards/🔖️jfif-1.01/🪆️subsets/🧾️document/🚪️io/🔡️huffman-and-bit-io/🦀️.rs` | own fix | `read_bit`, `read_bits`, `extend_sign` private, needed by `📈️progressive` |
| `🧰️framework/🛍️products/💻️os/🔨️modules/♾️infinite/🌍️world/🧵️interaction/⚙️authority-core/🦀️.rs` | own fix | `terrain_press_samples` missing (no machine has it) |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📸️jpg/🏅️standards/🔖️jfif-1.01/🪆️subsets/🧾️document/🚪️io/🦀️.rs` | own fix | mount of `📈️progressive` (by the coordinator, also in the live tree) |
| `🧰️framework/🛍️products/💻️os/🔨️modules/♾️infinite/🌍️world/🎛️host/🦀️.rs` | g1-m07 | other half of the terrain change (overlay, accessibility, stroke preview) |
| `🧰️framework/🛍️products/💻️os/🔨️modules/♾️infinite/🌍️world/🧩️components/🦀️.rs` | g1-m07 | other half of the terrain change (overlay, accessibility, stroke preview) |
| `🧰️framework/🛍️products/💻️os/🔨️modules/♾️infinite/🌍️world/🧲️cursors/🦀️.rs` | g1-m07 | other half of the terrain change (overlay, accessibility, stroke preview) |
| `🧰️framework/🛍️products/💻️os/🔨️modules/♾️infinite/🌍️world/🎛️host/🏔️terrain-overlay/🦀️.rs` | g1-m07 | other half of the terrain change (overlay, accessibility, stroke preview) |
| `🧰️framework/🛍️products/💻️os/🔨️modules/♾️infinite/🌍️world/🗃️model/🧰️testkit/🦀️.rs` | g1-m07 | other half of the terrain change (overlay, accessibility, stroke preview) |
| `🧰️framework/🛍️products/💻️os/🔨️modules/♾️infinite/🌍️world/🎛️host/🧪️tests/📜️journal-sequences/🏔️terrain-stroke.json` | g1-m07 | other half of the terrain change (overlay, accessibility, stroke preview) |
| `🧰️framework/🛍️products/💻️os/🔨️modules/♾️infinite/🌍️world/🎛️host/🧪️tests/📜️journal-sequences/🦀️.rs` | g1-m07 | other half of the terrain change (overlay, accessibility, stroke preview) |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🖊️drawing/🚪️io/📤️export/📦️packages/🦀️rust/Cargo.toml` | g1-m10 | half-arrived drawing/image conversions ("hub conversions"): mounted modules and the files they need |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🖊️drawing/🚪️io/📤️export/🦀️.rs` | g1-m21 | half-arrived drawing/image conversions ("hub conversions"): mounted modules and the files they need |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🖊️drawing/🚪️io/📤️export/🧵️serializers/🗿️artifacts/🧿️semio/🔖️v1/📑️document/🦀️.rs` | g1-m21 | half-arrived drawing/image conversions ("hub conversions"): mounted modules and the files they need |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🖊️drawing/🚪️io/📤️export/🧵️serializers/🗿️artifacts/🧿️semio/🔖️v1/🖼️image/🦀️.rs` | g1-m21 | half-arrived drawing/image conversions ("hub conversions"): mounted modules and the files they need |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🖊️drawing/🚪️io/📥️import/🦀️.rs` | g1-m10 | half-arrived drawing/image conversions ("hub conversions"): mounted modules and the files they need |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🖊️drawing/🚪️io/📥️import/🧩️deserializers/🗿️artifacts/🧿️semio/🔖️v1/📄️pages/🦀️.rs` | g1-m21 | half-arrived drawing/image conversions ("hub conversions"): mounted modules and the files they need |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🖊️drawing/🚪️io/📥️import/🧩️deserializers/🗿️artifacts/🧿️semio/🔖️v1/📑️document/🦀️.rs` | g1-m21 | half-arrived drawing/image conversions ("hub conversions"): mounted modules and the files they need |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🖊️drawing/🚪️io/📥️import/🧩️deserializers/🗿️artifacts/🧿️semio/🔖️v1/📽️presentation/🦀️.rs` | g1-m21 | half-arrived drawing/image conversions ("hub conversions"): mounted modules and the files they need |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🖊️drawing/🚪️io/📥️import/🧩️deserializers/🗿️artifacts/🧿️semio/🔖️v1/🕸️graph/🦀️.rs` | g1-m21 | half-arrived drawing/image conversions ("hub conversions"): mounted modules and the files they need |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🖊️drawing/🚪️io/📥️import/🧩️deserializers/🗿️artifacts/🧿️semio/🔖️v1/🖼️image/🦀️.rs` | g1-m21 | half-arrived drawing/image conversions ("hub conversions"): mounted modules and the files they need |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🖊️drawing/🚪️io/📥️import/🧪️tests/🌉️hub-conversions/🦀️.rs` | g1-m21 | half-arrived drawing/image conversions ("hub conversions"): mounted modules and the files they need |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🖊️drawing/🚪️io/🦀️.rs` | g1-m21 | half-arrived drawing/image conversions ("hub conversions"): mounted modules and the files they need |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🖼️image/🚪️io/📤️export/🦀️.rs` | g1-m21 | half-arrived drawing/image conversions ("hub conversions"): mounted modules and the files they need |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🖼️image/🚪️io/📤️export/🧪️tests/🌉️hub-conversions/🦀️.rs` | g1-m21 | half-arrived drawing/image conversions ("hub conversions"): mounted modules and the files they need |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🖼️image/🚪️io/📤️export/🧵️serializers/🗿️artifacts/🎞️gif/🔖️89a/✳️any/🦀️.rs` | g1-m21 | half-arrived drawing/image conversions ("hub conversions"): mounted modules and the files they need |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🖼️image/🚪️io/📤️export/🧵️serializers/🗿️artifacts/🎞️gif/🔖️89a/✳️any/🧪️tests/🔬️unit/🦀️.rs` | g1-m21 | half-arrived drawing/image conversions ("hub conversions"): mounted modules and the files they need |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🖼️image/🚪️io/📤️export/🧵️serializers/🗿️artifacts/🧿️semio/🔖️v1/📑️document/🦀️.rs` | g1-m21 | half-arrived drawing/image conversions ("hub conversions"): mounted modules and the files they need |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🖼️image/🚪️io/📥️import/🦀️.rs` | g1-m21 | half-arrived drawing/image conversions ("hub conversions"): mounted modules and the files they need |
| `✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/◻️2d/🏅️standards/🔖️1/📦️packages/🦀️rust/Cargo.toml` and `…/◻️2d/Cargo.lock` | own fix, also live | dev-dependency `usvg` missing (on the coordinator's instruction) |

## Live project at 05:12 (compared file by file)

- Already there: all own framework and stdio fixes (dwg, las, brep, plugin facade, jpg visibility and mount, `terrain_press_samples`), all drawing and image files (the export `Cargo.toml` differs only in line order), `usvg`.
- Still missing: g1-m07's terrain overlay. `🎛️host/🏔️terrain-overlay/🦀️.rs` is absent; `🎛️host/🦀️.rs` does not mount it, `🧩️components/🦀️.rs` has no `terrain_accessibility`, while `🎬️render` and `🔄️sync-and-overlay` already use both. `🧲️cursors/🦀️.rs` and the journal-sequence test are older too. The live `host` and `components` files have newer content of their own: merge, do not copy.
