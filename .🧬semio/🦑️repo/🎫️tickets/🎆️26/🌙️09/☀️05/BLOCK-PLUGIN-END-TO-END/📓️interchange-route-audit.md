# Block interchange route audit

## Native mesh import

Block 3D and 5D `open-import-snapshot` use the shared `open_effect` in `🧱️block/🔨️modules/🔀️exchange/🦀️.rs`, accepting `.json`, `.zip`, `.txt`, `.glb`, `.gltf`, `.obj`, `.stl`, `.ply`, reading a data URL with a 4 MiB raw-file limit. `opened` classifies OBJ/STL/PLY by extension; `import_emit` adds a representation via `part_representation` and the normal create-representation mutation. GLB/self-contained glTF uses `import_part`; OBJ/STL/PLY uses Puzzle assembly `import_mesh_part`, converting to GLB, with STL/PLY Z-up to glTF Y-up. The resulting URL must fit 1,000,000 bytes. JSON/text/ZIP load the whole document. Export chooses the first nonempty mesh URL. Large byte references are not accepted by this path; see `📦️mesh-reference-audit.md`.

The retained 3D/5D file command jobs pass `input.context.view_state.locale` into `import_answer`; English and German failures produce notices. The old synchronous `handle` fallback passes an empty locale and produces no notice. Without a real dispatch trace, do not claim the browser always follows either path; test both invalid data and locale presence.

## Puzzle catalog media

Block 3D `catalog:out` emits `kit.catalog` with `objectKinds`, `vortexKinds`, `cableKinds`, `attractionKinds` and `kindCompatibility`; Puzzle 3D `kit:in` upserts these into its typed catalogs. Block 5D `catalog:out` emits the same media label with a different vocabulary, for example:

```json
{"schema":"manifest","parts":[{"id":"p","name":"Part","label":"P","meshUrl":"/mesh/🧊️capsule_J.glb","grips":[]}],"grips":[],"fasteners":[],"ropes":[],"kindCompatibility":[]}
```

Puzzle 5D retained `kit:in`, in `🧩️puzzle/🗿️artifacts/🖐️5d/.../✏️editor/🖌️session/📥️snapshot-import/🦀️.rs`, accepts only the 3D vocabulary and refuses the above because `parts`, `grips`, `fasteners` and `ropes` are unknown. A shape it does accept is:

```json
{"schema":"manifest","objectKinds":[{"id":"p","name":"Part","label":"P","meshUrl":"/mesh/🧊️capsule_J.glb","vortices":[{"id":"v","vortexKind":"g","position":[0,0,0],"direction":[0,0,1],"radius":1}]}],"vortexKinds":[{"id":"g","name":"Grip","label":"G","color":"#fff","defaultCableKind":""}],"cableKinds":[],"attractionKinds":[],"kindCompatibility":[]}
```

The consumer maps each object to one part, its single mesh URL to one representation, each vortex to a generated 5D grip (`g0`, `g1`, ...), and each vortex kind to a grip kind. Nonempty cable/attraction kinds are refused; compatibility rows are merged. This 3D projection has no representation for Block 5D grip 2D angle/radius, multiple representations or native 5D fastener/rope catalogs. A bilateral schema and tests must specify their loss or preservation and which variant `kit.catalog` denotes. A 5D-only emitter change is not a complete fix. No Puzzle source was edited.

A separate mesh-selection edge is recorded in `🧪️puzzle-5d-mesh.json`: the current 5D exporter chooses the first row even if its mesh is null; the source-anchored independent model `🧪️puzzle-5d-mesh.mjs` returns red (`20261227T041820422Z-45346-c2x8v2`). This model is not a Rust execution test. Its provisional source change was withdrawn because the consumer rejects the whole 5D-shaped fragment.

## Browser smoke inputs

Use the actual Block 5D Nakagin example fixture with `/mesh/🧊️capsule_J.glb`; verify mesh network response and visible geometry in World, then add `🧪️smoke-triangle.obj` through the picker, see the new representation and save/reopen it. Try `🧪️smoke-invalid.obj` with an English or German locale and confirm the visible refusal and unchanged representation count. For Puzzle transfer, exercise Block `catalog:out` → Puzzle `kit:in` with the explicit 5D payload above and record the current typed rejection; do not treat a catalog preview alone as a successful transfer. Also smoke a 3D catalog where the import media is actually available. These are instructions, not observed browser results.

The scoped offline Block lock update was subsequently completed by the coordinator in `20261227T031858642Z-69834-cocrsh`; the optional BRep and catalog Rust tests remain unrun.
