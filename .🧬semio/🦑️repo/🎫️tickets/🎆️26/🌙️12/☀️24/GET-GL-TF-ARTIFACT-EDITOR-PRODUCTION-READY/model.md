# 🧊️ model lane

## Changed (`G/🚪️io`)
- `🎬️scene-assembly/`: `assemble`, bodies, material records, rig lane, findings, `import_package`; tests and fixtures in `🧪️tests/`.
- `🗜️meshopt/`: `EXT_meshopt_compression` decoder (three modes, three filters).
- `🦀️.rs`: bounded accessor and index decode, percent `data:` URIs, matrix column padding, sparse reads without byteStride, one decompression per distinct input with a 512 MiB total bound; `scene_geometry` deleted.
- `📥️import`: chunk alignment and JSON-first enforced. `📤️export`: 4 GiB refused, extra buffers embedded in GLB.
- Mutation payload limit 64 MiB. Facade crate `🧬️schema/📦️packages/🦀️rust` mounts the module (new deps: value, ui-locale, deflate).
- `model/model-fixtures.ts` regenerates `meshopt.json` and `assembly.json` (run: `repo <path>`).

## Verified
- Fixture generator ran: 15 meshopt cases (meshoptimizer 0.22), 8 instances (three.js GLTFLoader).
- New Rust sources parse (`rustc -Zparse-crate-root-only`, before the review fixes only).
- **Rust is not type-checked and no test ran.** `repo cargo ... check -p semio-s-artifact-stdio-gltf-model --lib` waited for disk room for a new lane (about 14 GiB) the whole session.

## Open
- Run the check, then the tests of `scene_assembly` and the export unit tests.
- Editor lane: drop the `scene_geometry` test (see `🧾️requests.md`).
- Review point 7 (export budget): not a double charge; the second charge is the per-chunk scratch string. Unchanged.
- three.js' WASM meshopt decoder differs from meshoptimizer's scalar reference for exponents -127/-128; the fixture follows the scalar reference (2^e · m, as the specification says).
- No Draco decoder: named `unsupported-draco`, kept losslessly.
- Morph tangents stay out (the host recomputes them); `KHR_animation_pointer` channels do not play (Info finding).

## Added after the first report (not type-checked, not run; sources parse)
- Extension textures in material records; `JOINTS_1`/`WEIGHTS_1` reduced to four influences; `rig.variants`; `GltfAnimationPath::Pointer` in enum, schemas, codecs, grammars and SQLite.
