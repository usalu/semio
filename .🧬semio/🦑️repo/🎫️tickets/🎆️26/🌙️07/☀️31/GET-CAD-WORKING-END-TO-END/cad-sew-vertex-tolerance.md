# CAD Sewing Vertex Tolerance

The public CAD geometry reconstruction calls `kernel.sew_faces` with a 0.01 tolerance. Its vertex deduplicator previously equated rounded voxel keys with geometric proximity: points 0.49 and 0.51 at tolerance 1 were assigned different vertices even though their separation is 0.02, and same-voxel opposite corners could be farther apart than the tolerance yet merged. The actual extracted production helper failed the first neutral vector before the change.

The helper now uses floor-based cells, searches their 27 neighbors, tests actual Euclidean distance against the tolerance, and retains multiple distinct vertices in each cell. The insertion and search order are deterministic. This is a geometric vertex matching correction only: it does not address sewing closed-shell validation, face orientation, curved-edge preservation or transitive clustering. The additional index holds one small per-cell vertex list; no runtime dependency was added.

Six schema-backed language-neutral vectors cover adjacent cells, diagonal rejection, exact tolerance including crossing zero, and separate representatives in one floor cell. Ajv validates their closed schema; SQLite independently checks squared distances. A pinned standalone Rust harness compiles the exact current production helper with small Body/point stubs and executes those vectors plus an additional three-point multiple-representative case. The real owner tests also consume the same vectors and exercise `sew_faces` on two nearby quads, but those native tests were not compiled or run. The harness does not prove complete BRep topology or a CAD browser round trip.

Light commands from the repository root:

```sh
repo tools exec --light python -- -B '.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️07/☀️31/GET-CAD-WORKING-END-TO-END/test-sew-tolerance.py'
repo tools exec --light bun -- test './🧰️framework/🔨️modules/🧊️3d/📐️brep/🛠️operations/🧵️sew/🧪️tests/🔬️vertex-tolerance.test.ts'
```

Both passed; scoped `git diff --check` passed. Native Cargo and browser were not launched.

## Source-bound native result

The normal Repo Cargo run for `semio-framework-3d-brep-construction` finished with exit 0 on sha256:23e8b410e3eedea7cecc6c90033b6f81fb9a6e6597a84ac60e8f5e8d33ebb97c. The held and final source bindings matched. The five scoped files still matched the live tree at completion. Three exact tests passed with no failures or ignores.

- `sew::tests::sew_faces_joins_nearby_vertices_across_cells`
- `sew::tests::sew_vertex_cell_preserves_multiple_representatives`
- `sew::tests::sew_vertex_tolerance_vectors`

The Repo run reported 143 compiler units offloaded. Scheduler job `aa470d2d-c912-4488-9c35-7ea876db0a58` is terminal `ok`. The current evidence is in `🗑️generated/cad-mesh-sew-source-bound-receipt.json` and the matching named Cargo output. Import, browser and platform proof remain separate requirements.
