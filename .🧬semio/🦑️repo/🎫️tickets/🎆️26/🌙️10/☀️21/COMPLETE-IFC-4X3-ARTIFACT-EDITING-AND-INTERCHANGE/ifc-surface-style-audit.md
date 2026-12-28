# Native IFC surface-style audit

The shared projector `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/📐️geometry/🦀️.rs:324-347` creates one `GeometryMesh` per product representation and traverses all representation items into it. `item` recursively resolves mapped items (lines 416-450). The mesh retains product and representation IDs, not the source item per triangle. `meshes_json` (lines 108-125) currently emits positions, computed normals, indices and empty edge positions only; instance interaction remains product-based (lines 131-134). Thus setting a single color on this aggregated mesh would falsely color differently styled items.

The smallest truthful extension requires retaining item or face provenance through nested mappings and Boolean operations, resolving applicable style separately per emitted region, and partitioning output by effective style while preserving product selection identity. Unsupported or ambiguous precedence, complex face-specific styles and Boolean provenance require diagnostics. IFC transparency maps to opacity as 1 minus validated transparency.

## Catalog and receiver verification

The checked-in IFC4X3_ADD2, IFC4 and IFC2X3 catalogs agree on `IfcStyledItem.Item` at 0 and `Styles` at 1, `IfcSurfaceStyle.Side` at 1 and `Styles` at 2, and the red, green and blue components of `IfcColourRgb` at 1, 2 and 3. `IfcSurfaceStyleRendering` includes transparency at 1 in all three catalogs. `IfcSurfaceStyleShading` includes it in IFC4 and IFC4X3_ADD2. The IFC2X3 shading definition has only `SurfaceColour`. `IfcPresentationStyleAssignment.Styles` is at 0 in IFC2X3 and IFC4, and the entity is absent from IFC4X3_ADD2. Catalog read `20261227T040843703Z-52295-l167fq`.

The native World3d bridge `…/🌉️bridge/🎞️scene-bridge/🦀️.rs:74–128,685–753` parses per-instance `color` as a string and applies optional `opacity` as a multiplier to its alpha. The independent WebIFC oracle can read each placed geometry's RGBA once authored mixed-style fixtures exist. Per-instance color requires geometry groups with uniform effective style. Split stable mesh IDs must continue to share the original product's `interactionId` so selecting any occurrence addresses the same IFC product. Transparency support, mapped style precedence, one-sided styles and browser parity require separate tests before material publication.

## Independent mixed-style case

`📐️geometry/🧪️tests/styled-ifc4x3.ifc` has one IFC wall with two distinct extrusions in the same Body representation. Its companion JSON records each representation item's expected RGBA and triangle count. `ifc-style-oracle.mjs` validated the fixture with WebIFC 0.0.81 in `20261227T041219538Z-90659-37cj82`. It returned an opaque blue group and a 75 percent opaque warm group, each with twelve triangles and both on wall #16.

## Implemented direct style slice

The native projector now records direct `IfcStyledItem` targets during its existing entity index pass. It uses the metered original ID lookup to resolve unambiguous BOTH-sided shading on simple extruded solids and blocks. Each styled source item receives a deterministic mesh ID with the original product's `interactionId`. Different items therefore keep their own colors and selection still resolves the product. The preview transports RGB through the existing hexadecimal color field and opacity through the existing multiplier. Unsupported, ambiguous and opening-dependent cases use neutral geometry with diagnostics. Nonstyled meshes retain their existing IDs and geometry grouping.

The hosted native test covers both item payloads and shared identity. The seven relevant Rust sources passed syntax parsing in `20261227T042519850Z-28319-56dd48`; the hosted test still requires a native build. The TypeScript IFC4x3 projection passed eight focused geometry/style cases and 68 existing geometry regressions. [TypeScript record](ifc4x3-typescript-style-projection.md).

The Pages preview was verified through real browser pixels using the same fixture. Its edited download retained both RGBA groups under WebIFC in `20261227T042918653Z-70285-pbrg4u`. Mapped and Boolean style provenance, texture/vertex-color rendering and glTF style export remain separate work.
