# 🧊️ `s.nest.nest3d` frozen schema (nest-artifact-3d)

mm, kg, z-up. JSON camelCase. Id-keyed collections in canonical ascending id order; placements ordered by (partId, copy).

```
Nest3dSnapshot { parts: [Part3d], containers: [Container3d], rules: Rules3d, placements: [Placement3d] }

Part3d { id, label?, shape: Shape3d, quantity: u32, priority: i32, value: f64, mass: f64, centreOfMass?: [f64;3],
  orientation: Orientation3d, stackable: bool, maxLoad?: f64 (kg), fragile: bool, group?: String, unloadOrder?: u32,
  clearance?: f64, allowedContainerIds: [String] (empty = all), material?: String, color?: {r,g,b,a} }
Shape3d (tag "kind"): box {width,depth,height} | mesh {positions:[f64] xyz, indices:[u32]} | meshChild {child: ArtifactChild<SemioMeshSnapshot>}
Orientation3d: "Fixed" | "Upright" | "Quarter" | {"List":{"quaternions":[[x,y,z,w]]}} | "Free"
Container3d { id, label?, shape: ContainerShape3d, obstacles: [Obstacle{id,x,y,z,width,depth,height}], quantity: u32, cost: f64,
  maxMass?: f64, wallClearance: f64, loadingSide: "PlusX"|"MinusX"|"PlusY"|"MinusY"|"Top", material?: String }
ContainerShape3d (tag "kind"): box {width,depth,height} | cylinder {radius,height} | mesh {positions,indices} | meshChild {child}
Rules3d { clearance: f64, objective: "MinimiseExtent"(=height)|"MinimiseCount"|"MinimiseCost"|"MaximiseValue",
  minSupportRatio: f64 0..1, gravity: bool, balance?: {maxOffsetX,maxOffsetY}, lifoUnload: bool, noInterlocking: bool,
  cavityNesting: bool, workLimit?: u64, seed: u64 }
Placement3d { partId, copy: u32, containerId, containerCopy: u32, pose: {x,y,z,qx,qy,qz,qw}, pinned: bool }
```

Pose: world = rotate(q, local) + (x,y,z). Box local frame: min corner at origin. Mesh local frame: as authored. Container origin: floor min corner (cylinder: floor centre at (radius,radius)).
Copy index is 0-based; placement key is (partId, copy).

## Mutations (kebab; exact inverses)
create-part, delete-part, change-part (full record), create-container, delete-container, change-container (full record), change-rules (full record),
move-placements (upsert a list by (partId,copy); one history entry), set-placements (replace whole list; accept-run), pin-placements, unpin-placements, unplace-placements (keys [{partId,copy}]), replace-content (whole snapshot; import).
delete-part, delete-container, and change-part / change-container that lower `quantity` drop the dependent placements (lowered quantity: rows whose copy / containerCopy index no longer exists).
Their inverse, and the inverse of unplace-placements, is the create/change back plus `move-placements` with exactly the removed rows (never `set-placements`, so other users' later moves survive).
`set-placements` is only for accept-run and its own inverse.

## Open: meshChild hydration
A child reachable only through a nested list may never be hydrated by the host (wfc template note). `meshChild` must be proven to load and display, or replaced.

## Inference
`s.nest.nest3d.solve`; windows `layout, parts, containers, report`; tools `nest, transform, pin, add-part, add-container, measure`.
