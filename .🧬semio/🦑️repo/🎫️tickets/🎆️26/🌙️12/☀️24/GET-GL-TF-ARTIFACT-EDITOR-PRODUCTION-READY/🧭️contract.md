# 🧭️ glTF editor: shared contract for all lanes

Published target: React playground variant `stdio-gltf`, as a static site in `/Users/ueli/Documents/gltf.semio-tech.com` (the user commits and pushes; no agent runs git there or here).

Short names: `G` = `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧊️gltf/🏅️standards/🔖️2.0/🪆️subsets/♾️any`, `H` = `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost`, `SC` = `🧰️framework/🔨️modules/🖱️ui/🎬️scene`, `ST` = `✏️s/🔌️plugins/🗄️stdio/📇️registry/🧬️contract`.

## Rules

- Read `CLAUDE.md`. No git command that changes anything. No comments inside definitions; docstrings start with an emoji. No path over 256 characters. English and German for every visible text, no default language.
- Other sessions edit this tree. Edit only the files your lane owns. If you need a change elsewhere, write it to `🧾️requests.md` here and message the coordinator.
- Test first. Every feature has a language-neutral fixture (JSON) and one comparison with a third-party library (three.js or `@gltf-transform/core` are already present as test oracles).
- Rust: `repo` commands only (`repo run`, `repo test-file`, the `mcp__repo__*` tools), one build at a time per lane. The build gate is the bottleneck: check only your own crates, never kill a queued run, keep writing while it waits.
- Report what you ran and its real result. "Not compiled" and "not tested" are valid answers; a claim without a run is not.
- Generated output goes to `🗑️generated/<lane>/` here. End with a short `<lane>.md` here: what changed, what was verified, what is open.

## Scene mapping (lanes model, renderer, editor)

| glTF | Scene |
|---|---|
| mesh `m`, primitive `p` | mesh record `mesh-{m}-{p}`, body out of line through `content` |
| image `i` | mesh-lane record `{ "id": "image-{i}", "content": … }`, body `{ "image": { "mime", "base64" } }`; shared by all materials |
| node `n` with a mesh | one instance per primitive, `node-{n}-{p}`, `interactionId: "node-{n}"` |
| node world transform | instance `matrix`: 16 numbers, column-major, already in the Z-up scene frame; it wins over position, rotation and scale and may contain shear |
| light, camera | `lightsJson` and `camerasJson` members of the rig lane |

glTF is right-handed Y-up, the scene Z-up: scene = Rx(+90°) · glTF. The model lane owns `to_scene` and `from_scene`; nobody else converts.

### Mesh body

`positions`, `normals`, `indices`, `uvs`, `colors` keep their meaning. New: any of them may be `{ "f32": "<base64 little-endian>" }`, indices `{ "u32": "<base64>" }`. New members `uvSets` (array of such buffers, sets 1..n), `tangents` (4 components), `joints` (`u32`, 4 per vertex), `weights` (`f32`, 4 per vertex), `morphs` (`[{ "positions", "normals" }]`, deltas), `mode` (`triangles` default, `lines`, `points`).

### Material record

Existing members stay (`baseColor`, `metallic`, `roughness`, `emissive`, `normalScale`, `occlusionStrength`, `alphaMode`, `alphaCutoff`, `doubleSided`, the five texture members, `textureCoordinates`, `textureSamplers`). A texture member names `image-{i}`. New: `textureTransforms` (per texture member `{ offset, rotation, scale }`), `unlit`, `emissiveStrength`, `ior`, `clearcoat`, `clearcoatRoughness`, `transmission`, `thickness`, `attenuationColor`, `attenuationDistance`, `specular`, `specularColor`, `sheenColor`, `sheenRoughness`, `iridescence`, `iridescenceIor`, `anisotropy`, `anisotropyRotation`, `dispersion`.

### Rig lane (new scene lane `rig_json` / `rigJson`)

```json
{
  "nodes": [{ "id": "node-0", "parent": -1, "translation": [0,0,0], "rotation": [0,0,0,1], "scale": [1,1,1], "weights": [] }],
  "frame": [16 numbers: scene from glTF],
  "skins": [{ "joints": [1,2], "inverseBind": { "f32": "" } }],
  "bindings": [{ "instance": "node-0-0", "node": 0, "skin": 0 }],
  "clips": [{ "id": "animation-0", "name": "Walk", "duration": 1.2, "channels": [{ "node": 0, "path": "translation|rotation|scale|weights", "interpolation": "LINEAR|STEP|CUBICSPLINE", "times": { "f32": "" }, "values": { "f32": "" } }] }],
  "lights": [{ "node": 0, "type": "directional|point|spot", "color": [1,1,1], "intensity": 1, "range": null, "innerConeAngle": 0, "outerConeAngle": 0.785 }],
  "cameras": [{ "node": 0, "id": "camera-0", "name": "", "type": "perspective|orthographic", "yfov": 0.7, "aspectRatio": null, "znear": 0.1, "zfar": null, "xmag": 1, "ymag": 1 }]
}
```

