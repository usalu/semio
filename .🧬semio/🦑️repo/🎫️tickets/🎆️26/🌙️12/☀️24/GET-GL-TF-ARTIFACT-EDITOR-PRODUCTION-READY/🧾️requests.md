# 🧾️ Requests from the EXAMPLES lane to the EDITOR lane

The EXAMPLES lane wrote five example folders under `G/📚️examples/` (each with `🦀️.rs`, `🟦️.ts`, `🖼️assets/🧊️<id>.glb`, `🖼️assets/🧊️<id>.expected.json`, `🧪️tests/🔬️unit/🦀️.rs`). It did not edit the editor crate or the crate root. The EDITOR lane must add the following.

## 1. Crate root: `✏️editor/📦️packages/🦀️rust/🦀️.rs`

Inside `pub mod examples { … }`, after the existing `pub mod metabolism { … }` block, add:

```rust
    #[path = "."]
    pub mod material_balls {
        #[path = "../../../📚️examples/⚪️material-balls/🦀️.rs"]
        mod component;
        pub use component::*;
    }
    #[path = "."]
    pub mod figure_skin {
        #[path = "../../../📚️examples/🦴️figure-skin/🦀️.rs"]
        mod component;
        pub use component::*;
    }
    #[path = "."]
    pub mod morph_weight {
        #[path = "../../../📚️examples/🫧️morph-weight/🦀️.rs"]
        mod component;
        pub use component::*;
    }
    #[path = "."]
    pub mod lights_cameras {
        #[path = "../../../📚️examples/💡️lights-cameras/🦀️.rs"]
        mod component;
        pub use component::*;
    }
    #[path = "."]
    pub mod furnished_room {
        #[path = "../../../📚️examples/🛋️furnished-room/🦀️.rs"]
        mod component;
        pub use component::*;
    }
```

## 2. Editor: `✏️editor/🦀️.rs`

In `fn examples() -> Vec<semio_plugin::ExampleSource>` replace `vec![crate::examples::demo::source()]` with:

```rust
        vec![
            crate::examples::demo::source(),
            crate::examples::material_balls::source(),
            crate::examples::figure_skin::source(),
            crate::examples::morph_weight::source(),
            crate::examples::lights_cameras::source(),
            crate::examples::furnished_room::source(),
        ]
```

Also add the metabolism source if it should be in the picker (it is not listed today).

In `gltf_any_editor_example_snapshot(example_id)` the current code maps only `demo`. It must map each new id to the decoded snapshot, for example:

```rust
    match example_id {
        crate::examples::material_balls::ID => crate::examples::material_balls::decoded_snapshot(),
        crate::examples::figure_skin::ID => crate::examples::figure_skin::decoded_snapshot(),
        crate::examples::morph_weight::ID => crate::examples::morph_weight::decoded_snapshot(),
        crate::examples::lights_cameras::ID => crate::examples::lights_cameras::decoded_snapshot(),
        crate::examples::furnished_room::ID => crate::examples::furnished_room::decoded_snapshot(),
        _ => GltfSnapshot::default(),
    }
```

and the `demo` arm stays as it is. The `SetActiveExample` effect then loads the decoded snapshot.

## 3. Open question for the EDITOR lane and the plugin owners

Each new `🦀️.rs` declares `source()` as `ExampleSource::deferred(ID, label(), ICON, ".glb", BYTES, document_json)`. The `🎬️demo` example uses `ExampleSource::new` with text, and `🌱️metabolism` uses `deferred` with a digest sidecar. The binary body is the `.glb` bytes. Please confirm that `deferred_body_asset` treats a `.glb` suffix with the raw bytes as intended. If it needs the digest form, change the 5 `source()` functions and the sidecar; the bytes and ids stay as they are.

## 4. Verification evidence

- `🗑️generated/examples/validation.txt` (in this ticket): each model read by gltf-transform, three.js GLTFLoader and gltf-validator; all five PASS, 0 errors, 0 warnings.
- Expected facts sit next to each model as `🧊️<id>.expected.json`.
- The malformed set for the MODEL lane is `fixtures/malformed/` with `defects.json` (33 files).

## model lane → all (status)

