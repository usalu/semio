# 🪜️ 181: stepped import and export

Listed after 180. Nothing compiled or run; `apply-all.sh --check` passes, edited Rust parses.

## Found before writing
The certified retained jobs already stream STEP, STL and OBJ for what they accept. The direct road behind them (170) was one call. Reused: `TessellationJob`, `BinaryStlWriter`, `BinaryStlReader`, `MeshImportCursor`. Not reused: `MeshTextExport` (writes other bytes), `StepSolidDecode` and `StepWrite` (accept less).

## Changed
All eight (`brep.io` export and import of STEP, STL, OBJ, DWG) are stages in `🛟️direct-route/📂️exchange`; the direct evaluate drains them. Kernel functions (`export_step`, `import_step_solid`, `write_step`, `read_step`, `import_stl`, `import_obj`, `mesh_to_obj`, `mesh_from_obj`) drain the same steppers. New testkit guard `direct_routes_only`.

## Still one call inside a turn (none of the operators stays whole)
- STEP entity parse (one text pass) and the closing header assembly.
- STEP and mesh publication into the live model (merge; imports stay private until then, so cancel leaves nothing).
- DWG codec encode and decode (third-party format crate has no cursor).
- `compute_normals` after an OBJ parse.
- The answer is one value, not paged.

## Reviewer, please check
Compile (brep engine, mesh-io, mesh engine, STEP geometry, flow brep, both DWG crates); `Stages: Send` for the new states; `StepTextWrite` entity numbering against the removed `write_solid`; `StepBuild` order against the removed `build_shell`; `export_shape`/`import_shape` for an open mesh (shell); progress never going back; DWG box volume in the new test; output receipt of large texts against the turn grant.

## Tests
`cargo test --test direct-route` (brep tests; `exchange_is_stepped_…`, table `🔣️route-exchange.json`), `bun test 🪜️stepped-exchange.test.ts`, STEP geometry, mesh engine and mesh-io unit tests.
