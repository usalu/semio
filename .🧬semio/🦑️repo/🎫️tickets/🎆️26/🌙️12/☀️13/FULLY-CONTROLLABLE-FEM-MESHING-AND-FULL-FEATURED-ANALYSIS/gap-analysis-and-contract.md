# 🕸️ FEM Meshing Control and Analysis Features: Gap Analysis and Contract

The engine **M** is `✏️s/🔨️modules/🏗️fem/⚙️engine`. The artifacts are `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/{◻️2d,🧊️3d}`.

## State on 2026-12-13

| Area | Today | Gap |
|---|---|---|
| 2D mesher | Constrained Bowyer-Watson Delaunay with a uniform lattice at `max_edge/√2` (`M/🕸️mesh/🔷️triangulation`) | No quality refinement. `min_angle_deg = 20` is set by both callers but never read. |
| Size control | One `meshSize` per region (default 0.25 m) or per solid (default 0.5 m) | No global, min or max size. No growth rate. No local sizes at node, edge or point. No element budget. |
| Order | Tri3 and Tet4 only in documents; Tri6, Quad4/8, Hex8, DKT and shells exist only in the library | No quadratic option |
| 3D | The footprint is triangulated, extruded over `layers`, and split into tets | No grading through the thickness. The footprint has no quality control. |
| Singularities | None. Stresses are averaged unweighted per node. | No detection of re-entrant corners or point loads/supports. No local refinement. No warning. |
| Accuracy | Sparse LDLT with RCM. The residual is computed but not gated. | No error estimator, no adaptive loop, no solver settings, no eigen tolerance (`max_iter = 30` is hard-coded) |
| Speed | Jobs report progress and can be cancelled. The mounted editor caps meshes at 80 points and 40 triangles. | No element budget the user can set. PCG has no production caller. |
| Analysis | Static, multi-case plus combinations, modal, buckling. Plane stress only. Isotropic only. | Plane strain; principal stresses; prescribed displacements; springs; thermal loads |

## Contract (all workers implement exactly this; extend it only additively)

### Document schema, 2D and 3D (`🧬️schema/🔣️.json` and `🏗️structure/🦀️.rs`)

New top-level property `mesh: FemMeshSettings`. It is optional; when absent, every field takes its default.

| Field | Type | Default | Meaning |
|---|---|---|---|
| `order` | `"linear" \| "quadratic"` | `linear` | 2D: Tri3 or Tri6. 3D: Tet4, or Tet10 once it exists (until then 3D accepts only `linear`). |
| `size` | number > 0, optional | none | Global target edge length in m. The region's or solid's `meshSize` overrides it. |
| `minSize` | number > 0 | 0.001 | Lower bound for any local size |
| `maxSize` | number > 0 | 10 | Upper bound for any local size |
| `growthRate` | number ≥ 1 | 1.3 | Maximum ratio of neighbouring element sizes; this is the grading |
| `minAngle` | deg, 0–33 | 25 | Ruppert quality target (2D and the 3D footprint) |
| `maxElements` | integer ≥ 1 | 50000 | Speed budget. Refinement stops there and the mesh is marked `truncated`. |
| `smoothingIterations` | integer 0–20 | 3 | Laplacian smoothing that improves quality |
| `singularities` | `FemSingularitySettings` | see below | |
| `adaptive` | `FemAdaptiveSettings` | see below | |
| `sizes` | `FemMeshSize[]` | `[]` | Local size controls |

`FemSingularitySettings` has these fields:
- `mode`: `"off" | "detect" | "refine"`. Default `refine`.
- `cornerAngle`: deg in (180, 360). Default 200. An interior angle at or above this counts as re-entrant.
- `sizeRatio`: in (0, 1]. Default 0.2. The local size is this ratio times the surrounding size.
- `radius`: number > 0, optional. Default is 3 times the surrounding size. Refinement grades out to this radius.
- `pointLoads`: bool, default true.
- `pointSupports`: bool, default true.

`FemAdaptiveSettings` has these fields:
- `enabled`: bool, default false.
- `targetError`: percentage of the relative energy-norm error, in (0, 100). Default 5.
- `maxIterations`: integer 1–10, default 3.

`FemMeshSize` has these fields:
- `id`: string.
- `target`: one of
  - `{ "kind": "node", "id" }`
  - `{ "kind": "element", "id" }`, meaning along a member or boundary edge
  - `{ "kind": "region", "id" }` (`"solid"` in 3D)
  - `{ "kind": "point", "at": [x, y(, z)] }`
- `size`: number > 0.
- `radius`: number > 0, optional.

`FemAnalysisSettings` gains these fields:
- `solver`: `"direct" | "iterative"`. Default `direct`.
- `tolerance`: default 1e-8.
- `maxIterations`: default 10000.
- `preconditioner`: `"jacobi" | "ssor"`. Default `ssor`.
- `residualLimit`: default 1e-6. Above it, the solve fails with a typed error.
- `eigenTolerance`: default 1e-6.
- `eigenMaxIterations`: default 30.
- `formulation`: 2D only, `"planeStress" | "planeStrain"`. Default `planeStress`.

### Engine API (`M/🕸️mesh`, Rust; names are fixed, existing types are reused)

```rust
pub enum ElementOrder { Linear, Quadratic }
pub enum SingularityMode { Off, Detect, Refine }
pub struct SingularityControls { pub mode: SingularityMode, pub corner_angle_deg: f64, pub size_ratio: f64, pub radius: Option<f64>, pub point_loads: bool, pub point_supports: bool }
pub enum SizeSource { Point { at: [f64; 2], size: f64, radius: Option<f64> }, Segment { a: [f64; 2], b: [f64; 2], size: f64, radius: Option<f64> } }
pub struct MeshControls { pub order: ElementOrder, pub size: f64, pub min_size: f64, pub max_size: f64, pub growth_rate: f64, pub min_angle_deg: f64, pub max_elements: usize, pub smoothing_iterations: u32, pub singularities: SingularityControls, pub sources: Vec<SizeSource>, pub load_points: Vec<[f64; 2]>, pub support_points: Vec<[f64; 2]> }
pub enum SingularityKind { ReentrantCorner { angle_deg: f64 }, PointLoad, PointSupport }
pub struct Singularity { pub at: [f64; 2], pub kind: SingularityKind, pub size: f64 }
pub struct MeshOutcome { /* existing mesh type + */ pub quality: QualityReport, pub singularities: Vec<Singularity>, pub truncated: bool }
pub fn mesh_domain(domain: &PlanarDomain, controls: &MeshControls) -> Result<MeshOutcome, MeshError>;
```

`MeshControls::default()` matches the schema defaults.

## Workstreams

1. Engine mesher: size field, Ruppert refinement, grading, budget, smoothing, singularity detection, Tri6 midside nodes. Lives in `M/🕸️mesh`.
2. Engine accuracy: solver settings, residual gate, production PCG, plane strain, Tri6 assembly, principal stresses, ZZ recovery, element error indicators, adaptive driver. Lives in `M/🧮️analyses`, `M/⚖️static` and `M/🔢️sparse`.
3. Artifacts: schema, Rust types and commands (`set-mesh-settings`, `add-mesh-size`, `remove-mesh-size`, `set-analysis-settings` extended) for 2D and 3D; wiring into `build_nodes_and_elements` and `triangulate_solid`.
4. UI: mesh settings panel, mesh-quality and singularity readouts, error contour.
5. Verification: native tests with third-party cross-checks, then the browser matrix.
