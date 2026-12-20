# Store Test Prelude Continuation Dependency

The Store test prelude directly references the native decoding continuation crate, but its Cargo manifest and lock package lacked that edge. Added the exact existing local dependency and matching Cargo.lock edge. The managed Bun TOML oracle `STORE-TEST-PRELUDE-CONTINUATION-ORACLE.mjs` passed, confirming the target package identity and exactly one consumer lock edge and target package entry. Cargo compilation was not run.
