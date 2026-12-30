# 📏 Engine audit: measurement and import/export (read-only)

Scope: Flow `brep.measure.*`, `brep.util.*`, `brep.io.*` operators; kernel measure/IO in `🧰️framework/.../📐️brep/⚙️engine` and `💡️queries/📏mass-properties`; STEP/DWG/mesh codecs under `🗄️stdio/🗿️artifacts`; procedural `generation3d` IO; model GLB/FBX exporters under `🧊️3d/🗿️model/📤️export`.
Not read in depth: `🧊️3d/🛞️inertia` (only the folder listing), the `⚙️engine/📦️mesh-io` export helpers beyond the functions cited, and the 3D model GLB/FBX internals beyond the units and refusal lines cited.
Paths are abbreviated: `FLOW` = `✏️s/🔌️plugins/🌊️flow/🧩️extensions/📐️brep`, `GEN3D` = `✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🧊️generation3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io`, `KERNEL` = `🧰️framework/🔨️modules/🧊️3d/📐️brep/⚙️engine`, `QUERIES` = `🧰️framework/🔨️modules/🧊️3d/📐️brep/💡️queries/📏mass-properties`.

## Path corrections
- `🥽️mesh/🚪️interchange` exists under `FLOW/🥽️mesh/🚪️interchange/🦀️.rs` (not under `🧰️framework`).
- `🧊️3d/🗿️model/📤️export` exists under `🧰️framework/🔨️modules/🧊️3d/🗿️model/📤️export`.
- `🧊️3d/🛞️inertia` exists but holds only `🦀️.rs` and a unit test; not audited.
- `🧰️framework/.../📐️brep/💡️queries/📏️mass-properties` needs a glob for the `📏` variation selector.

## Operator inventory (declared vs implemented)

| Operator | Registered | Implementation | Exact or approximate | Refusals / notes |
|---|---|---|---|---|
| `brep.measure.volume` | `FLOW/🧾️.../📐️measurement...:6` | `KERNEL/🔍️...:195` → `QUERIES/📐️solid-mass-properties:8` | adaptive Gauss-Legendre on trimmed faces, `chord_tol` 1e-6, analytic sphere and box fast paths | `.abs()` hides inverted solids; no error bound returned |
| `brep.measure.area` | same | `KERNEL/🔍️:206` | face quadrature, `chord_tol` 1e-4 | faces, shells, solids, compounds only |
| `brep.measure.length` | same | `KERNEL/🔍️:219` | exact circle and ellipse (AGM), arc length 1e-9 | refuses surfaces; vertex returns 0 |
| `brep.measure.centerOfMass` | same | `KERNEL/🔍️:243` → `solid_center_of_mass` | signed-volume moments | solid only (`solid_id`), refuses faces and shells |
| `brep.measure.boundingBox` | same | `KERNEL/🔍️:247` | analytic bounds if available, else sampled face points plus surface expansion, then hull of 8 corners | solid only; conservative, tightness unverified |
| `brep.measure.distance` | same | `QUERIES/📍️face-edge-and-solid-distance:38` | bbox separation, then sampled face points and sampled edge pairs | sampling-based; solid only |
| `brep.measure.closestPoint` | same | kernel `closest_point_sync` | not read | — |
| `brep.measure.classify` | same | kernel `classify_point_sync` | not read | — |
| `brep.measure.validate` | same | kernel `validate` | not read | — |
| `brep.util.vertex / faceFromWire / sew / heal / convertToNurbs` | `FLOW/...:utilities` | kernel | not read | sew and heal default tolerance 0.001, absolute |
| `brep.io.exportStep` | `FLOW/🧾️.../📂️io-operators` | `GEN3D`-independent: `step/.../📐️geometry/🦀️.rs:116` `.MILLI.` prefix | exact analytic | no unit parameter |
| `brep.io.importStep` | same | streaming `retained-read/🦀️.rs` (job path); eager `ImportStep::evaluate` `FLOW/...measure.../🦀️.rs:167` | — | see F3, F4 |
| `brep.io.exportStl` / `exportObj` | same | `healing-exchange-and-tessellation/🦀️.rs:41-48` | tessellated, absolute `deflection` default 0.1 | single geometry only (see F2) |
| `brep.io.importStl` / `importObj` | same | `mesh-io/🦀️.rs:538-615` | one planar face per triangle, 100k-triangle cap | no repair, tolerance welding |
| `brep.io.exportDwg` / `importDwg` | same | `🖊️dwg` brep export and import: tessellate to mesh, then DWG (AC1024) | mesh only | label keys `export_mesh` / `import_mesh` reused (copy-paste) |
| `brep.io.exportGlb` (via session `export_solid_json "glb"`) | `session-core/🦀️.rs:1605` | `export_glb_via_tessellation` | tessellated | not a Flow operator |
| IGES, 3MF, B-rep FBX | none | none | — | absent (see F8) |