The host samples clips itself, at display rate, without a round trip to the component. It shows a transport bar (clip, play and pause, scrub, speed, loop) only when `clips` is not empty. Playback never edits the document. The wgpu target ignores the lane and shows the rest pose.

### View options (`environmentJson`)

New members: `lighting` (`studio`, `outdoor`, `neutral`, `scene` = only the lights of the file), `exposure`, `toneMapping` (`none`, `aces`, `agx`, `neutral`), `shading` (`material`, `clay`, `normals`, `uv`, `wireframe`, `overlay` = wireframe over material), `backgroundBlur` unused. Image-based light is generated in the host; nothing is downloaded.

## Rust interface of the model lane

In `semio-s-artifact-stdio-gltf-model`, module `standards::v2_0::subsets::any::io::scene_assembly`:

```rust
pub struct GltfAssembly { pub meshes: Vec<GltfRenderMesh>, pub images: Vec<GltfRenderImage>, pub instances: Vec<GltfRenderInstance>, pub rig: GltfRig, pub bounds: Option<([f64; 3], [f64; 3])>, pub statistics: GltfStatistics, pub findings: Vec<GltfFinding> }
pub fn assemble(snapshot: &GltfSnapshot, scene: Option<usize>) -> GltfAssembly;
pub fn mesh_body_json(snapshot: &GltfSnapshot, mesh: usize, primitive: usize) -> Option<String>;
pub fn image_body_json(snapshot: &GltfSnapshot, image: usize) -> Option<String>;
pub fn rig_json(rig: &GltfRig) -> String;
pub fn to_scene(matrix: [f64; 16]) -> [f64; 16];
pub fn from_scene(matrix: [f64; 16]) -> [f64; 16];
pub fn local_from_world(snapshot: &GltfSnapshot, node: usize, world: [f64; 16]) -> Result<GltfTransform, GltfFinding>;
```

`GltfStatistics`: nodes, meshes, primitives, triangles, vertices, materials, textures, images, animations, skins, bytes. `GltfFinding { severity: Error | Warning | Info, code: &'static str, pointer: String, message: LocalizedLabel }`. `assemble` never decodes vertex data (bounds come from accessor min/max, else one decode), visits every node at most once per path, reports cycles, and never panics or allocates from an unchecked count.

## New mutations (mutation lane)

One kind per intent, each with inverse, schema, fixture and edit rule, following the neighbours in `G/🧬️schema/🧬️mutations`:

`ChangeMaterialName`, `ChangeMaterialBaseColor`, `ChangeMaterialMetallicRoughness`, `ChangeMaterialEmissive`, `ChangeMaterialAlphaCutoff`, `ChangeMaterialTexture { material, slot, binding: Option<TextureInfo> }`, `ChangeMaterialNormalScale`, `ChangeMaterialOcclusionStrength`, `ChangeMaterialExtensions`, `ChangeTexture { texture, name, source, sampler }`, `ChangeSampler`, `ChangeImage` (name, mime, uri or bufferView), `ChangeCamera` (name and projection), `ChangeAnimationName`, `ChangeAnimationChannel`, `ChangeAnimationSampler`, `ChangeSkin` (name, joints, skeleton, inverse bind accessor), `ChangeAccessorName`, `ChangeBufferViewName`, `AppendBufferBytes` (new embedded data such as an image or keyframes, plus its bufferView).

Composite user actions (duplicate node, delete with subtree, replace image, add primitive shape, import into scene) are lists of these mutations in one undo step.

## Editor surface

- Windows: **Viewport** (main), **Outliner** (scenes, nodes; rename, hide, drag to reparent, search), **Inspector** (typed fields for the selection: node transform, mesh, material with colour, sliders and texture thumbnails, texture, camera, light, animation, asset), **Findings and statistics**, and the existing **Source** window.
- Viewport: click, box and multi selection, hover, move, rotate and scale gizmo on nodes, frame selection, view presets, camera list, view options above, grid and axes, context menu.
- Commands with shortcuts: `F` frame, `G` `R` `S` gizmo, `Delete`, `Ctrl/Cmd+D` duplicate, `H` hide, `Alt+H` show all, `Ctrl/Cmd+G` group, `Space` play and pause (host), `1` `3` `7` views.
- Files: open and drop `.glb`, `.gltf`, a `.gltf` with its `.bin` and images, and `.zip` of these; save `.glb` and `.gltf` (embedded); export picture (`.png`).
- Unsupported required extensions are named in Findings; the document still opens and saves without loss.
- Camera, view options, hidden nodes and panel state are configuration, never document history.
- Examples: box, textured material ball, animated figure (skin), morph, lights and cameras, and the existing metabolism model.

## Targets

First picture of a 10 MB file under 2 s after the bytes arrive; orbit at 60 pictures per second with 1 million triangles; a transform or material edit visible within 100 ms and resending no geometry; no crash on any malformed file.
