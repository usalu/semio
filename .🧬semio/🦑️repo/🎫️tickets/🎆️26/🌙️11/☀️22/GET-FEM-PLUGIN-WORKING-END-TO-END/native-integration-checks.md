# Native FEM Integration Checks

- `repo cargo` stalled without an admission message; `repo tools exec cargo` admitted but replaced the Rust compiler with a TypeScript ingress, failing with Windows error 193.
- Direct Cargo fallback with Rust compiler and wrapper environment overrides: locked offline FEM receiving and SQLite library tests passed. Receiving contains zero library tests; SQLite projection contains seven passing tests.
- Bridge locked offline initially refused its stale lockfile. Full offline Cargo metadata updated its dependency graph, adding the local snapshot-read-registry package and updating FEM dependency edges. Native bridge retries then encountered shared Rust API drift and resumed after the relevant repairs. The fresh production bridge built successfully after the playback schema repair. `fem-inventory-oracle.ts` verified exact schema equality for all 39 document mutations in each of 2D and 3D and for the one 2D Results transient mutation.
- No FEM-specific Hub registration test was found under Hub tests by searching for FEM.
