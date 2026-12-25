
## GIS hub composition session (2026-12-23)

### Findings
- `store_from_pair` (missing on 23 December at first) has arrived: `🏪️store/📦️codec/🏭️factory/📥️lifted/🏪️store/🦀️.rs`; the call in `💡️inference/🦀️.rs` matches it by reading, not yet by compiling.
- When it lands: `current_parent` can read through the same observed open (cancellation per record/edit/64 ops) instead of the three between-stage checks it has now.
- Explicit job cancel cannot reach the base replay inside `finish_retained_gis_map_job`: `cancel_gis_map_job` waits for the same document gate before `interrupt_operation`. Deadline and caller drop do reach it. Open, hub runtime owner.

### Versions
All non-stdio hub compositions hard-code `.version("0.1.0")`; only the stdio family uses `env!("CARGO_PKG_VERSION")`. GIS is consistent, unchanged.

### Capability reasons
`CapabilityRequest.reason` is a plain `String` in every composition; consumers found (registry discovery, MCP and wgpu grants) read only id/scope. No user-facing surface found, no localised mechanism exists for it. English only is therefore consistent; the artifact name was corrected.

### Terrain registrations (nothing to wire)
- Inference: already registered through `semio_s_artifact_gis_gisterrain::declaration()` (`snapshot_inference::<GisTerrainInference>`). The map-only line in the composition is the document HTTP port of the map's inference *approval client*.
- Host media: kinds are `MeshImport` and `TwoDSvgExport`. SVG does not apply to 3D. `cad` and `procedural` register `mesh_import`; terrain has no mesh-to-document converter. Terrain export (`elevation:out`, `scene:out`) is already served by the editor's media ports.

### Proposals for the `gisterrain` owner (new code, only if wanted)
1. Mesh import: `pub fn gis_terrain_from_mesh(&MeshImportSource) -> Result<GisTerrainSnapshot, _>` with the exact `MeshDocumentImporter` signature, resampling the surface onto a bounded elevation grid (`ElevationSource`: bounds, `rows_millimetres`, `missing_samples`); refuses meshes without a georeference. The hub then adds `HostMediaHandlerDeclaration::mesh_import("s.gis.host-media.mesh-import", artifact_kind(), GIS_3D_TERRAIN_SCHEMA, gis_terrain_from_mesh)?`.
2. Approvable hub inference: needs `gisterrain_inference_service()`, `infer_gis_terrain_controlled`, a terrain `inference_client::declaration()` and a proposal mutation in the artifact, plus a terrain binding in the hub (the current port is map-specific, fixed-three). Not recommended without a product need.

### Verification state (hub composition session, 05:11)
- Done: independent TS oracle `proveGisControlledProposal` passes; the seven changed `.rs` files parse (`rustc -Zparse-crate-root-only`); fixtures load as JSON.
- NOT compiled, NOT run: no Rust build reached these crates. Plain cargo: missing draw crate manifests. Overlay: `/deletes is required`, then `gltf` unresolved / overlay lock needs `repo cargo … update --workspace`, then 55 min in the build queue without a slot (cancelled).
- To run: `sh shared/gis-cargo.sh test -j 3 -p semio-hub-inference-binding -- --test-threads=2`, `… check -j 3 -p semio-hub-inference-runtime`, `… test -j 3 -p semio-hub-gis --lib -- --test-threads=2`.
- `🧩️component/🔣️.json` and `.descriptor.semio` still carry the old `artifacts.write` reason until regenerated (see `integration.md` step 3).
