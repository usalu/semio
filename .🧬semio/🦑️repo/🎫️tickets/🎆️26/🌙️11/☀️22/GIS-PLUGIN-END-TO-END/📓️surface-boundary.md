# Surface Source Boundary

The held Hub snapshot reported 266,077 bytes across 11 source files against a 262,144-byte ceiling. The surface root includes natural-file and clipboard source from sibling directories, so a directory-only count misses 53,863 live bytes. Immediately before extraction, the live 11-file module graph contained 266,437 bytes.

The child-row source is independent of surface internals and already owns a JSON law fixture with Rust tests. It is now the library root of `semio-plugin-decl-child-row`; the surface reexports its public definitions. The source and fixture remain in their original domain location. The live surface graph now contains 10 files and 236,760 bytes, leaving 25,384 bytes of headroom. The ceiling remains unchanged.

`repo limits` reports zero over-limit findings for the surface tree and confirms the lockfile edges. The lockfile contains only the new package and its surface dependency. `repo cargo --store=shared --configuration=prototype -- generate-lockfile --manifest-path ./Cargo.toml` was cancelled during source admission by the host warden under memory pressure, so Cargo resolution and the existing child-row tests still require a coordinated run when capacity is available.

A byte comparison found the child-row implementation and its neutral JSON fixture identical to the held snapshot. An independent SQLite oracle reproduced all four query case outcomes and five lifecycle fields in that fixture. The oracle validates the expected cases and the source comparison verifies this extraction left their Rust implementation unchanged. The Rust suite still needs an execution result with the new crate. A separate bounded Cargo metadata attempt timed out while the host was busy.
