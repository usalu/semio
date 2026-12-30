# Instance archive-reference boundary

The captured instance app exceeded its 262,144-byte source limit in both the production library (268,113 bytes) and test closure (283,784 bytes). The portable archive and current byte-reference receipt logic, its query helpers, its two test files and three JSON fixtures now live in the `semio-plugin-document-references` leaf under `🔌️plugin/🗃️document/📚️references`. The app imports the same operations from that leaf. The workspace and instance app manifests declare the new package; `Cargo.lock` still needs the coordinated lock synchronization.

Direct `limitsMeasureCrateV1` measurements after the split reported no excess:

| Package and closure | Physical bytes | Active lines | Physical files |
| --- | ---: | ---: | ---: |
| Instance app, native lib-test peak | 259,604 | 3,344 | 15 |
| Instance app, native lib | 254,058 | 3,212 | 13 |
| Instance app, WASI lib | 254,058 | 3,212 | 13 |
| Document references, native lib-test peak | 24,163 | 452 | 3 |
| Document references, native lib | 14,038 | 273 | 1 |
| Document references, WASI lib | 14,038 | 273 | 1 |

A read-only traversal of all local production and build dependency edges from the new leaf examined 313 manifests and found no path back to the instance app. Including transitive development dependencies does produce a route through existing kernel/store test dependencies back to the app; Cargo test resolution must still be verified. No compiler or test was run for this split. The moved tests use `🧪️archive-byte-references.rs`, `🧪️archive-member-byte-references.rs`, `🧪️archive-transition.json`, `🧪️archive-load-envelope.json` and `🧪️current-byte-references.json` beside the leaf source.

SHA-256 at the measurement:

- Workspace `Cargo.toml`: `8a6982b29ba913ab67ea90b194e999e4e816ebfdcfe9f12c464747bcb66b9876`
- Instance app manifest: `873fbaee82a62e219e5f69d995df573869bcf69a54a14360217b3bd8d10df2ff`
- Instance app implementation: `46b7c56c13f50ba7432e7a2eaa7a45826af9c47c94a966a2f1d670498aada226`
- Document references manifest: `99a48d3e4b6a11d5e05dd5b661b541908d8a836ee392725db895a1f8feaf996c`
- Document references implementation: `dfec15eefc406b51eb1a5bbd7339d28752263436d7356ba56bf79b8029fc5a16`
