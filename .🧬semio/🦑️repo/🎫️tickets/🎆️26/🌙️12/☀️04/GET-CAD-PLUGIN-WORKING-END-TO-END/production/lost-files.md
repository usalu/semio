# 🧾️ Lost files after the CAD module-path sweep (2026-12-24)

Read from the mesh only (`repo fleet mesh call <origin> read`), sha256-verified before placing. Placement was write-once (`open(path, "xb")`); nothing existing was overwritten, no declaring file was edited, no file was invented.

## Counts

- Declared file pairs absent, first run (this checker, `🧰️framework 🌎️hub ✏️s`): **196** pairs, **192** unique paths. (The brief's 203 was at 04:41, before the nine CAD recoveries.)
- Declared file pairs checked now: 78,629; absent after the sweep: **28** pairs, **26** unique paths.
- Placed from peers this run: **180** files (165 in the first pass, then 15 more in the rounds that followed what each placement exposed).

## Peers

- Read: g1-m01…m22 and g1-server (read verb only). g1-m09 and g1-m19 are not in the roster (no read possible). g1-m03 refused every path (`refused`), so its copies are unknown. Every other reachable peer answered `missing` or `found`.
- Peers that held copies: g1-m21 (38 first pass), g1-m15 (58), g1-m07 (43), g1-m14, g1-m17, g1-m10, g1-m18, g1-m20, g1-m01 (2). Where two peers held a file, their sha256 agreed.

## (a) False positives of the checker

- None identified among the remaining pairs. Every remaining path is a literal `#[path]`, `include_str!` or `include_bytes!` target that resolves to no file on disk or on any peer. The `concat!(…, $case, …)` macro form in gis is not matched by the scanner, and the case-folder paths it would build are real absences.
- The coordination note's "three paths in xml and curation" were not reproduced: the gbxml fixture was found on g1-m15 and placed.

## (b) Present on another machine and placed

Placed with matching sha256 (path, sha256 prefix, origin hashes agree):

- `✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/◻️2d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🧱️set-slot-restrictions/🧪️tests/⏭️skips-a-deleted-slot/🦀️.rs` (09703d8ce253)
- `✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/◻️2d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🧲️set-slot-pins/🧪️tests/⏭️skips-a-deleted-slot/🦀️.rs` (cd145b4a0ae5)
- `✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🔲️grid2d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🖐️assign-cells/🧪️tests/⏭️skips-a-masked-cell/🦀️.rs` (15c93637650c)
- `✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🌀️generation2d/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📤️export/🧵️serializers/🗿️artifacts/🖊️dwg/🔖️ac1018/✳️any/🦀️.rs` (b8ef80171031)
- `✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🌀️generation2d/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📥️import/🧩️deserializers/🗿️artifacts/🎨️svg/🔖️1.1/✳️any/🦀️.rs` (a901ff0ad642)
- `✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🌀️generation2d/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📥️import/🧩️deserializers/🗿️artifacts/📐️dxf/🔖️r12/✳️any/🦀️.rs` (d631a6855488)
- `✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🌀️generation2d/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📥️import/🧩️deserializers/🗿️artifacts/📖️pdf/🔖️1.4/✳️any/🦀️.rs` (db2eef2b2763)
- `✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🌀️generation2d/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📥️import/🧩️deserializers/🗿️artifacts/🖊️dwg/🔖️ac1018/✳️any/🦀️.rs` (5791e4e35f60)
- `✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🧊️generation3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📤️export/🧵️serializers/🗿️artifacts/📷️png/🔖️1.2/✳️any/🦀️.rs` (1b0ef99a39fb)
- `✏️s/🔌️plugins/🌊️flow/🗿️artifacts/🌊️flow/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🎛️patch-field-forms/🦀️.rs` (cd996b1ce25e)
- `✏️s/🔌️plugins/🌍️gis/🗿️artifacts/🏔️gisterrain/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/📂️local-file/🧪️tests/🧫️fixtures/🛬️file-drop.json` (11647d9b86e2)
- `✏️s/🔌️plugins/🌍️gis/🗿️artifacts/🏔️gisterrain/🏅️standards/🔖️1/🪆️subsets/✳️any/🖼️assets/🌋️volcano-crater/🌍️scenery.json` (14f1ec4c32da)
- `✏️s/🔌️plugins/🌍️gis/🗿️artifacts/🏔️gisterrain/🏅️standards/🔖️1/🪆️subsets/✳️any/🖼️assets/🌋️volcano-crater/🏔️elevation.json` (ddd87e7d5d54)
- `✏️s/🔌️plugins/🌍️gis/🗿️artifacts/🏔️gisterrain/🏅️standards/🔖️1/🪆️subsets/✳️any/🖼️assets/🌋️volcano-crater/🗣️.dsl.semio` (c98a7158ff8a)
- `✏️s/🔌️plugins/🌍️gis/🗿️artifacts/🏔️gisterrain/🏅️standards/🔖️1/🪆️subsets/✳️any/🖼️assets/🏞️alpine-valley/🌍️scenery.json` (51117d905175)
- `✏️s/🔌️plugins/🌍️gis/🗿️artifacts/🏔️gisterrain/🏅️standards/🔖️1/🪆️subsets/✳️any/🖼️assets/🏞️alpine-valley/🏔️elevation.json` (9873565818ee)
- `✏️s/🔌️plugins/🌍️gis/🗿️artifacts/🏔️gisterrain/🏅️standards/🔖️1/🪆️subsets/✳️any/🖼️assets/🏞️alpine-valley/🗣️.dsl.semio` (d9deba7694f9)
- `✏️s/🔌️plugins/🌍️gis/🗿️artifacts/🏔️gisterrain/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📤️export/🧵️serializers/🗿️artifacts/📷️png/🔖️1.2/✳️any/🦀️.rs` (9cda89289654)
- `✏️s/🔌️plugins/🌍️gis/🗿️artifacts/🏔️gisterrain/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📥️import/🧩️deserializers/🗿️artifacts/☁️las/🔖️1.0/✳️any/🦀️.rs` (168f8ca84ba6)
- `✏️s/🔌️plugins/🌍️gis/🗿️artifacts/🏔️gisterrain/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📥️import/🧩️deserializers/🗿️artifacts/🔺️stl/🔖️ascii/✳️any/🦀️.rs` (e49f648ac89c)
- `✏️s/🔌️plugins/🌍️gis/🗿️artifacts/🏔️gisterrain/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📥️import/🧩️deserializers/🗿️artifacts/🗿️obj/🔖️3.0/✳️any/🦀️.rs` (30a84a1539d2)
- `✏️s/🔌️plugins/🌍️gis/🗿️artifacts/🏔️gisterrain/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📥️import/🧩️deserializers/🗿️artifacts/🧊️gltf/🔖️2.0/✳️any/🦀️.rs` (2356e227af9a)
- `✏️s/🔌️plugins/🌍️gis/🗿️artifacts/🏔️gisterrain/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📥️import/🧩️deserializers/🗿️artifacts/🧱️ply/🔖️1.0/✳️any/🦀️.rs` (6c4e2332f25a)
- `✏️s/🔌️plugins/🌍️gis/🗿️artifacts/🗺️gismap/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🪟️windows/🗺️map/🎚️config/🧪️tests/🧫️fixtures/↕️set-layer-order/✅️ok/🎯️outcome/🔣️.json` (7a5a7d68df9a)
- `✏️s/🔌️plugins/🌍️gis/🗿️artifacts/🗺️gismap/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🪟️windows/🗺️map/🎚️config/🧪️tests/🧫️fixtures/↕️set-layer-order/✅️ok/📸️snapshot/➡️after/🔣️.json` (013f57533bb7)
- `✏️s/🔌️plugins/🌍️gis/🗿️artifacts/🗺️gismap/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🪟️windows/🗺️map/🎚️config/🧪️tests/🧫️fixtures/↕️set-layer-order/✅️ok/📸️snapshot/⬅️before/🔣️.json` (517845fe6911)
- `✏️s/🔌️plugins/🌍️gis/🗿️artifacts/🗺️gismap/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🪟️windows/🗺️map/🎚️config/🧪️tests/🧫️fixtures/↕️set-layer-order/✅️ok/🔺️diff/🔣️.json` (266d9177fa0b)
- `✏️s/🔌️plugins/🌍️gis/🗿️artifacts/🗺️gismap/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🪟️windows/🗺️map/🎚️config/🧪️tests/🧫️fixtures/↕️set-layer-order/✅️ok/🦠️mutation/🔣️.json` (d34addf01b88)
- `✏️s/🔌️plugins/🌍️gis/🗿️artifacts/🗺️gismap/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🪟️windows/🗺️map/🎚️config/🧪️tests/🧫️fixtures/↕️set-layer-order/🟰️nop/🎯️outcome/🔣️.json` (d2a81b51136a)
- `✏️s/🔌️plugins/🌍️gis/🗿️artifacts/🗺️gismap/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🪟️windows/🗺️map/🎚️config/🧪️tests/🧫️fixtures/↕️set-layer-order/🟰️nop/📸️snapshot/➡️after/🔣️.json` (013f57533bb7)
- `✏️s/🔌️plugins/🌍️gis/🗿️artifacts/🗺️gismap/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🪟️windows/🗺️map/🎚️config/🧪️tests/🧫️fixtures/↕️set-layer-order/🟰️nop/📸️snapshot/⬅️before/🔣️.json` (013f57533bb7)
- `✏️s/🔌️plugins/🌍️gis/🗿️artifacts/🗺️gismap/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🪟️windows/🗺️map/🎚️config/🧪️tests/🧫️fixtures/↕️set-layer-order/🟰️nop/🔺️diff/🔣️.json` (06a47cf1fb78)
- `✏️s/🔌️plugins/🌍️gis/🗿️artifacts/🗺️gismap/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🪟️windows/🗺️map/🎚️config/🧪️tests/🧫️fixtures/↕️set-layer-order/🟰️nop/🦠️mutation/🔣️.json` (d34addf01b88)
- `✏️s/🔌️plugins/🌍️gis/🗿️artifacts/🗺️gismap/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🪟️windows/🗺️map/🧪️tests/🧫️fixtures/🪛️map-tool/🔣️.json` (5e78afff887f)
- `✏️s/🔌️plugins/🌍️gis/🗿️artifacts/🗺️gismap/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/🗺️features/🧪️tests/🧫️fixtures/🔣️.json` (063e07d211fd)
- `✏️s/🔌️plugins/🌍️gis/🗿️artifacts/🗺️gismap/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/🗺️features/🧪️tests/🧫️fixtures/🧰️map-tools/🔣️.json` (f2907170217b)
- `✏️s/🔌️plugins/🌍️gis/🗿️artifacts/🗺️gismap/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📌️panels/🧪️tests/🧫️fixtures/🔣️.json` (f401e5b12d93)
- `✏️s/🔌️plugins/🌍️gis/🗿️artifacts/🗺️gismap/🏅️standards/🔖️1/🪆️subsets/✳️any/👁️viewer/🎭️modes/👁️view/🪟️windows/🗺️map/🎚️config/🧪️tests/🧫️fixtures/↕️set-layer-order/✅️ok/🎯️outcome/🔣️.json` (7a5a7d68df9a)
- `✏️s/🔌️plugins/🌍️gis/🗿️artifacts/🗺️gismap/🏅️standards/🔖️1/🪆️subsets/✳️any/👁️viewer/🎭️modes/👁️view/🪟️windows/🗺️map/🎚️config/🧪️tests/🧫️fixtures/↕️set-layer-order/✅️ok/📸️snapshot/➡️after/🔣️.json` (26c0a2ecfc34)
- `✏️s/🔌️plugins/🌍️gis/🗿️artifacts/🗺️gismap/🏅️standards/🔖️1/🪆️subsets/✳️any/👁️viewer/🎭️modes/👁️view/🪟️windows/🗺️map/🎚️config/🧪️tests/🧫️fixtures/↕️set-layer-order/✅️ok/📸️snapshot/⬅️before/🔣️.json` (3bd1f92968d0)
- `✏️s/🔌️plugins/🌍️gis/🗿️artifacts/🗺️gismap/🏅️standards/🔖️1/🪆️subsets/✳️any/👁️viewer/🎭️modes/👁️view/🪟️windows/🗺️map/🎚️config/🧪️tests/🧫️fixtures/↕️set-layer-order/✅️ok/🔺️diff/🔣️.json` (6e518cd62463)
- `✏️s/🔌️plugins/🌍️gis/🗿️artifacts/🗺️gismap/🏅️standards/🔖️1/🪆️subsets/✳️any/👁️viewer/🎭️modes/👁️view/🪟️windows/🗺️map/🎚️config/🧪️tests/🧫️fixtures/↕️set-layer-order/✅️ok/🦠️mutation/🔣️.json` (d62ea1707203)
- `✏️s/🔌️plugins/🌍️gis/🗿️artifacts/🗺️gismap/🏅️standards/🔖️1/🪆️subsets/✳️any/👁️viewer/🎭️modes/👁️view/🪟️windows/🗺️map/🎚️config/🧪️tests/🧫️fixtures/↕️set-layer-order/🟰️nop/🎯️outcome/🔣️.json` (d2a81b51136a)
- `✏️s/🔌️plugins/🌍️gis/🗿️artifacts/🗺️gismap/🏅️standards/🔖️1/🪆️subsets/✳️any/👁️viewer/🎭️modes/👁️view/🪟️windows/🗺️map/🎚️config/🧪️tests/🧫️fixtures/↕️set-layer-order/🟰️nop/📸️snapshot/➡️after/🔣️.json` (26c0a2ecfc34)
- `✏️s/🔌️plugins/🌍️gis/🗿️artifacts/🗺️gismap/🏅️standards/🔖️1/🪆️subsets/✳️any/👁️viewer/🎭️modes/👁️view/🪟️windows/🗺️map/🎚️config/🧪️tests/🧫️fixtures/↕️set-layer-order/🟰️nop/📸️snapshot/⬅️before/🔣️.json` (26c0a2ecfc34)
- `✏️s/🔌️plugins/🌍️gis/🗿️artifacts/🗺️gismap/🏅️standards/🔖️1/🪆️subsets/✳️any/👁️viewer/🎭️modes/👁️view/🪟️windows/🗺️map/🎚️config/🧪️tests/🧫️fixtures/↕️set-layer-order/🟰️nop/🔺️diff/🔣️.json` (ca3d163bab05)
- `✏️s/🔌️plugins/🌍️gis/🗿️artifacts/🗺️gismap/🏅️standards/🔖️1/🪆️subsets/✳️any/👁️viewer/🎭️modes/👁️view/🪟️windows/🗺️map/🎚️config/🧪️tests/🧫️fixtures/↕️set-layer-order/🟰️nop/🦠️mutation/🔣️.json` (d62ea1707203)
- `✏️s/🔌️plugins/🌍️gis/🗿️artifacts/🗺️gismap/🗺️tiles/🌍️gis-policy/🧪️tests/🧫️fixtures/↕️layer-order/🔣️.json` (17225c00ab2f)
- `✏️s/🔌️plugins/🌍️gis/🗿️artifacts/🗺️gismap/🗺️tiles/🌍️gis-policy/🧪️tests/🧫️fixtures/🎨️overlay-style/🔣️.json` (90fb897a552b)
- `✏️s/🔌️plugins/🎞️animate/🗿️artifacts/🎬️presentation/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📤️export/🧵️serializers/🗿️artifacts/📝️md/🔖️commonmark/✳️any/🦀️.rs` (9b5c7574542e)
- `✏️s/🔌️plugins/🎞️animate/🗿️artifacts/🎬️presentation/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📤️export/🧵️serializers/🗿️artifacts/📷️png/🔖️1.2/✳️any/🦀️.rs` (6806ee5c2c63)
- `✏️s/🔌️plugins/🎞️animate/🗿️artifacts/🎬️presentation/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📥️import/🧩️deserializers/🗿️artifacts/📝️md/🔖️commonmark/✳️any/🦀️.rs` (d8a5ee7ded65)
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/◻️2d/🏅️standards/🔖️1/🪆️subsets/🌐️any/🚪️io/📥️import/🧩️deserializers/🗿️artifacts/📊️csv/🔖️rfc4180/✳️any/🦀️.rs` (5fb7de1168b5)
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/◻️2d/🏅️standards/🔖️1/🪆️subsets/📈️analysis/🧬️schema/🧬️mutations/🗑️delete-mesh-size/🧪️tests/✅️applies/🦀️.rs` (f1f3d1b1511a)
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/◻️2d/🏅️standards/🔖️1/🪆️subsets/📈️analysis/🧬️schema/🧬️mutations/🗑️delete-mesh-size/🧪️tests/🚫️denies/🦀️.rs` (7ace61bcf7d8)
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/◻️2d/🏅️standards/🔖️1/🪆️subsets/📈️analysis/🧬️schema/🧬️mutations/🧩️create-mesh-size/🧪️tests/✅️applies/🦀️.rs` (e1b0c05dbe98)
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/◻️2d/🏅️standards/🔖️1/🪆️subsets/📈️analysis/🧬️schema/🧬️mutations/🧩️create-mesh-size/🧪️tests/🚫️denies/🦀️.rs` (cb61ce769f94)
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/◻️2d/🏅️standards/🔖️1/🪆️subsets/📈️analysis/🧬️schema/🧬️mutations/🩹️change-analysis-settings/🧪️tests/✅️applies/🦀️.rs` (663db30cd8bd)
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/◻️2d/🏅️standards/🔖️1/🪆️subsets/📈️analysis/🧬️schema/🧬️mutations/🩹️change-analysis-settings/🧪️tests/🚫️denies/🦀️.rs` (724e0a4b69b0)
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/◻️2d/🏅️standards/🔖️1/🪆️subsets/📈️analysis/🧬️schema/🧬️mutations/🩹️change-mesh-settings/🧪️tests/✅️applies/🦀️.rs` (367e9553a8e8)
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/◻️2d/🏅️standards/🔖️1/🪆️subsets/📈️analysis/🧬️schema/🧬️mutations/🩹️change-mesh-settings/🧪️tests/🚫️denies/🦀️.rs` (08fe01bbd4e3)
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/◻️2d/🏅️standards/🔖️1/🪆️subsets/📈️analysis/🧬️schema/🧬️mutations/🩹️change-mesh-size/🧪️tests/✅️applies/🦀️.rs` (37c345786920)
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/◻️2d/🏅️standards/🔖️1/🪆️subsets/📈️analysis/🧬️schema/🧬️mutations/🩹️change-mesh-size/🧪️tests/🚫️denies/🦀️.rs` (4aa08055b45f)
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🌐️any/✏️editor/🎮️commands/🧪️tests/🗨️form-requests/🦀️.rs` (731c3f666ab7)
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🌐️any/🚪️io/📥️import/🧩️deserializers/🗿️artifacts/📊️csv/🔖️rfc4180/✳️any/🦀️.rs` (2bd1ca5b84c0)
- `✏️s/🔌️plugins/🏛️architect/🗿️artifacts/🏛️program/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📥️import/🧩️deserializers/🗿️artifacts/🎒️zip/🔖️2.0/✳️any/🦀️.rs` (d50897304de8)
- `✏️s/🔌️plugins/🏛️architect/🗿️artifacts/🏛️program/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📥️import/🧩️deserializers/🗿️artifacts/📕️xlsx/🔖️ecma-376/✳️any/🦀️.rs` (d00205456529)
- `✏️s/🔌️plugins/📋️forms/🗿️artifacts/📋️forms/🏅️standards/🔖️1/🪆️subsets/✳️any/👁️viewer/🧪️tests/🚧️declared-action-law/🦀️.rs` (b4bc1c90289e)
- `✏️s/🔌️plugins/📖️playbook/🗿️artifacts/📖️playbook/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📤️export/🧵️serializers/🗿️artifacts/📜️docx/🔖️ecma-376/✳️any/🦀️.rs` (7dc653dc228b)
- `✏️s/🔌️plugins/📖️playbook/🗿️artifacts/📖️playbook/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📤️export/🧵️serializers/🗿️artifacts/📝️md/🔖️commonmark/✳️any/🦀️.rs` (6307674ab9df)
- `✏️s/🔌️plugins/📖️playbook/🗿️artifacts/📖️playbook/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📥️import/🧩️deserializers/🗿️artifacts/📜️docx/🔖️ecma-376/✳️any/🦀️.rs` (afb81149c9ff)
- `✏️s/🔌️plugins/📖️playbook/🗿️artifacts/📖️playbook/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📥️import/🧩️deserializers/🗿️artifacts/📝️md/🔖️commonmark/✳️any/🦀️.rs` (4ad69dabe709)
- `✏️s/🔌️plugins/📖️playbook/🧩️extensions/🌀️procedural/🧪️tests/🚧️declared-action-law/🦀️.rs` (136c44d007a2)
- `✏️s/🔌️plugins/📜️imperative/🗿️artifacts/📜️procedure/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📤️export/🧵️serializers/🗿️artifacts/📝️md/🔖️commonmark/✳️any/🦀️.rs` (7535a5258ee8)
- `✏️s/🔌️plugins/📜️imperative/🗿️artifacts/📜️procedure/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📥️import/🧩️deserializers/🗿️artifacts/📝️md/🔖️commonmark/✳️any/🦀️.rs` (1d6e94ba1a8c)
- `✏️s/🔌️plugins/🔋️energy/🔨️modules/⚡️simulation/⚙️engine/🛋️comfort/🧪️tests/🧫️fixtures/🔣️.json` (e883540433fc)
- `✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🪟️windows/⚡️simulation/🧪️tests/🔬️unit/weather-states.json` (0f1614e63f29)
- `✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🪟️windows/📈️results/🦀️.rs` (a8a4284ae226)
- `✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📇️routes/🧪️tests/🔬️unit/🦀️.rs` (d4baf9bddd22)
- `✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📥️import/🧩️deserializers/🗿️artifacts/📰️xml/🔖️1.0/🌿️gbxml/🧪️tests/🧫️fixtures/imperial-two-rooms.xml` (01735762ad59)
- `✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🧬️mutations/🥂️window-layer/💨️delete-gas/⛔️refuses/🎯️outcome/🔣️.json` (8e7c9b6ea4c7)
- `✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🧬️mutations/🥂️window-layer/💨️delete-gas/⛔️refuses/📸️snapshot/➡️after/🔣️.json` (d38a1b25ee46)
- `✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🧬️mutations/🥂️window-layer/💨️delete-gas/⛔️refuses/📸️snapshot/⬅️before/🔣️.json` (d38a1b25ee46)
- `✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🧬️mutations/🥂️window-layer/💨️delete-gas/⛔️refuses/🔺️diff/🔣️.json` (ca3d163bab05)
- `✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🧬️mutations/🥂️window-layer/💨️delete-gas/⛔️refuses/🦠️mutation/🔣️.json` (b1deb2a60081)
- `✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🧬️mutations/🥂️window-layer/💨️delete-gas/✅️applies/🎯️outcome/🔣️.json` (7a5a7d68df9a)
- `✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🧬️mutations/🥂️window-layer/💨️delete-gas/✅️applies/📸️snapshot/➡️after/🔣️.json` (dea18cb0d395)
- `✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🧬️mutations/🥂️window-layer/💨️delete-gas/✅️applies/📸️snapshot/⬅️before/🔣️.json` (e3c87a4448dc)
- `✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🧬️mutations/🥂️window-layer/💨️delete-gas/✅️applies/🔺️diff/🔣️.json` (fd228ceb733c)
- `✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🧬️mutations/🥂️window-layer/💨️delete-gas/✅️applies/🦠️mutation/🔣️.json` (b3a19decc444)
- `✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🧬️mutations/🥂️window-layer/🧊️create-glazing/⛔️refuses/🎯️outcome/🔣️.json` (b2a07154269e)
- `✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🧬️mutations/🥂️window-layer/🧊️create-glazing/⛔️refuses/📸️snapshot/➡️after/🔣️.json` (7d7407310136)
- `✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🧬️mutations/🥂️window-layer/🧊️create-glazing/⛔️refuses/📸️snapshot/⬅️before/🔣️.json` (7d7407310136)
- `✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🧬️mutations/🥂️window-layer/🧊️create-glazing/⛔️refuses/🔺️diff/🔣️.json` (ca3d163bab05)
- `✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🧬️mutations/🥂️window-layer/🧊️create-glazing/⛔️refuses/🦠️mutation/🔣️.json` (798be1642466)
- `✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🧬️mutations/🥂️window-layer/🧊️create-glazing/✅️applies/🎯️outcome/🔣️.json` (7a5a7d68df9a)
- `✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🧬️mutations/🥂️window-layer/🧊️create-glazing/✅️applies/📸️snapshot/➡️after/🔣️.json` (34783f6641f8)
- `✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🧬️mutations/🥂️window-layer/🧊️create-glazing/✅️applies/📸️snapshot/⬅️before/🔣️.json` (7d7407310136)
- `✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🧬️mutations/🥂️window-layer/🧊️create-glazing/✅️applies/🔺️diff/🔣️.json` (b10b7b1cdd2a)
- `✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🧬️mutations/🥂️window-layer/🧊️create-glazing/✅️applies/🦠️mutation/🔣️.json` (3d82f19a3a29)
- `✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🧬️mutations/🥂️window-layer/🫗️delete-glazing/⛔️refuses/🎯️outcome/🔣️.json` (8e7c9b6ea4c7)
- `✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🧬️mutations/🥂️window-layer/🫗️delete-glazing/⛔️refuses/📸️snapshot/➡️after/🔣️.json` (4e26fa5b8d31)
- `✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🧬️mutations/🥂️window-layer/🫗️delete-glazing/⛔️refuses/📸️snapshot/⬅️before/🔣️.json` (4e26fa5b8d31)
- `✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🧬️mutations/🥂️window-layer/🫗️delete-glazing/⛔️refuses/🔺️diff/🔣️.json` (ca3d163bab05)
- `✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🧬️mutations/🥂️window-layer/🫗️delete-glazing/⛔️refuses/🦠️mutation/🔣️.json` (1b418bb5b2d0)
- `✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🧬️mutations/🥂️window-layer/🫗️delete-glazing/✅️applies/🎯️outcome/🔣️.json` (7a5a7d68df9a)
- `✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🧬️mutations/🥂️window-layer/🫗️delete-glazing/✅️applies/📸️snapshot/➡️after/🔣️.json` (7d1707cd6873)
- `✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🧬️mutations/🥂️window-layer/🫗️delete-glazing/✅️applies/📸️snapshot/⬅️before/🔣️.json` (7d7407310136)
- `✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🧬️mutations/🥂️window-layer/🫗️delete-glazing/✅️applies/🔺️diff/🔣️.json` (e559496685e9)
- `✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🧬️mutations/🥂️window-layer/🫗️delete-glazing/✅️applies/🦠️mutation/🔣️.json` (542e0ecf39c1)
- `✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🧬️mutations/🥂️window-layer/🫧️create-gas/⛔️refuses/🎯️outcome/🔣️.json` (b2a07154269e)
- `✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🧬️mutations/🥂️window-layer/🫧️create-gas/⛔️refuses/📸️snapshot/➡️after/🔣️.json` (e3c87a4448dc)
- `✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🧬️mutations/🥂️window-layer/🫧️create-gas/⛔️refuses/📸️snapshot/⬅️before/🔣️.json` (e3c87a4448dc)
- `✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🧬️mutations/🥂️window-layer/🫧️create-gas/⛔️refuses/🔺️diff/🔣️.json` (ca3d163bab05)
- `✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🧬️mutations/🥂️window-layer/🫧️create-gas/⛔️refuses/🦠️mutation/🔣️.json` (c4a3d829ad3b)
- `✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🧬️mutations/🥂️window-layer/🫧️create-gas/✅️applies/🎯️outcome/🔣️.json` (7a5a7d68df9a)
- `✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🧬️mutations/🥂️window-layer/🫧️create-gas/✅️applies/📸️snapshot/➡️after/🔣️.json` (d7eb6d730b67)
- `✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🧬️mutations/🥂️window-layer/🫧️create-gas/✅️applies/📸️snapshot/⬅️before/🔣️.json` (e3c87a4448dc)
- `✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🧬️mutations/🥂️window-layer/🫧️create-gas/✅️applies/🔺️diff/🔣️.json` (26b5e72cb6da)
- `✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🧬️mutations/🥂️window-layer/🫧️create-gas/✅️applies/🦠️mutation/🔣️.json` (7f5194e1d2e5)
- `✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🥂️window-layer/💨️delete-gas/🧪️tests/⛔️refuses/🦀️.rs` (929f5e4d020f)
- `✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🥂️window-layer/💨️delete-gas/🧪️tests/✅️applies/🦀️.rs` (d42f57b697ba)
- `✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🥂️window-layer/🧊️create-glazing/🧪️tests/⛔️refuses/🦀️.rs` (533d1e9a635d)
- `✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🥂️window-layer/🧊️create-glazing/🧪️tests/✅️applies/🦀️.rs` (8667a17323c0)
- `✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🥂️window-layer/🫗️delete-glazing/🧪️tests/⛔️refuses/🦀️.rs` (7e9e804aa9a0)
- `✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🥂️window-layer/🫗️delete-glazing/🧪️tests/✅️applies/🦀️.rs` (0e65afee67fe)
- `✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🥂️window-layer/🫧️create-gas/🧪️tests/⛔️refuses/🦀️.rs` (65c2ce7492e8)
- `✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🥂️window-layer/🫧️create-gas/🧪️tests/✅️applies/🦀️.rs` (ff3e0e688a25)
- `✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧵️simulation-session/🧪️tests/🧫️fixtures/🌦️weather-sources/🔣️.json` (47abff8f4877)
- `✏️s/🔌️plugins/🔋️energy/🧩️extensions/🌦️epw/🧪️tests/🧫️fixtures/📈️summary/🔣️.json` (b7ddf358503d)
- `✏️s/🔌️plugins/🔱️trinity/🗿️artifacts/♻️rewriting/🤖️generated/🫲️rewrite-rule/🦀️.rs` (d73b17882dfc)
- `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📬️completion/🎟️close/🧪️tests/🔬️cursor/🦀️.rs` (7a6ddb2a3b6f)
- `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📥️import/🧩️deserializers/🗿️artifacts/📐️dxf/🔖️r12/✳️any/🦀️.rs` (47717aa1a58f)
- `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📥️import/🧩️deserializers/🗿️artifacts/📖️pdf/🔖️1.4/✳️any/🦀️.rs` (7b7aa4202442)
- `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📥️import/🧩️deserializers/🗿️artifacts/🖊️dwg/🔖️ac1018/✳️any/🦀️.rs` (0f4251d9938f)
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🎥️mp4/🏅️standards/🔖️isobmff/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/📱️phone-video/🔣️.json` (c80aeff09cac)
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/📚️catalog/📦️pack/🧪️tests/🧫️fixtures/ifcopenshell/2x3.json` (d1ee3fe89816)
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/📚️catalog/📦️pack/🧪️tests/🧫️fixtures/ifcopenshell/4.json` (a75196fe440a)
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/📚️catalog/📦️pack/🧪️tests/🧫️fixtures/ifcopenshell/4x3.json` (f22dbe701e71)
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📸️jpg/🏅️standards/🔖️jfif-1.01/🪆️subsets/🧾️document/🚪️io/🧪️tests/🧫️fixtures/📈️progressive/🔣️.json` (b20dd60eca55)
- `✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/◻️2d/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📥️import/🧩️deserializers/🗿️artifacts/🎨️svg/🔖️1.1/✳️any/🦀️.rs` (0a372f754995)
- `✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/◻️2d/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📥️import/🧩️deserializers/🗿️artifacts/📐️dxf/🔖️r12/✳️any/🦀️.rs` (873a8797333e)
- `✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/◻️2d/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📥️import/🧩️deserializers/🗿️artifacts/📖️pdf/🔖️1.4/✳️any/🦀️.rs` (9dc7d4d1882d)
- `✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/🖐️5d/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📤️export/🧵️serializers/🗿️artifacts/🔺️stl/🔖️ascii/✳️any/🦀️.rs` (be359fb299aa)
- `✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📤️export/🧵️serializers/🗿️artifacts/📷️png/🔖️1.2/✳️any/🦀️.rs` (417bc65672d0)
- `✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📤️export/🧵️serializers/🗿️artifacts/🔺️stl/🔖️ascii/✳️any/🦀️.rs` (a2cdd5a5f909)
- `✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📤️export/🧵️serializers/🗿️artifacts/🧊️gltf/🔖️2.0/✳️any/🦀️.rs` (feb6826d7b9b)
- `✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📤️export/🧵️serializers/🗿️artifacts/🧱️ply/🔖️1.0/✳️any/🦀️.rs` (cbb7ae73d289)
- `✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📥️import/🧩️deserializers/🗿️artifacts/🧊️gltf/🔖️2.0/✳️any/🦀️.rs` (65040ea20d36)
- `✏️s/🧪️tests/💡️declared-inference/🧫️fixtures/🎲️seeded-searches/🔣️.json` (00f40b78c1d5)
- `✏️s/🧪️tests/💡️declared-inference/🧫️fixtures/📑️norm-reports/🔣️.json` (13187eaedefa)
- `🌎️hub/🗿️artifact-authority/🧪️tests/🧫️fixtures/🧷️original-query/🔣️.json` (21138d9f7563)
- `🧰️framework/🔨️modules/🌱️value/🛬️decode/🧳️owned/🌳️value/🧪️tests/🧫️fixtures/🔣️quote-walks.json` (8df4ea15cbe6)
- `🧰️framework/🔨️modules/🔲️pixels/🎞️gif/🧵️encode-job/🧪️tests/🔬️unit/🦀️.rs` (a44c3f970523)
- `🧰️framework/🔨️modules/🔲️pixels/📄️pages/🧪️tests/🔬️unit/🦀️.rs` (631ed526699d)
- `🧰️framework/🔨️modules/🖱️ui/🎬️scene/🧪️tests/🧫️fixtures/🎨️node-graph-marks/🔣️.json` (574d0555a2d1)
- `🧰️framework/🔨️modules/🖱️ui/🖥️host/🧪️tests/🔗️external-link/🦀️.rs` (b5ec8f48e5b5)
- `🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/🏠️workspace/🧩️artifact-app-frames/🧪️tests/🧫️fixtures/records-appendable.json` (9ab6463cb111)
- `🧰️framework/🛍️products/💻️os/🔨️modules/🌿️vcs/🚪️io/💾️binary/🌊️edit-identity/🧪️tests/🦀️.rs` (1b3dfbe582c4)
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🚧️agent-replacement-guard/🧪️tests/🧫️fixtures/🧵️follow-up.json` (8728378d61c2)
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🗺️WorldTerrainLayer/📏️measure/🧪️tests/🔣️.json` (82042944e62d)
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🗺️WorldTerrainLayer/🚦️load-status/🧪️tests/🔣️.json` (27d845fb4f1d)
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🗺️WorldTerrainLayer/🧭️legend/🧪️tests/🔣️.json` (1cf1adc8f4fc)
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🧭️TiledMapHost/🧪️tests/🧫️fixtures/🔎️place-search/🔣️.json` (a3982a99e4fc)
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🧭️TiledMapHost/🧪️tests/🧫️fixtures/🧾️attribution/🔣️.json` (c7a01af9aa42)
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🌐️any/✏️editor/🎮️commands/🧫️fixtures/🗨️form-requests/🔣️.json` (08e6b84ee2c1)
- `✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🪟️windows/📈️results/🎚️config/🦀️.rs` (86578edaafb5)
- `✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🪟️windows/📈️results/🧪️tests/🔬️unit/🦀️.rs` (cb63ceecf739)
- `🧰️framework/🔨️modules/🔲️pixels/🎞️gif/🧵️encode-job/🧪️tests/🧫️fixtures/🔣️.json` (db45fb3b2b65)
- `🧰️framework/🔨️modules/🖱️ui/🖥️host/🧪️tests/🧫️fixtures/🔗️external-link/🔣️.json` (c7a28c37476a)
- `🧰️framework/🛍️products/💻️os/🔨️modules/🌿️vcs/🚪️io/💾️binary/🌊️edit-identity/🧪️tests/🔣️.json` (f6585069f395)
- `✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🪟️windows/📈️results/🎚️config/🚪️io/🦀️.rs` (4aab25ad8f73)
- `✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🪟️windows/📈️results/🎚️config/🧬️schema/🦀️.rs` (252336f40d21)
- `✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🪟️windows/📈️results/🎚️config/🧬️schema/🧬️mutations/🦀️.rs` (94364994be63)
- `✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🪟️windows/📈️results/🎚️config/🚪️io/💾️binary/🦀️.rs` (b2410c3ebae6)
- `✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🪟️windows/📈️results/🎚️config/🚪️io/📝️text/🦀️.rs` (ce3fa2f8130a)
- `✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🪟️windows/📈️results/🎚️config/🧬️schema/🧬️mutations/🎚️set-view/🦀️.rs` (7058a68f2099)
- `✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🪟️windows/📈️results/🎚️config/🚪️io/💾️binary/🧬️mutations/🦀️.rs` (db80d735c853)
- `✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🪟️windows/📈️results/🎚️config/🚪️io/📝️text/🧬️mutations/🦀️.rs` (dd26f0925dc3)
- `✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🪟️windows/📈️results/🎚️config/🧬️schema/🧬️mutations/🎚️set-view/🧪️tests/⚖️law/🦀️.rs` (f9e17d23526d)

## (c) In git history

- `🧰️framework/🔨️modules/🌱️value/♻️retirement/🔗️arc-custody/📦️original/🧪️tests/🦀️.rs`
  - git: 9 commits, last deletion `fbf4da6a5aa6`
  - declared by `🧰️framework/🔨️modules/🌱️value/♻️retirement/🔗️arc-custody/📦️original/🦀️.rs`
- `🧰️framework/🔨️modules/🗣️dsl/🧬️schema/🫴️receiving/🎟️work/🧪️tests/📥️bank/🦀️.rs`
  - git: 8 commits, last deletion `8fdb3e10b975`
  - declared by `🧰️framework/🔨️modules/🗣️dsl/🧬️schema/🛬️receive/🧪️tests/🦀️.rs`

Decision: none restored. Reasons:
- `📦️original/🧪️tests/🦀️.rs` (arc-custody): deleted in `fbf4da6a5aa6`, a 2026-11-06 wip commit whose message does not mention it. The declaring file `📦️original/🦀️.rs` (`#[path="🧪️tests/🦀️.rs"] mod tests;`) was not changed in that commit and still declares it. Not clearly deliberate. The last content is available with `git show fbf4da6a5aa6^:<path>`. The owner must decide: restore it, or remove the declaration. Not restored, because restoring is a decision and not a recovery.
- `🫴️receiving/🎟️work/🧪️tests/📥️bank/🦀️.rs` (dsl): deliberately moved in `8fdb3e10b975` (`R100`) to `🧬️schema/🧪️tests/🗄️owned-receiving-pre733/bank.rs`. Its declaring file `🛬️receive/🧪️tests/🦀️.rs` still points at the old path, which is a stale declaration. Not restored.

## (d) Nowhere (no git history, no peer copy)

| Path | Declared by | Kind |
|---|---|---|
| `✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🧊️generation3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/📐️cad-exchange/🔣️.json` | `✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🧊️generation3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/📥️import-document/🧪️tests/🔬️unit/🦀️.rs`<br>`✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🧊️generation3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🧪️tests/🔁️round-trip/🦀️.rs` | test-only (declaring file under 🧪️tests) |
| `✏️s/🔌️plugins/🌊️flow/🗿️artifacts/🌊️flow/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📤️export/🧵️serializers/🗿️artifacts/🧿️semio/🔖️v1/🌊️flow/🦀️.rs` | `✏️s/🔌️plugins/🌊️flow/🗿️artifacts/🌊️flow/🦀️.rs` | compiled source or unverified (declaring file outside tests; cfg gating not checked) |
| `✏️s/🔌️plugins/🌊️flow/🧩️extensions/📐️brep/🧪️tests/����️unit/🔣️cancel-mid-kernel.json` | `✏️s/🔌️plugins/🌊️flow/🧩️extensions/📐️brep/🧪️tests/����️unit/📣️retained-notices.rs` | test-only (declaring file under 🧪️tests) |
| `✏️s/🔌️plugins/🌊️flow/🧩️extensions/📐️brep/🧪️tests/����️unit/🔣️corner-radii.json` | `✏️s/🔌️plugins/🌊️flow/🧩️extensions/📐️brep/🧪️tests/����️unit/📣️retained-notices.rs` | test-only (declaring file under 🧪️tests) |
| `✏️s/🔌️plugins/🌊️flow/🧩️extensions/📐️brep/🧪️tests/����️unit/🔣️one-step-law.json` | `✏️s/🔌️plugins/🌊️flow/🧩️extensions/📐️brep/🧪️tests/����️unit/📣️retained-notices.rs` | test-only (declaring file under 🧪️tests) |
| `✏️s/🔌️plugins/🌊️flow/🧩️extensions/📐️brep/🧪️tests/����️unit/🔣️retained-notices.json` | `✏️s/🔌️plugins/🌊️flow/🧩️extensions/📐️brep/🧪️tests/����️unit/📣️retained-notices.rs` | test-only (declaring file under 🧪️tests) |
| `✏️s/🔌️plugins/🎥️shooting/🗿️artifacts/🎥️shooting/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🧪️tests/🔬️hubs/🦀️.rs` | `✏️s/🔌️plugins/🎥️shooting/🗿️artifacts/🎥️shooting/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🦀️.rs` | compiled source or unverified (declaring file outside tests; cfg gating not checked) |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🗽️obj/🏅️standards/🔖️3.0/🪆️subsets/🧪️tests/🧫️fixtures/🧱️material-library/🔣️.json` | `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🗽️obj/🏅️standards/🔖️3.0/🪆️subsets/📐️geometry/🚪️io/🗃️natural/🧱️mtl/🧪️tests/🔬️unit/🦀️.rs` | test-only (declaring file under 🧪️tests) |
| `✏️s/🔌️plugins/🗒️note/🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🧪️tests/🔬️descriptor-parity/🦀️.rs` | `✏️s/🔌️plugins/🗒️note/🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🦀️.rs` | compiled source or unverified (declaring file outside tests; cfg gating not checked) |
| `✏️s/🔌️plugins/🗒️note/🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🧿️semio-hubs/🧪️tests/🦀️.rs` | `✏️s/🔌️plugins/🗒️note/🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🧿️semio-hubs/🦀️.rs` | compiled source or unverified (declaring file outside tests; cfg gating not checked) |
| `🧰️framework/🔨️modules/🌱️value/🛬️decode/🧳️owned/🧳️original/🧪️tests/own-recovery.json` | `🧰️framework/🔨️modules/🌱️value/🛬️decode/🧳️owned/🧳️original/🧪️tests/🦀️.rs` | test-only (declaring file under 🧪️tests) |
| `🧰️framework/🔨️modules/🎒️pack/🔤️json/📥️decode/🫳️borrowed/📄️string-token/🔣️.json` | `🧰️framework/🔨️modules/🎒️pack/🔤️json/📥️decode/🫳️borrowed/📄️string-token/🦀️.rs` | compiled source or unverified (declaring file outside tests; cfg gating not checked) |
| `🧰️framework/🔨️modules/🖱️ui/🎯️targets/🧊️wgpu/🎟️prepared/📤️staging/🧪️tests/🔣️checkout.tsv` | `🧰️framework/🔨️modules/🖱️ui/🎯️targets/🧊️wgpu/🎟️prepared/📤️staging/🧪️tests/🦀️.rs` | test-only (declaring file under 🧪️tests) |
| `🧰️framework/🔨️modules/🖱️ui/🎯️targets/🧊️wgpu/🎟️prepared/📤️staging/🧪️tests/🔣️raster-upload-handoff.json` | `🧰️framework/🔨️modules/🖱️ui/🎯️targets/🧊️wgpu/🎟️prepared/📤️staging/🧪️tests/🦀️.rs` | test-only (declaring file under 🧪️tests) |
| `🧰️framework/🔨️modules/🖱️ui/🎯️targets/🧊️wgpu/🎟️prepared/📤️staging/🧪️tests/🔣️scratch.tsv` | `🧰️framework/🔨️modules/🖱️ui/🎯️targets/🧊️wgpu/🎟️prepared/📤️staging/🧪️tests/🦀️.rs` | test-only (declaring file under 🧪️tests) |
| `🧰️framework/🔨️modules/🖱️ui/🧪️tests/🔬️targets-wgpu-engine-unit/🎭️scene-host-overlay-body-and-frame-laws/🔣️funded-scene-turn.tsv` | `🧰️framework/🔨️modules/🖱️ui/🧪️tests/🔬️targets-wgpu-engine-unit/🎭️scene-host-overlay-body-and-frame-laws/🦀️.rs` | test-only (declaring file under 🧪️tests) |
| `🧰️framework/🔨️modules/🗣️dsl/🎟️work/🧪️tests/📥️bank/🦀️.rs` | `🧰️framework/🔨️modules/🗣️dsl/🧬️schema/🧪️tests/🗄️owned-receiving-pre733/intrinsic.rs`<br>`🧰️framework/🔨️modules/🗣️dsl/🧬️schema/🧪️tests/🗄️owned-receiving-pre733/work.rs` | test-only (declaring file under 🧪️tests) |
| `🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/🧪️tests/🔬️quick/🧫️fixtures/framework-actions.json` | `🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/🧪️tests/🔬️quick/🦀️.rs` | test-only (declaring file under 🧪️tests) |
| `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🎞️Scenes/🎯️targets/🧊️wgpu/🖌️canvas2d/🔷️shape-fills-and-render/🔣️raster-source-range.tsv` | `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🎞️Scenes/🎯️targets/🧊️wgpu/🖌️canvas2d/🔷️shape-fills-and-render/🦀️.rs` | compiled source or unverified (declaring file outside tests; cfg gating not checked) |
| `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🎞️Scenes/🎯️targets/🧊️wgpu/🖌️canvas2d/🔷️shape-fills-and-render/🔣️raster-texture-reuse.tsv` | `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🎞️Scenes/🎯️targets/🧊️wgpu/🖌️canvas2d/🔷️shape-fills-and-render/🦀️.rs` | compiled source or unverified (declaring file outside tests; cfg gating not checked) |
| `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🎞️Scenes/🎯️targets/🧊️wgpu/🖌️canvas2d/🪣️packet-image-and-blend/🔣️decode-shape.tsv` | `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🎞️Scenes/🎯️targets/🧊️wgpu/🖌️canvas2d/🪣️packet-image-and-blend/🦀️.rs` | compiled source or unverified (declaring file outside tests; cfg gating not checked) |
| `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🎞️Scenes/🧪️tests/🔬️wgpu-canvas2d/🔣️prepared-rasters.json` | `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🎞️Scenes/🧪️tests/🔬️wgpu-canvas2d/🦀️.rs` | test-only (declaring file under 🧪️tests) |
| `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧪️tests/🔬️plugin-runtime-plugin-builder-contract-part-3/🎟️typed-operation-slots/projection-birth.json` | `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧪️tests/🔬️plugin-runtime-plugin-builder-contract-part-3/🎟️typed-operation-slots/🦀️.rs` | test-only (declaring file under 🧪️tests) |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🧼️workspace-cleanup/🛡️protection/🧪️tests/native-backends.json` | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🧼️workspace-cleanup/🧪️tests/🦀️.rs` | test-only (declaring file under 🧪️tests) |

Notes on (d):
- `🧰️framework/🔨️modules/🗣️dsl/🎟️work/🧪️tests/📥️bank/🦀️.rs` is declared by `🗄️owned-receiving-pre733/work.rs` and `intrinsic.rs` with a path that never existed in this layout. These are in a legacy `pre733` folder, which conflicts with the no-legacy rule. The owner should delete or fix that folder; the declaring files were not edited.
- The clipboard module `CAD/✏️editor/🧰️kit/📋️clipboard/🦀️.rs` was absent at the start (declared by `kit/🦀️.rs`, a compiled module). It appeared on disk at 05:08, written by another worker, not by this sweep. It has no git history and no peer copy. Its content is not verified here.
- The flow serializer `🧿️semio/🔖️v1/🌊️flow/🦀️.rs` is a compiled module; its declaring file is the flow crate root. Whether it is gated behind cfg was not checked.

## Not run

- No cargo, test, build or repo run commands (brief rule). Whether the crates compile after these placements is untested.
- The 256-character limit: all 180 placed paths are ≤256 characters (longest 192). 34 exceed 256 UTF-8 bytes because of emoji; the limit in CLAUDE.md is measured in characters.
