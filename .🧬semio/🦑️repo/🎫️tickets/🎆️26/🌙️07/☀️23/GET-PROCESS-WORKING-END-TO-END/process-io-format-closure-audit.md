# Process3D IO Format Closure

In the `wnmKR1J` unit graph, Process3D IO used the glTF umbrella exclusively for `formats()`. Removing that edge from graph reachability excludes 41 units, before accounting for the new narrow owner. This is a unit-graph result, not a measured disk saving. JSON, TXT, and binary remain reachable through other edges.

A glTF-owned formats crate now owns the original schema-derived format function and strict constraint validation. The glTF artifact reexports its existing API; Process3D IO depends on the narrower owner. A neutral descriptor fixture and serde_json check cover all returned fields. Governed tests and build remain pending.

| Direct edge | Production use | Units exclusively reachable through IO edge in original graph |
| --- | --- | ---: |
| glTF | Format descriptors | 41 |
| OBJ | Format descriptors | 6 |
| STL | Format descriptors | 6 |
| STEP | Descriptors, import/export geometry and unit interpretation | 0 |
| JSON | Snapshot and document schema | 0 |
| Framework | DslValue and GLB mesh codecs | 0 |

Counts do not predict realized storage; no other edges were changed.

Locked offline Cargo metadata passed without compilation for the glTF workspace (`20261220T122500142Z-412-v1ptaz`) and Process3D workspace (`20261220T122503553Z-528-5mngpb`). All touched code, test, fixture and manifest paths resolve; the longest inspected absolute path is 141 Unicode code points and 199 UTF-8 bytes. An independent JSON comparison of both complete fixture rows against the definition and localized descriptor passed. These checks do not replace the Rust fixture test or governed build.
