# WASM closure preflight

No supported complete Rust source-mount preflight before descriptor emitter compilation was established. Managed `repo cargo --store=shared --configuration=release -- metadata ...` resolves Cargo metadata, but Cargo metadata does not parse every Rust `mod`, cfg-dependent declaration or macro expansion. The existing scoped literal path audit is a useful early signal, not complete closure proof. No metadata or build was run.

The retained emitter prerequisite checks its original source and Cargo observations against the selected source root and reuses a matching publication automatically. The 32bee emitter can therefore be reused only if that check accepts the fresh held cut; a fix outside its input closure may permit reuse, but publication and toolchain custody must still pass. No manual copying or weakened source check is warranted.