## Findings (top 15 by severity)

**F1 wrong-result. Volume is the absolute of a signed sum.**
`QUERIES/📐️solid-mass-properties/🦀️.rs:12`: `solid_volume` returns `solid_signed_volume(...).abs()`. An inverted or flipped solid reports a positive volume with no error. The `error_estimate` exists only in `solid_mass_properties` (`:114-197`) and is not exposed by any Flow operator.
*Fix:* return the signed value plus `error_estimate`; reject a negative signed volume with a validation error.

**F2 wrong-result (silent drop). Only the first shape is exported.**
`KERNEL/🩺️healing-exchange-and-tessellation/🦀️.rs:41-48`: `export_stl_sync` and `export_obj_sync` take `shapes.first()`. Callers `session-core/🦀️.rs:1603-1604` (`export_solid_json`) and the generation3d `export_mesh` (`brep-interchange`, `work.meshes.first()`) pass whole lists or compounds, and the remaining shapes vanish.
*Fix:* tessellate all shapes into one `TriangleMesh`, or refuse when `shapes.len() > 1`.

**F3 wrong-result (silent drop). STEP import keeps the first solid.**
`FLOW/.../📏️measure-utilities-and-io/🦀️.rs:166-167`: `shapes.into_iter().next()`. The generation3d `import_step` (`brep-interchange/🦀️.rs:~108`) does `.take(1)`. The streaming reader refuses multiple solids (`retained-read/🦀️.rs:357`, "STEP import requires one authored manifold solid"). The three paths disagree: two silently keep one solid, one refuses.
*Fix:* one policy everywhere. Import all solids as a compound, or refuse.

**F4 wrong-result (unit). Two STEP units for the same model.**
Flow and generation3d write `.MILLI.` (`step/.../📐️geometry/🦀️.rs:116-117`). process3d uses `StepMetresSolidExporter` (`step/.../🦀️.rs:132`, prefix `$`; used at `🏭️process/.../io/🦀️.rs:252`). No unit is read on import. Which unit the model uses is unverified.
*Fix:* declare the model unit once. Write `UNIT` from it and read it back on import.

**F5 wrong-result (approximation). Distance is a sampled upper bound, not an exact minimum.**
`QUERIES/📍️face-edge-and-solid-distance/🦀️.rs:38-70`: minimum over face sample points and sampled edge pairs. The true minimum between samples is missed, so the result can be too large. It is also solid-only, though the registration accepts any `geometry`.
*Fix:* analytic or refined closest-point between face pairs, with a stated error bound.

**F6 missing-promised. Centroid, bounding box and distance refuse non-solids without saying so.**
`KERNEL/🔍️...:243,247,268`: `center_of_mass_sync`, `bounding_box_sync` and `distance_sync` call `solid_id`. Registration text says "Center of mass", "Axis-aligned bounding box" and "Minimum distance" without a solid restriction.
*Fix:* state "solid only" in the registration, or extend to faces, shells and wires.

**F7 wrong-result (approximation). Bounding box is conservative and sample-based.**
`QUERIES/📐️solid-mass-properties:81-110`: extrema come from sampled face points plus `expand_bbox_for_surface`. The result may be loose, and the registration does not say so. Tightness is unverified.
*Fix:* exact extrema for analytic faces, and a documented tolerance otherwise.

**F8 missing-promised. IGES and 3MF are absent; FBX and GLB are not B-rep exports.**
No IGES or 3MF implementation exists anywhere in `✏️s` or `🧰️framework` (grep). FBX and GLB exist only as scene exporters (`🧊️3d/🗿️model/📤️export/🎬️fbx`, `🧊️glb`), and the GLB exporter throws on procedural documents (`glb/🟦️.ts:226`). The one B-rep GLB path is the tessellation bridge. The Flow unit test expects `fbx` to be rejected (`FLOW/🧪️tests/🔬️unit/🦀️.rs:175-182`).
*Fix:* implement the formats behind the export interface, or remove them from the product claims.

