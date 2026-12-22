# glTF formats dependency

The active 55089add6256 Wasm build failed E0432 in semio-s-artifact-stdio-gltf: its root reexports semio_s_artifact_stdio_gltf_formats but its package manifest lacked the direct dependency. The schema-derived formats provider exists, supplies the named exports, and is already a glTF workspace member. Added its direct relative path to the artifact package manifest without changing the source API.

Of the nine checked-in locks that contain the glTF package, seven already had both the edge and provider. Hub lacked only the edge; fixture-sweep lacked both the edge and the exact 0.1.0 provider block. Settled just those blocks. Python tomllib independently parsed both changed locks and confirmed the expected direct edge and provider dependency list (run 20261221T014738344Z-51273-qqeyj4).

The neutral JSON fixture drove Bun TOML and Python tomllib tests. Both failed before the manifest patch, then passed (20261221T014731906Z-51053-4m87vo and 20261221T014731896Z-51052-z2jiw4). Actual Wasm compilation has not been rerun; the active source cut is immutable and requires a fresh normal capture. No Cargo build was started.
