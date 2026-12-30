# 🧊️ 3D engine gap list

Merged from six read-only audits by Haiku agents (`engine-audit-{primitives,booleans,features,mesh,io,generation3d}.md`, which hold the file:line evidence). Every finding is a reading of the code, not a test result: each fix agent confirms it first and records rejections in its `generation3d-fix-*.md`.

Severity: **W** wrong result or silent drop, **M** promised but missing, **U** useful addition. Numbers are those of the area's audit.

| Area | Planned first (W) | Then (M) | Later (U) | Owner report |
|---|---|---|---|---|
| Blend, defeature | variable fillet blends one edge (1); defeature ignores input (5); chamfer accepts NaN (6); pattern identity and zero direction (booleans 6, 7) | cancel/progress (9); retained split (booleans 4) | faces with holes (7); hole features (12) | `generation3d-fix-blend.md` |
| Intersection, evaluation | unordered hits joined into a wire (2); no domain check, raw tangent (11) | empty `errors` output (14) | geometric selection (13) | `generation3d-fix-intersect.md` |
| Offset, shell, draft | draft sign (3); Round on inward offset (4); lost rim wall (10); NURBS Z-normal fallback (primitives 5) | cancel/progress (9) | curved shells (15) | `generation3d-fix-offset.md` |
| Booleans, transforms | dropped face pair (1); one-face section (2); hull split (3); pattern counts (5) | hard-coded tolerances (9); oracles (13, 14) | compounds (8); empty result (12) | `generation3d-fix-booleans.md` |
| Polygon, mesh kernel | fan fallback (3); hole bridging (4); default normals (8); partial triangles (9); OBJ n-gons (10) | cancellable sync ops (12) | error-bounded decimate (11) | `generation3d-fix-mesh.md` |
| Tessellation, mesh import | weld ignores tolerance (1); edge-count underflow (2); filled holes (5); deflection and angle not enforced (6, 7); STL/OBJ first shape only (io 2); tolerance raised silently (io 11) | — | watertight faces (13); bare surfaces (14) | `generation3d-fix-tessellation.md` |
| Primitives, curves, sweeps | helix degenerate input (3); sweep profile placement (4); silent clamps (6, 10, 11); missing size checks (7, 8, 9); 1e6 sentinel and panic (booleans 10) | non-XY planar face (1); polyline helix (2); cold/retained divergence (12); oracles (14) | curved profiles on splines (13) | `generation3d-fix-primitives.md` |
| Measurement, I/O | `abs()` volume (1); first solid only on STEP import (3); STEP units (4); sampled distance (5); loose bounds (7) | centroid/bbox refusals (6); 4-face STEP import (10) | mass properties operator (13) | `generation3d-fix-io.md` |
| generation3d | mislabelled slider (1); STL label says ascii (io 14) | error text hidden (3); English-only labels (5); show-mode text (4) | scalar display (2); STEP export (9) | `generation3d-fix-editor.md` |

## Feature queue (decided by the parent session, 2026-12-22)

Order of work: finish the W and M columns, get remote Rust verdicts for them (`fleet-rust-route.md`), then start these as agents become free:

0. First after the first green compile: the refusals that break the rule “refuse only input without a sensible answer, otherwise give the result and say what was adjusted”, in the ranking order of `generation3d-refusals.md` (which holds the adjusted result and notice for each). They share one typed `adjusted` notice, built first.
   - rank 1: STEP length units: scale by the declared factor
   - rank 2: STEP multiple solids: return all as a compound
   - rank 4: offset and shell of sphere, torus and cone faces
   - rank 7: draft beside curved faces
   - rank 9: decimate: return the best mesh and achieved ratio
   - rank 10: overlapping blends: full round or clamped radius
   - rank 11: distance between general faces, edges and solids with a guaranteed bound (subdivision by bounding volumes, then Newton on the closest pair, reporting the achieved tolerance), checked against an outside reference
   - rank 12: non-planar point loops
   - rank 13: doubled curve points
   - rank 14: variable fillet at shared corners
   - rank 15: boolean contacts and coincident spheres
   - rank 16: split and section on a missing or touching plane
   - rank 17: offset corner splits and edge collapses
   - rank 18: rounded and self-intersecting offsets
   - rank 19: evaluation outside the domain and at cusps
   - rank 20: curve overlaps and unresolved contact
   - rank 21: warped and self-intersecting mesh polygons
   - rank 22: large or non-uniform scales
   - rank 23: counts, flat helix, long helix, unused direction
   - rank 24: edge-sampling limits and deflection values (after the tessellation merge)
   - rank 25: volume of inside-out solids
   - rank 26: blends on hollow solids, zero amounts
   - Not queued: ranks 5, 6 and 8 are in repair; rank 3 is being merged, and still owes showing `unconverged_faces` and the achieved deflection to the user.
1. Fillets on general curved faces, tangent-chain selection, setback corners.
2. Curve trim, extend, split and join.
3. Twist and variable-radius sweeps, curved profiles on splines.
4. The U column: hole features, blends on faces with holes, curved shells, geometric selection, compounds and typed empty boolean results, sheet booleans, mass properties operator, watertight faces, scalar display and STEP export.
5. A document length unit (schema first, one agent). Proposed to the 2D session: required root field `lengthUnit` using the existing framework `LengthUnit` (mm, cm, m, km, in, ft), new documents and examples `mm`, bare numbers are in that unit, changing it does not rescale.
   Angles (agreed with the 2D session): every user-facing angle is in degrees, right-hand positive; kernels keep radians and convert at the operator boundary; catalogue port `unit` goes from `rad` to `deg`; defaults and examples are corrected by hand; expression angles (radians) convert on the way into a port.
6. 3MF export and import.
7. Last: STEP assemblies, then IGES.
