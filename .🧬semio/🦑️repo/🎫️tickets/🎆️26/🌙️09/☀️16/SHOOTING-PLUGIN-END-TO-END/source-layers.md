# Source layers through GLB decoding

Rules: `clean-drawing-contract.md`, "Source layer of a primitive". Shared fixture: `🧰️framework/🔨️modules/🖱️ui/🎯️targets/⚛️react/🔌️host-ports/🏷️source-layer/🧪️tests/🔣️.json` (three.js `GLTFLoader` as reader).

## Rust

`World3dMeshAppearance::source_layers(&self) -> &World3dSourceLayers` (`♾️infinite/🌍️world/🗃️model/🏷️source-layers`):

- `names: Vec<String>` (order of first appearance, `""` = unnamed), `primitives: Vec<u16>` parallel to `primitives()`, `edges: Vec<World3dEdgeLayer>`.
- `World3dEdgeLayer { first_edge: u32, edge_count: u32, layer: u16, authored: bool }`; runs cover the whole decoded edge table. `authored == true`: glTF line primitives. `false`: the decoder's one-degree creases and borders.
- `name(u16) -> &str`, `primitive_layer(usize) -> &str`, `edge_range(u32) -> Option<&World3dEdgeLayer>`, `edge_layer(u32) -> Option<&str>`, `authored_edges() -> impl Iterator<Item = &World3dEdgeLayer>`.
- Meshes not decoded from GLB carry nothing: `edges` is empty, which says nothing about their origin.

BRep: `semio_renderer_projected_linework::brep::Edge { id, curve, layer: String }`.

## TypeScript

`sourceLayer(parser: SourceLayerParser, object: SourceLayerObject): string` (`host-ports/🏷️source-layer/🟦️.ts`), `parser = gltf.parser`. It needs the loader's own objects: `parser.associations` does not follow `Object3D.clone()`, so resolve before cloning. It takes no material: the primitive index in the parser JSON decides.

## Writers

BIM storey nodes carry `extras.layer`; both committed `.glb` fixtures were patched by hand (JSON chunk only). The spatial-kernel writer is unchanged: the B-rep kernel has no layers. CAD, procedural, lowpoly, remodel and flow have no layered model.

## Checks

`python3 source-layer-native-check.py` (uses `glb-schema-harness.py`), Bun tests beside the fixture and in `📐️projection/🧊️brep/🧪️tests`.

Not compiled: the `world` model and facade crates (apart from the standalone `🏷️source-layers` module), `glb-decode` materialize cursor, readers and module root, the BIM crates, the renderer and every workspace Cargo build.
