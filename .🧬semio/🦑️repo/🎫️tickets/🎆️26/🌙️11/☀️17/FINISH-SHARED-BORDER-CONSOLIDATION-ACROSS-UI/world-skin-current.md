# World3d skin influence binder

Restored the missing mesh-render import as a dedicated binder. The previous renderer implementation in read-only repository history declared four unsigned 16-bit joint indices and four weights per vertex; the current WorldMeshData schema and rig stage use the same contract. The binder validates paired channels, cardinality, indices, finite nonnegative weights and corner addresses before publishing either attribute. It preserves authored weights, shares a typed weight buffer on indexed geometry, and gathers both attributes in expanded corner order. This avoids partial attributes and keeps expanded positions and skin samples aligned.

The focused regression compares attributes to Three.js and exercises indexed/expanded geometry, zero-copy weights, malformed input and no partial writes. The focused non-DOM rig, component-preview and raycast suite passes 56 tests / 4,938 assertions; the jsdom World3d input suite passes 26 tests and the ShellHost utility-scope suite passes 2. A broader sweep surfaced six unrelated failures: five existing rest-pose fixture/text disagreements and one mesh-body material-edit identity expectation. They are outside this binder and were reported to the coordinator. No native build was run.

## Files

- [Skin influence binder](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🎞️rig/🦴️pose/🦵️influences/🟦️.ts)
- [Skin influence tests](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🎞️rig/🦴️pose/🦵️influences/🧪️tests/🟦️.test.ts)
- [Influence vectors](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🎞️rig/🦴️pose/🦵️influences/🧪️tests/influences.json)

The six broader-sweep failures noted above were subsequently resolved; see [world-regressions-current.md](world-regressions-current.md).