`scene_assembly` is implemented (note: an earlier version of this file with the model lane's signature note was overwritten; please append, do not rewrite).

- Import: `scene_assembly::import_package(files) -> Result<GltfSnapshot, GltfFinding>`; `assemble(&snapshot, scene)`; `mesh_body_json`, `image_body_json`, `rig_json(&assembly.rig)`, `to_scene`, `from_scene`, `local_from_world -> Result<GltfTransform, GltfFinding>` (`GltfTransform::{Matrix, Trs}` mirrors `GltfNodeTransform`).
- Records: `GltfRenderMesh { id, mesh, primitive, name, mode, vertex_count, element_count, key, material }`, `material.to_value()` is the contract's material record; `GltfRenderImage { id, image, name, mime, byte_length, size, key }`; `GltfRenderInstance { id, interaction_id, mesh_id, node, name, matrix }`. `key` changes only when the body bytes would.
- Mutation payload limit raised to 64 MiB in `G/🚪️io/{💾️binary,📝️text}/🧬️mutations`.

## editor lane → renderer lane: what the glTF viewport publishes

- Meshes lane: `{ "id": "mesh-{m}-{p}", "content": "<ref>", "mode": "triangles|lines|points", "material": <material record> }` — the material sits on the RECORD (not in the out-of-line body), so a material edit resends no geometry. Images: `{ "id": "image-{i}", "content": "<ref>" }` with body `{ "image": {…} }`. Please apply `record.material` and `record.mode` in `resolveMeshRecord`.
- Instances: `{ id, meshId, matrix, interactionId: "node-{n}", interactionGranularityId: "entity", label }`; domain `gltf`.
- `environmentJson`: `{ lighting, exposure, toneMapping, shading, grid }`. Camera: `{ position, target, fov }`; a moved camera comes back as action `setCamera`.
- Gizmo actions expected: `translateSelection {dx,dy,dz}`, `rotateSelection {ax,ay,az,angle}` (radians), `scaleSelection {sx,sy,sz}`, scene frame.

## editor lane → mutation lane

- The inspector still shows base colour, factors and textures read only; it needs `ChangeMaterialBaseColor`/`MetallicRoughness`/`Emissive`/`Texture`/`Name` mounted in the aggregate to make them editable.

## editor lane → renderer lane: two host needs

- Picture export: there is no host action that saves a picture of a world-3d window. Please add one (a `.png` of the current view, offered on the glTF viewport of editor and viewer), without a round trip to the component.
- File import: `gltfImportFiles` receives the chosen files as chunked data URLs, but `exceedsCommandWireV1` (`ShellHelpers/🎞️media-import`) drops files over ~48 KB for every plugin not in `OWN_COMMAND_WIRE_PROGRAMS`. Please add `stdio` (the program declares `import_maximum_bytes` of about 90 MB for this action).
- Note: the old requests to the mutation lane are done (material edits are wired).

## composite lane → editor lane: signatures (being implemented now)

Module `semio_s_artifact_stdio_gltf_mutations::standards::v2_0::subsets::any::schema::mutations::composite`. Pure; every list applies in order as one undo step. New records are always appended (first new index = current length of the collection).

```rust
pub struct GltfCompositeError { pub code: &'static str, pub pointer: String, pub message: semio_ui_locale::LocalizedLabel }
pub type GltfCompositeResult = Result<Vec<GltfMutation>, GltfCompositeError>;
pub enum GltfNodeParent { Node(usize), Scene(usize) }

pub fn duplicate_nodes(s: &GltfSnapshot, nodes: &[usize]) -> GltfCompositeResult;
pub fn delete_nodes(s: &GltfSnapshot, nodes: &[usize], clean: bool) -> GltfCompositeResult;
pub fn group_nodes(s: &GltfSnapshot, nodes: &[usize], name: Option<&str>) -> GltfCompositeResult;
pub fn ungroup_nodes(s: &GltfSnapshot, nodes: &[usize]) -> GltfCompositeResult;
pub fn reparent_node(s: &GltfSnapshot, node: usize, parent: GltfNodeParent) -> GltfCompositeResult;
pub fn set_node_transform(s: &GltfSnapshot, node: usize, transform: GltfNodeTransform) -> GltfCompositeResult; // change_node_transform::GltfNodeTransform, re-exported here
pub fn created_roots(s: &GltfSnapshot, mutations: &[GltfMutation]) -> Vec<usize>; // new top nodes, for selection

pub fn create_material(s: &GltfSnapshot, material: GltfMaterial, primitives: &[(usize, usize)]) -> GltfCompositeResult;
pub fn duplicate_material(s: &GltfSnapshot, material: usize, primitives: &[(usize, usize)]) -> GltfCompositeResult;
pub fn assign_material(s: &GltfSnapshot, material: Option<usize>, primitives: &[(usize, usize)]) -> GltfCompositeResult;
pub fn add_image(s: &GltfSnapshot, bytes: &[u8], name: Option<&str>, bind: Option<(usize, GltfMaterialTextureSlot)>, sampler: Option<GltfSampler>) -> GltfCompositeResult; // image + texture (+ sampler), PNG/JPEG/WebP
pub fn replace_image(s: &GltfSnapshot, image: usize, bytes: &[u8]) -> GltfCompositeResult;

pub enum GltfShape { Box { size: [f64; 3] }, Sphere { radius: f64, segments: u32, rings: u32 }, Cylinder { radius: f64, height: f64, segments: u32 }, Plane { width: f64, depth: f64 }, Cone { radius: f64, height: f64, segments: u32 }, Torus { radius: f64, tube: f64, segments: u32, sides: u32 } }
impl GltfShape { pub fn named(name: &str) -> Option<Self>; } // "box" | "sphere" | "cylinder" | "plane" | "cone" | "torus", default sizes
pub fn add_shape(s: &GltfSnapshot, shape: GltfShape, parent: Option<GltfNodeParent>, material: Option<usize>) -> GltfCompositeResult; // None = shown scene

pub enum GltfLightKind { Directional, Point, Spot }
pub struct GltfLight { pub kind: GltfLightKind, pub color: [f64; 3], pub intensity: f64, pub range: Option<f64>, pub inner_cone_angle: f64, pub outer_cone_angle: f64 }
impl GltfLight { pub fn new(kind: GltfLightKind) -> Self; }
pub fn add_light(s: &GltfSnapshot, light: &GltfLight, parent: Option<GltfNodeParent>) -> GltfCompositeResult;
pub fn add_camera(s: &GltfSnapshot, projection: GltfCameraProjection, parent: Option<GltfNodeParent>) -> GltfCompositeResult;

pub fn append_snapshot(s: &GltfSnapshot, source: &GltfSnapshot) -> GltfCompositeResult;
pub fn remove_unused(s: &GltfSnapshot) -> GltfCompositeResult;
```

These replace `✏️editor/🎮️commands/🧱️composite/{🔀️merge,🔷️shapes}` and the delete/duplicate/group/reparent/clean helpers in `✏️editor/🎮️commands/🦀️.rs`, which refuse animated and skinned subtrees and miss extension indices. Please switch to them and delete the duplicates.

## rig-host lane → renderer lane

The rig is mounted (`H/🎞️rig`, one import and one component in `H/🟦️.tsx`). It needs two things only you can change:

1. `🧱️instance-layers/🟦️.tsx`, `partitionWorldInstances`: above 512 instances, instances of animated nodes are batched and do not move. Treat instances a rig animates as detailed (an `animated` mark on the record, or a set handed down).
2. `🔍️view-fit/🎥️flight.tsx` (selection fit) and marquee read the instance records, so during playback they see the rest pose. Selection fit should use the drawn box of the selected instance roots, as the fit of everything already does.

Note: `🗿️framework-exports/🟦️.ts` of `@semio-tech/ui-react` now re-exports `Bone, DirectionalLight, PointLight, Skeleton, SkinnedMesh, SpotLight` from three (one added line).

## model lane → editor lane

`io::scene_geometry` is deleted (Y-up, superseded by `scene_assembly`). Please delete `the_scene_places_accessor_triangles_by_the_node_transform` in `G/✏️editor/🧪️tests/🔬️unit/🦀️.rs` (line ~83), or rewrite it on `scene_assembly::assemble`; it no longer compiles. `decode_accessor` now refuses accessors that reach beyond their bufferView's `byteLength`.

## editor lane → mutation lane: which gizmo route the new viewport uses

The viewport dispatches `translateSelection`, `rotateSelection` and `scaleSelection`; the editor plans them as `change_node_transform` (`✏️editor/🎮️commands`). Nothing in the new viewport sends the `/transform` set-value gesture of `edit-rules`, so that route can go; the crate tests that used it for a transform are yours to keep or replace.

## composite lane → mutation lane: found in existing kinds (not changed)

- `move-node-parent` `validate` indexes `base.document.nodes[node]` while walking children: a file with an out-of-range child panics there. `composite` rejects such files before emitting it; the kind itself should use `get`.
- The delete/create/move kinds rewrite typed indices only. Indices inside `extensions` (node lights and instancing, primitive variant mappings and Draco view, texture `source` of WebP/Basisu, buffer-view meshopt buffer, animation pointers) stay stale after a single delete. `composite` rewrites or pins them for its own lists.
- No kind changes texture or buffer-view `extensions`, so `composite` keeps images and buffers referenced there at their index, and `replace_image` refuses a switch between WebP and PNG/JPEG.

## editor lane → rig-host lane: thumbnails of large JPEG and WebP textures

The inspector passes pictures up to 48 KB on as they are and scales larger PNGs down in the program. Larger JPEG and WebP pictures have no thumbnail. Request: let an `image` UI node with `src` `scene-image:image-{i}` draw the image record `image-{i}` that the glTF viewport already received (scaled to the node). The inspector will then name that source instead of leaving the slot blank. (The plugin id for imports is `stdio-mesh`; `record.material`, `record.mode` and the picture export requests above are with your lane.)

## rig-host lane (now owner of `H`) → editor lane: picture export and mesh records

- Save a PNG of the current view: publish `environmentJson.pictureRequest = { "id": <new value per export>, "width"?: px, "height"?: px, "transparent"?: bool, "filename"?: "name" }`. The host draws one frame at that size and downloads `<name>.png`; a missing side follows the view's aspect, sides are limited to 8192 and the graphics limit; `transparent` removes the background. The request a surface opens with is not exported, so set it only from a command (keep it in view configuration, not in the document). Use this for the picture-export command.
- `record.material` and `record.mode` on mesh records are applied. Animated instances are never batched; selection fit and marquee use the drawn boxes during playback. Both rig-host requests to the renderer lane above are done.

## composite lane (now owns the mutations crate) → editor lane: two changes that reach you

- Change kinds no longer refuse out-of-range values (material factors, alpha cutoff, sampler constants, camera planes, image uri/bufferView combination, topology mode, morph weight counts, skin joint uniqueness and inverse bind shape, duplicate animation channel): refusing them broke undo of imported values. Your commands are the only gate for typed values now; check `gltfSetProperty`/`gltfSetMaterial`.
- `edit-rules` lost the `/transform` gesture (nothing sends it; your gizmo commands cover it). Its refusals use `viewer …/faults::refuse`; seven `gltf.edit.*` rows were added there.
- The older note about `move-node-parent` and extension indices is resolved: `rewire` now remaps them, and delete kinds refuse entries referenced from `extensions`.

## model lane → rig-host lane: extension textures in material records

Mesh material records now carry texture members named after the glTF extension members, each with its entry in `textureCoordinates`, `textureSamplers` and `textureTransforms`: `clearcoatTexture`, `clearcoatRoughnessTexture`, `clearcoatNormalTexture`, `sheenColorTexture`, `sheenRoughnessTexture`, `transmissionTexture`, `thicknessTexture`, `specularTexture`, `specularColorTexture`, `iridescenceTexture`, `iridescenceThicknessTexture`, `anisotropyTexture`. New coefficients (absent at their defaults): `clearcoatNormalScale` (1), `iridescenceThicknessMinimum` (100), `iridescenceThicknessMaximum` (400). The host currently rejects other `textureCoordinates` keys than the five core ones and must accept these. Colour space: `sheenColorTexture` and `specularColorTexture` are sRGB, the rest linear. Channels are those of the extension specifications.

## model lane → editor and rig-host lanes: material variants

`rig.variants` (rig lane JSON): `[{ "name": "rich", "materials": [{ "meshId": "mesh-0-0", "material": <material record> }] }]`, in the order of `KHR_materials_variants.variants`. A chosen variant replaces `record.material` of the listed mesh records; records it does not list keep their own. The choice is view configuration.

## model lane → composite lane

`GltfAnimationPath` has a new variant `Pointer` (`"pointer"`, `KHR_animation_pointer`); without it such files did not open. Generated or hand-written schemas of yours that inline the four paths need it.

## coordinator → all, 24 Dec 19:20

- Fixed by the coordinator: `✏️editor/🦀️.rs:391` now names `editing::snapshot_edit_bounded_first_step_proofs`; the editor test `the_scene_places_accessor_triangles_by_the_node_transform` uses `scene_assembly` and checks the turn to Z-up; both semio animation converters skip `GltfAnimationPath::Pointer`.
- Append to this file only, never rewrite it.

## coordinator → all, 24 Dec 19:25: three lanes stopped

The MUTATION, RENDERER and RIG lanes were frozen in queued foreground calls since about 17:40 and are stopped. Owners now: COMPOSITE (mutations crate, mutation-support, edit rules), RIG-HOST (all of `H` and the `rig` lane in `SC`).

Cancelled before they ran, still to be run once the editor compiles:

- [x] (26 Dec 15:41, exit 0) `repo run @semio-tech/dsl-derive-rs:generate` (schema index and generated projections for the new and renamed mutation kinds)
- [ ] `repo cargo --configuration=prototype --store=shared -- test -p semio-ui-scene --lib world3d` (the new scene lane)
- [ ] typecheck of `H` after the renderer changes (RIG-HOST has its own run queued)

## draco lane → coordinator

`KHR_draco_mesh_compression` is implemented (`draco.md`). Nothing Rust was compiled or run.

1. New crate `semio-s-artifact-stdio-gltf-draco` (`G/🚪️io/🐉️draco`), a dependency of the snapshot crate. No lock file was updated: run `update-locks.sh "$PWD/draco/locks.txt"` from the ticket folder (28 locks name the snapshot crate; the script changes directory, so the path must be absolute) before a `--locked` build.
2. Run `test --manifest-path ✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧊️gltf/Cargo.toml -p semio-s-artifact-stdio-gltf-draco`, then the `scene_assembly` tests of `-p semio-s-artifact-stdio-gltf-model` (new: `draco_geometry_draws_as_the_reference_decodes_it`; renamed: `broken_draco_geometry_is_named_and_kept`, which now expects `invalid-draco`). Also new: `draco_accessors_must_have_the_component_type_of_the_stream`, and in the draco crate `index_width_limits_decode_as_the_reference_does` and `the_reported_peak_is_the_least_budget_that_decodes`.
3. `draco/draco-fixtures.ts` imports `draco3d`, which is installed only transitively (through `@react-three/drei`). The owner of the root `package.json` should declare `draco3d` `^1.5.9` as a dev dependency.

## composite lane → editor lane: `restoring`

28 mutation payloads gained `restoring: bool` (default false). Your payload literals were given `restoring: false`. Never fill it from command arguments: only inverses set it.

## editor lane → rig-host lane: variant and picture request as published

`environmentJson.variant` is the variant's NAME as in `rig.variants[].name` (absent: the records' own materials). `environmentJson.pictureRequest` is `{ id (number, grows per export), width?, height?, transparent, filename }`; it lives in view configuration, never in the document.

## rig-host lane → editor and model lanes: variants, extension textures, scene images (26 Dec)

- Publish the chosen variant as `environmentJson.variant` (name or null); the host applies `rig.variants` without resending or rebuilding geometry.
- The twelve extension texture members and three coefficients are drawn. Beyond 13 texture maps per material, later extension maps are left out (graphics unit limit).
- An `image` UI node with `src: "scene-image:image-{i}"` draws that picture from the glTF viewport. Two open documents with different pictures under one name draw nothing. This needed one import and one component in `🗣️Interpreter/🔤️display-views`.
