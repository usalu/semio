# 🧊️ glTF text reader of the mutations: every aggregate kind

G = `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧊️gltf/🏅️standards/🔖️2.0/🪆️subsets/♾️any`

## Stage `~/.local/share/semio/gltf-reader-knows-every-mutation-stage`

After `gltf-provenance-is-required`; 28 files, no deletions.

- 21 leaf readers under `G/🚪️io/📝️text/🧬️mutations/<domain>/<operation>/🟦️.ts` (same folder names as the schema tree).
- `G/🚪️io/📝️text/🧬️mutations/🟦️.ts`: 21 imports and table rows. Started from the first stage's text; its base is the sum of the first stage's file, not live's.
- `G/🚪️io/📝️text/📸️snapshot/🔣️json/🟦️.ts`: new `gltfWireNumberWithin(minimum, maximum)`.
- 5 files of the case `G/🧪️tests/🧫️fixtures/🧬️mutations/📃️document/🗜️omitted-glb/🔬️t071/` (before `false`, after `true`, `sourceForm` `glb`, diff `{"omittedOpaqueGlbChunks": true}`, outcome `applied`).

Joint stage for testing only: `gltf-reader-joint-CHECK-ONLY-stage` (32 files, never land).
All five bases of the first stage still matched live when the stage was laid.

## Results

Direct runs with bun 1.3.14 on a copy in the session scratch folder, both stages laid over it:

- corpus test: 658 pass, 0 fail;
- sqlite snapshot test and `opaque-provenance.test.ts`: 15 pass, 0 fail;
- throwaway probe (not part of the stage): 2790 changed payloads over the 22 kinds, readers and Ajv admit and refuse the same ones, 0 differences;
- folder emoji check: no new or parent folder shares its first emoji with a sibling (simple first-code-point comparison, not the repo's own statute function).

Sealed run: no result yet. The coordinator ended the first run (16:23), and the second was ended at its request; neither had run a test. The coordinator queued the same three files through `light-keeper.py` as `gltf-reader-joint-CHECK-ONLY-stage-80770a4c-1798730631861` (state at hand-over: waits, 0 tries) and reads the result. The joint stage's files equal those of the two stages.

## Where schema, Rust and TypeScript differ

The text readers follow the JSON schema.

1. Bounds. The schema bounds `alphaCutoff` (>= 0), occlusion strength, base colour, emissive, metallic and roughness (0..1), sampler filter and wrap codes (enumerations), skin `joints` (at least one). The new text readers refuse outside values. The parsers in `G/🧬️schema/🧬️mutations/.../🟦️.ts` check none of these.
2. Rust decoding checks none of these bounds either. The `plan` functions read check only finiteness for the factors, and nothing for the sampler codes or an empty joint list.
3. Unknown fields. Schema and TypeScript refuse them. The Rust payload types of these kinds declare no `deny_unknown_fields`, so by reading the derive Rust admits them.
4. `restoring`: optional in schema and TypeScript; Rust defaults it to `false` and omits `false`. No conflict.

## Read or inferred, not run

- Rust is read only. The case's outcome rests on `🗜️omitted-glb/🦀️.rs` (`plan` yields `omitted_opaque_glb_chunks: Some(true)`, refuses an unchanged value) and on `GltfDiff` skipping `None` fields.
- No Rust, no type check (`tsc`) and no whole-repo test was run.

## Open

- No Rust law reads the new case `🔬️t071` (the leaf has only an in-file unit test).
- Whether the schema-side TypeScript parsers and Rust should enforce the bounds too.
- The bounds of the readers that existed before were not audited.
