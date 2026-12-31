# glTF scene assembly and rig offsets

Fixed the five compiler errors in the Puzzle log: removed a Rust 2024 let-chain, exposed the image reader used by the editor, implemented overflow-safe declared buffer bounds, and declared the serialized camelCase rig instance-offset record and field. World3d now validates per-instance offsets, refuses ambiguous/malformed entries, and composes each valid local offset after the animated node world transform.

An isolated rustc test of the actual buffer-range function passes, including exact boundary, missing buffer and arithmetic overflow; the actual scene source parses under Rust 2021. The lane and stage suites pass 31 tests, followed by 21 stage tests including a Three.js matrix comparison for animated local offset. Native scene assembly typecheck and the added Rust serialization/range tests remain unverified while the WGPU build owns the warm lane.

## Files

- [🎬️scene-assembly/🦀️.rs](../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧊️gltf/🏅️standards/🔖️2.0/🪆️subsets/♾️any/🚪️io/🎬️scene-assembly/🦀️.rs)
- [🧱️types/🦀️.rs](../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧊️gltf/🏅️standards/🔖️2.0/🪆️subsets/♾️any/🚪️io/🎬️scene-assembly/🧱️types/🦀️.rs)
- [🧵️body/🦀️.rs](../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧊️gltf/🏅️standards/🔖️2.0/🪆️subsets/♾️any/🚪️io/🎬️scene-assembly/🧵️body/🦀️.rs)
- [🔬️unit/private.rs](../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧊️gltf/🏅️standards/🔖️2.0/🪆️subsets/♾️any/🚪️io/🎬️scene-assembly/🧪️tests/🔬️unit/private.rs)
- [🧬️lane/🟦️.ts](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🎞️rig/🧬️lane/🟦️.ts)
- [🎭️stage/🟦️.ts](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🎞️rig/🎭️stage/🟦️.ts)
- [🎭️stage/🟦️.test.ts](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🎞️rig/🧪️tests/🎭️stage/🟦️.test.ts)
