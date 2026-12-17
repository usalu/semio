# Explicit lock flags in native Cargo

The native lane hook now reads Cargo flags up to Cargo's own argument delimiter. Standalone `--locked` and `--frozen` leave lock enforcement to Cargo and skip the Repo lock owner that repairs and updates a lock. A locked online compile can resolve its dependencies through its original Cargo invocation. The default route continues to refresh the lock against the same manifest and source roots.

An offline or frozen child still receives the registry fill preparation. The registry owner observes the lock and can run only `cargo fetch --locked` for missing archives when the actual network grant permits it. The contents of Cargo's forwarded argument tail do not affect either preparation. Existing source receipt and checkout selection remain in effect.

Run `20261217T002500793Z-8584-1r5cte` compiled the exact live lock-dispatch functions in a standalone Rust test with recorded effects. All 12 portable cases matched independent Ajv validation and the production dispatch. The test also proved that a cancelled mutable refresh prevents registry preparation. It used the [ticket proof](native-cargo-lock-preparation-proof.cjs) and required neither Cargo nor network access. No retained checkout or mounted store was opened for mutation.
