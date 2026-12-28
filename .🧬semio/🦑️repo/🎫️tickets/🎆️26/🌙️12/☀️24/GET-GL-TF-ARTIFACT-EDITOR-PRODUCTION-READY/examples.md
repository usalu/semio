# 🧊 EXAMPLES lane: summary

## Changed

- `examples/generate.ts`: deterministic generator for five `.glb` models (procedural PNG textures, no downloads). It writes each accepted model, its `🧊️<id>.expected.json`, and the folder's `🦀️.rs`, `🟦️.ts` and `🧪️tests/🔬️unit/🦀️.rs` under `G/📚️examples/`.
  - `⚪️material-balls` (8 spheres: metal, rough, clearcoat, emissive, alpha mask, alpha blend, texture transform, normal map), 78 KB.
  - `🦴️figure-skin` (skinned figure, 11 joints, clips Walk and Wave), 26 KB.
  - `🫧️morph-weight` (2 morph targets, clip Breathe animating `weights`), 80 KB.
  - `💡️lights-cameras` (directional, point and spot lights; perspective and orthographic cameras), 54 KB.
  - `🛋️furnished-room` (38-node hierarchy: room, structure, furniture, table, chairs, sofa, lamp), 51 KB.
- `examples/malformed.ts`: writes `fixtures/malformed/` (33 defect files plus `defects.json` with defect, description and reference results).
- `🧾️requests.md`: the exact lines the EDITOR lane must add to the crate root `examples` module and to `examples()` and `gltf_any_editor_example_snapshot`. Nothing outside the examples folders was edited.

## Verified

- `repo tools exec --light bun -- …/examples/generate.ts`: exit 0. Each model read by gltf-transform 4.5.1, three.js 0.182 GLTFLoader (with a PNG-size `createImageBitmap` shim) and gltf-validator: 0 errors, 0 warnings, facts equal to `expected.json`. Log: `🗑️generated/examples/validation.txt`.
- `repo tools exec --light bun -- …/examples/malformed.ts`: exit 0, 33 files written. gltf-transform rejects 19 of them and accepts 14 (for example node cycles, out-of-range mesh and accessor indices, negative offsets, corrupt PNG payloads). The MODEL lane must reject all 33.

## Not verified

- No Rust compile or test run: the examples' `🦀️.rs` files are written but the build gate belongs to the EDITOR lane.
- Open question in `🧾️requests.md` §3: whether `ExampleSource::deferred` with the `.glb` suffix and raw bytes is the right body for the picker.
