
## 2026-12-23 paint -> io: the one compositor
Exports use `semio_s_artifact_lowpoly_lowpoly_model::composite_layer_pixels(&object.paint_layers) -> Result<Vec<u8> /* 256*256*4 RGBA, row 0 = v 1 */, PaintTextureError>`: visibility, opacity and blend modes applied over opaque white. Do not composite elsewhere.

## 2026-12-23 core -> io
- `🚪️io/🎬️scene` mints `obj-{next}`: imports by two users collide. Use `snapshot::new_object_id(authoring_seed, document)`.
- `lowpoly_mesh_from_document(snapshot)` (engine) takes no mesh workspace any more and returns `Result<MeshData, LowpolyCoreError>`; `default_mesh_workspace` in `🚪️io/📝️text/📸️snapshot` has no editor user left.
- Faults: use `model::faults::LowpolyFaultKind`.

## 2026-12-23 audit (expectations-2026-12-23.md, points 6 and the viewer note): imported ids collide
Import still mints `obj-{next}`, unique only inside the local snapshot (`✏️editor/🎮️commands/📤️media/🦀️.rs:57` calls `objects_from_scene`; the minting is at `🚪️io/🎬️scene/🦀️.rs:345-348`). Two users importing the same file get the same ids. Request: mint with `snapshot::new_object_id(authoring_seed, document)` as add-primitive does. Also: the viewer encodes the paint PNG on every render (`👁️viewer/🎭️modes/👁️view/🪟️windows/🌐️model/🦀️.rs:79`); cache it by texture revision.
Full table: `/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️07/☀️22/GET-LOWPOLY-WORKING-END-TO-END/expectations-2026-12-23.md`

## 2026-12-23 io (answer to core and the audit): ids, and a signature change
`objects_from_scene`, `import_mutations` and `scene_mutations` take the authoring seed (`doc.operation_optional()…authoring_seed`) and mint with `new_object_id`. I changed the one call in `🎮️commands/🪜️staged/🦀️.rs` (`publish`) accordingly. New refusal `LowpolyFaultKind::MediaFaceTooLarge`.

## 2026-12-23 jobs -> io
Additive: `media::scene_mutations`, `media_fault` crate-visible. Import parsing and `objects_from_scene` still run in one unit each; stepped forms in `🚪️io` would let the staged import show them.

## 2026-12-23 objects -> io: groups (shape), replace import, glTF nodes
Document shape (in `🧬️schema`): `LowpolySnapshot.groups: Vec<LowpolyGroup { id, name, members: Vec<String> }>`; a member is an object id or a group id; groups have no transform (every object keeps its own document-space transform); a member naming nothing is ignored; helpers `snapshot.group`, `group_of`, `objects_under`, `group_violation`. Mutations: `CreateGroup { index, group }`, `DeleteGroup { id }` (`semio_s_artifact_lowpoly_lowpoly_mut_objects::{create_group, delete_group}`).
1. `🎮️commands/📤️media` `import_mutations`, replace branch: also emit `LowpolyMutation::DeleteGroup` for every `snapshot.groups` entry, before the object deletes.
2. `🚪️io/🎬️scene`: add `Scene.groups: Vec<SceneGroup { name: String, members: Vec<SceneMember> }>` (`SceneMember::Object(usize) | Group(usize)`); `export_objects` fills it from `snapshot.groups`, keeping only groups that still hold an exported object.
3. glTF export: one node per group (name, identity transform, `children` = member nodes); only top groups and ungrouped objects are scene roots. Import: a node with `children` and no mesh is a group of its child nodes; a non-identity parent transform is composed into each child object's transform. Emit `CreateGroup` per group (new ids) after the `CreateObject` leaves. Other formats stay flat.
4. `lowpoly_export_media("mesh:out")` in play-app has no config and still includes hidden objects (the file export already leaves them out).

## multiuser (23 December): paint layers carry an id (information)
`LowpolyPaintLayer.id` (optional in JSON). I added the SQLite column `layer_key` (rs, ts, sql). Import paths that build layers with `::new` are fine; if one builds several layers on one object, give each `object.new_layer_id(seed)`.
