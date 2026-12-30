# Mesh fidelity triage

The existing browser model-format proof exercises geometry and malformed input, but its last documented receipt is an older uninstrumented release and does not establish current mounted release parity. Native raw-picker admission, save/reopen, and mounted progress remain separate release proof obligations; do not infer their current state from older audit notes.

## Reproduced OBJ texture-coordinate loss

The current browser normalizer in `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🧊️model-file/🔄️conversion/🟦️.ts` reads positions and normals but ignores OBJ `vt` and texture indices. Its GLB writer emits positions and normals but no texture-coordinate attribute. The neutral `🧫️obj-uv.json` and focused `🧪️obj-uv-gap.ts` establish that Three.js retains all three supplied UVs while the actual converter omits `TEXCOORD_0`. Run `20261229T182111865Z-8243-4h87vg` passed the comparison. The same script was then changed to assert the intended UV attribute and passed after the fix.

The same writer assigns a constant gray material and does not consume OBJ MTL texture definitions. PLY vertex colors are also not represented by its scene writer. These are source observations, not mounted visual tests. Preserving OBJ UVs alone would not restore a textured appearance without material and image handling. A full fix should preserve per-corner indexing and seams, validate malformed positive and negative indices, update the shared language-neutral fixture and both implementations that claim byte parity, and compare the resulting GLB with Three.js. The current bounded fix preserves UVs, per-corner seams and end-relative indices in both converters, supplies [0,0] for omitted UVs, and rejects invalid texture indices. It does not implement MTL or images.


## Verification

The shared neutral fixture now contains a UV seam with negative indices, a partial-UV triangle and four invalid-index refusals. The production TS test compares expanded UVs against Three.js. Ticket script `🧪️obj-uv-parity.ts` independently checked Three.js, seams, partial UV defaults, refusals and legacy fixture output (`20261229T182833026Z-33293-402xes`). The ticket Rust script `🐍️verify-obj-uv-rust.py` compiles the live Shooting interchange source against explicitly printed cached framework rlib/rmeta dependencies, with only the surrounding snapshot container stubbed; its executable compared actual Rust GLB JSON and binary to all seven shared OBJ cases and checked the four refusal lines (`20261229T182836379Z-33457-k2vksh`). This is not a full native editor or mounted release test. A full Vitest invocation was interrupted after stalling under release load; no broad build was started.


## Opt-in mounted seam probe

`🧪️mesh-picker-smoke.ts` retains its default five-format scenario. With `SEMIO_MESH_PICK_VARIANT=obj-uv` and OBJ format, it reads the existing shared neutral fixture directly, supplies its bytes to the actual picker in both Block3D and Block5D, and checks the emitted GLB's indexed positions and `TEXCOORD_0` values against the fixture, including the seam. It also retains the existing malformed-file and scene-membership checks. The strict release verifier does not invoke this variant yet.

Self-checks pass both with and without the option (`20261229T183022912Z-38536-14dsa0`, `20261229T183029672Z-38827-tvj7io`). They exercise the positive fixture and reject both a missing UV attribute and changed UV bytes. This is a harness self-test only; no mounted candidate has been measured by this variant yet.


The mounted UV probe now compares triangle-corner positions and UVs, accepting non-indexed geometry and unsigned 8-, 16- or 32-bit indices. Self-check `20261229T184554410Z-32030-aa95qx` exercises all forms, plus missing and corrupt UV rejection. The earlier mounted D result failed the now-removed five-vertex restriction; its semantic outcome is unproven until rerun.


The corrected UV semantic probe passed the actual picker in both Block3D and Block5D on installed D, including unchanged scene after malformed refusal (`20261229T184627696Z-39957-3jp61y`, receipt `44f51827c0fa402ede5baa99e4e4b5fbbfe20c8a4ff7be0e6afd4b970f2e3b1d`). D already preserves this seam semantically; its expanded vertices are legal.