**F9 wrong-result (exact export lost). DWG is mesh-only and mislabelled.**
`🧿️semio/.../🧊️brep/🚪️io/📤️export/🦀️.rs:63-67` tessellates, then writes a DWG drawing. Import rebuilds a mesh-to-solid shell (`import/🦀️.rs:63`). The i18n labels reuse `export_mesh` and `import_mesh` (`io-operators/🦀️.rs`, `exportDwg` and `importDwg` registrations).
*Fix:* label as "tessellated DWG" with its own keys. Document the loss of B-rep.

**F10 missing-promised. Streaming STEP import accepts a narrow topology set.**
`🗄️stdio/.../📥️retained-read/🦀️.rs:191-200`: refuses closed shells with face count below 3 or equal to 4 (a tetrahedron is refused). Dispatch is by fixed counts (6 → `ClassifyShell`, 26 → rounded proof, otherwise faces). Refuses `BREP_WITH_VOIDS`, `FACETED_BREP` and `MAPPED_ITEM` (`:357-361`). The proof-specific stages (`cylinder-proof`, `rounded-proof`, `prism-proof`, `orthogonal-proof`) suggest the reader is tuned to known fixtures.
*Fix:* a general STEP entity reader (AP214 subset), with the proof-specific paths removed or made generic.

**F11 wrong-result (tolerance ignored). Requested tolerance is silently clamped.**
`QUERIES/🔁️loop-areas-and-volume-moments:17,112`: `chord_tol.max(1e-5)`. A request for 1e-7 gets 1e-5 with no error. Measure ops also pass fixed tolerances (1e-6 volume, 1e-4 area) and never report the achieved error.
*Fix:* refuse, or return achieved error with each measure.

**F12 wrong-result (lossy import). Mesh import has no repair and caps at 100,000 triangles.**
`🥽️mesh/🚪️interchange/🦀️.rs:31` (`LIMIT`, also `mesh-operator-io/🦀️.rs:31`): refusal above 100k is explicit. But `import_triangle_mesh_to_body` (`mesh-io/🦀️.rs:690`) builds one planar face per triangle with no manifold check, hole fill or orientation repair. Such solids may pass later as valid.
*Fix:* run the existing healing and validate pass on import, and report the outcome.

**F13 missing-useful. Mass properties are not exposed as an operator.**
`MassProperties` (volume, area, centroid, inertia, error_estimate) exists in `QUERIES/📐️solid-mass-properties` and `🛞️inertia`. The measurement registration has no inertia, mass or principal-axes operator (grep confirms).
*Fix:* add `brep.measure.massProperties` with density input, and return the error estimate.

**F14 wrong-result (declared vs written). generation3d "STL ASCII" writes binary.**
`GEN3D/📤️export/🧵️serializers/.../🔺️stl/🔖️ascii` is registered as ASCII, but `brep-interchange/🦀️.rs` `export_stl` calls `mesh_to_stl` (`mesh-engine/🚪️io/💾️binary/🦀️.rs:503`), which is binary. Import takes `mesh_from_stl` (binary path) on the same decoded bytes.
*Fix:* rename the serializer to binary STL, or write ASCII. Test both directions.

**F15 missing-useful. No units or scale on export tolerances.**
`deflection` (STL, OBJ, DWG, GLB) and `tolerance` (import) are absolute values in model units, with defaults 0.1 and 0.001. The format does not say which unit they are in. Relative deflection is not offered.
*Fix:* take a length with explicit unit, or a relative chord-error fraction.

## Missing for a working parametric solid modeller
- IGES and 3MF import and export; STEP AP242 with units, tolerances and PMI.
- Multi-body STEP round trip (see F3) and assembly, colour and name metadata.
- Unit read from the file on import (see F4).
- Exact distance with an error bound (see F5); exact bounding boxes (see F7).
- Mass properties as an operator with density (see F13).
- Interference and clearance checks built on exact distance.
- Watertight and manifold validation exposed on import (see F12).

## Tests and oracles
- Measurement has real tests: closed form and round trip, e.g. `FLOW/🧪️tests/🔬️unit/📐️original-faces.rs` (area and length), `📂️original-exchange.rs:60,139,295` (volume and area after round trip), `🔀️original-skew-box-intersection.rs:55` (distance).
- Third-party oracles: `mass-properties/🧪️tests/🔬️oracle-standalone` is a watertightness test, not an external oracle. No external CAD oracle (OCCT or similar) was found for measurement or IO. Unverified whether the `🔮️oracles` folders under STEP are third-party.
- Cancellation is tested in `original-exchange.rs:81,258,321,380` (`job.cancel()`).
- No test found for: multi-solid STEP export or import; unit round trip; tetrahedron STEP import; IGES or 3MF (none exist).
