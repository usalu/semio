# Norm project identity

Graph run 20261229T161954082Z-72729-e14dn0 reported two project manifests with the same explicit Build project name `@semio-tech/norm-plugin`: the Rust owner and the TypeScript roster-wide script owner. They have distinct roots and target implementations. Rust retains the original project name, including the existing mutation taxonomy parity reference. The TypeScript project is now `@semio-tech/norm-plugin-ts`, following the Hub TypeScript project suffix convention; plugin IDs and package imports are untouched.

The SQLite unique-name check failed before the edit in 20261229T163700873Z-37258-b6cyz7. Afterward, 20261229T163713199Z-39157-5ygfcy independently loaded 126 Hub project manifests, confirmed eight Norm project names, and found no Hub collision involving Norm. This is a manifest proof, not a complete repository graph or build. No duplicate graph run was started.
