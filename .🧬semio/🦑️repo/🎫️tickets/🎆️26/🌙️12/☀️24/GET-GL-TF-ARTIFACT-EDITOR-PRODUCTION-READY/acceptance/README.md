# 🧪 Acceptance material for the glTF editor walk

Everything here is generated, deterministic and offline. Generated files go to `../🗑️generated/acceptance/`, which stays out of version control.

## Commands

Run from the repository root `/Users/ueli/Documents/semio`. `T` is the ticket folder `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️24/GET-GL-TF-ARTIFACT-EDITOR-PRODUCTION-READY`. Each heavy script runs through `repo capacity run --memory=1024`, which keeps it under 1 GB and queues it until memory is free.

```sh
# 1. Generate all files and their expected-facts JSON (detached, log in generated folder)
nohup repo capacity run --memory=1024 -- repo tools exec --light bun -- "$PWD/T/acceptance/generate.ts" > "$PWD/T/🗑️generated/acceptance/run.log" 2>&1 &

# 2. Check one saved file against its expected facts (glTF validator, three.js, @gltf-transform/core)
repo capacity run --memory=1024 -- repo tools exec --light bun -- "$PWD/T/acceptance/check-saved.ts" "$PWD/T/🗑️generated/acceptance/textured-10mb.glb"
repo capacity run --memory=1024 -- repo tools exec --light bun -- "$PWD/T/acceptance/check-saved.ts" "$PWD/T/🗑️generated/acceptance/external.zip"

# 3. Reference picture (three.js, fixed camera, neutral light)
#    Serve the repository root with any static server, then open:
#    http://localhost:8765/T/acceptance/reference.html?file=../../🗑️generated/acceptance/textured-10mb.glb
python3 -m http.server 8765
```

`check-saved.ts` takes the saved file and, optionally, its expected JSON (default: the file name with `.expected.json`). It exits 0 only when every check passes. For a `.zip` it extracts into `🗑️generated/acceptance/check/` first.

## Files and the walk rows they serve

Facts are in `<name>.expected.json` next to each file.

| File (in `🗑️generated/acceptance/`) | Content | Rows of `✅️acceptance.md` |
|---|---|---|
| `triangles-1m.glb` | 1,000,000 triangles (500 × 1000 grid), one mesh | 4, 9 (import), 11, 16 |
| `nodes-10k.glb` | 10,000 nodes: 100 chains of depth 100, one shared mesh | 5, 7, 16 |
| `textured-10mb.glb` | six spheres, 2048 px PNG and JPEG textures, clip `Spin` | 3, 6, 8, 10, 11, 12, 16, 17, 18 |
| `textured-webp.glb` | the same six spheres, WebP textures (`EXT_texture_webp`) | 2, 8, 13 |
| `textured-draco.glb` | the same model, Draco (`KHR_draco_mesh_compression`) | 3, 16 (picture compare with `textured-10mb.glb`) |
| `textured-meshopt.glb` | the same model, meshopt (`EXT_meshopt_compression`) | 3, 16 (picture compare) |
| `textured-quantized.glb` | the same model, quantized (`KHR_mesh_quantization`) | 3, 16 (picture compare) |
| `external/scene.gltf` + `scene.bin` + `images/` | the textured model as unpacked `.gltf` | 3 (by dialog and drop of the folder) |
| `external.zip` | the same folder as `.zip` | 3 (by dialog and drop) |
| `unknown-required-extension.glb` | `EXT_acme_unknown` in `extensionsRequired` | 15, Findings window |
| `materials-variants.glb` | three boxes, `KHR_materials_variants` (Red, Green, Blue) | 5, 19 |
| `two-scenes.glb` | two scenes, default scene 0 | 7, 3 (statistics) |
| `no-materials-normals-names.glb` | no materials, normals, UVs or names | 8 (add material), 9 |
| `empty-scene.glb` | one empty scene | 9 (add shape into an empty scene), 1 (hint) |

Examples for rows 1, 2, 10, 11 and 20 are the existing examples in `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧊️gltf/🏅️standards/🔖️2.0/🪆️subsets/♾️any/📚️examples/`: `⚪️material-balls`, `🦴️figure-skin` (row 10 skin), `🫧️morph-weight` (row 10 morph), `💡️lights-cameras`, `🛋️furnished-room`, `🌱️metabolism`. Each one's `🖼️assets/🧊️<id>.glb` has an `.expected.json` beside it. Malformed files for row 15 are in `T/fixtures/malformed/`.

Rows 13 and 14: save from the editor, then run `check-saved.ts` on the saved `.glb` and `.gltf`, and compare the picture with `reference.html` and the editor's export.

Row 17 (reload, second tab, offline) and row 20 use the files named above; no extra file is needed.

## Validation rules and measured results

Measured by the last generator run (`failures 0`, peak RSS 714 MB):

- glTF validator (`gltf-validator`, 2.0.0-dev): 0 errors for every file except `empty-scene.glb` (1 error, `EMPTY_ENTITY`, a scene without nodes). `unknown-required-extension.glb` reports only info-level `UNSUPPORTED_EXTENSION`, not an error. Draco and meshopt files report info-level `UNSUPPORTED_EXTENSION` as well. The expected JSON records every message with its severity.
- @gltf-transform/core 4.5.1: reads all files. `unknown-required-extension.glb` is rejected with `Missing required extension, "EXT_acme_unknown"` on purpose; the expected JSON marks it `rejectedByGltfTransform: true`.
- three.js (`GLTFLoader` in Bun, with an ImageBitmap shim that reads image sizes from PNG, JPEG and WebP headers): textures are checked by size only, no picture is rendered here. Meshopt is decoded with the `meshoptimizer` decoder. Draco is not loaded by three.js under Bun (its `DRACOLoader` needs Web Workers and decoder URLs); `textured-draco.glb` has `threeSkipped` set in its JSON and the browser page covers it.
- Facts that both libraries compute agree within 1e-5 for every file where both load. Triangle counts are taken from glTF accessor counts; bounds use decoded positions (normalized accessors are decoded).
- `textured-10mb.glb` measures 11.75 MB (6 spheres, 3 flat or noisy 2048 px PNG, 3 2048 px JPEG, one clip `Spin`). `triangles-1m.glb` is 28.0 MB with exactly 1,000,000 triangles.
- A three.js default material on a primitive without a material counts as no material in the glTF facts.
- `bounds` is the world-space box of the default scene, computed from decoded positions.
