# CAD workspace lock dependency correction

The four CAD extension lockfiles had an extra `semio-framework-value-native-decoding-loan` dependency in the `semio-framework-dsl-record-receiving-owned` package. The live package Cargo.toml declares eight direct dependencies and does not declare this one. The earlier verified source-0bd78481 snapshot likewise has the eight-edge row. Each live row was corrected by removing only that line; TOML parsing verified the resulting dependency set equals the manifest in all four files.

A recently active dependency sync may have published data from an older source view, but the writer has not been identified and causation is unproven. A later source cut and end-to-end build must confirm persistence.
