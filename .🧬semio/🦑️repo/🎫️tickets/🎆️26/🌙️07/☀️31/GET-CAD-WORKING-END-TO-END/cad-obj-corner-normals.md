# OBJ Corner Normals

The direct mesh OBJ decoder treated normal records as if their indices always matched vertex indices and ignored the normal component in face corner references. A real valid triangle with `f 1//2 2//2 3//2`, a negative-Z first normal and positive-Z second normal produced a negative-Z normal on its first corner. Three.js OBJLoader independently produced the declared positive-Z normal for all corners. The BRep mesh import cursor uses its first corner normal when deciding whether to reverse each face, so this mismatch can change imported topology even though the OBJ face winding is valid. The exported retained OBJ decoder separately follows face positions and ignores normal records.

The direct parser now resolves position and optional normal indices independently, including negative relative normal indices, and remaps each unique position/normal pair into the single-index mesh representation. A shared geometric position is duplicated only when different corner normal identities require it. Missing normal references use the existing computed-normal fallback; invalid position or normal references return an error before indexing. The parser reuses its positions and output index vector and allocates no normal-index side vector or remap table when no face supplies a normal. With face normals, it temporarily holds one optional normal index per output corner and, for complete normals, a map of distinct position/normal pairs. CAD picker input has an existing 8 MiB raw-file limit and factor-24 admission estimate, but there is no proof that every subsequent importer allocation fits that estimate; no full-load measurement was made.

Three schema-backed neutral vectors exercise a different explicit normal index, a shared geometric vertex with two face normals, and negative normal indices. The actual current parser, extracted unchanged into a pinned standalone Rust harness with a minimal mesh type, failed the first vector before the fix and passed afterward. The same harness checks no-normal face positions and indices plus mixed-normal geometry and invalid-index refusal; its no-normal compute method is a stub and does not establish computed normals. Ajv validated the corpus and Three.js OBJLoader independently matched every expanded position and normal. Both modified Rust files parsed. The owning Rust laws include the real computed-normal case, but the full Cargo tests, BRep topology path, fresh component and managed browser have not run. No current-source browser or mounted verdict is claimed.

Light verification from the repository root (`<ticket>` is this note’s directory):

```sh
repo tools exec --light python -- -B <ticket>/test-obj-normal-witness.py
repo tools exec --light bun -- <ticket>/test-obj-normal-oracle.ts
```

The relevant later owning package selection is `repo cargo --store=shared --configuration=prototype --parallelism=1 -- test --manifest-path "🧰️framework/🔨️modules/🏗️mesh-engine/📦️packages/🦀️rust/Cargo.toml" -p semio-framework-mesh-engine obj_`. This was not launched.

## Mixed corner normals and native topology coverage

An additional neutral case mixes a face with explicit negative-Z normals and a positive-Z face without explicit normals at a shared position. The previous mixed-input fallback computed normals for the entire mesh and lost the explicit corner normals. The source-bound harness now executes the actual MeshData normal computation as well as the actual parser. The mixed case reproduced the discarded normals before the change. Explicit corners now keep their declared normal, while corners without normals retain their computed vertex normal. Fully unannotated meshes still use the original computed-normal path. The current Rust harness and independent Ajv and Three.js OBJLoader checks pass all four vectors.

The BRep unit suite also has a real import-to-body law that reuses the indexed-normal vector, imports its triangle into an open shell, and checks its oriented planar face against the independently validated normal. The pinned Rust parser accepted that unit source. Neither the owning Cargo law nor the BRep law has executed yet.

The exact OBJ and BRep Cargo scopes are armed as 75532 and 75531, respectively, and wait for Stdio, paid CAD and authenticated Hub priority owners. The BRep scope includes the two actual STL prefix laws and existing STL import case. Both scopes require all expected names, a held source witness and unchanged scoped sources. The control-suite tests pass. No heavy geometry run has been dispatched.
