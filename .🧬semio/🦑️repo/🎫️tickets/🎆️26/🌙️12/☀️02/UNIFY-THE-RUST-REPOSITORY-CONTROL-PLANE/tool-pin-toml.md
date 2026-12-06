# Toolchain selection from TOML

The public Cargo gate selected beta on macOS when a valid file specified beta in a separate table and stable in the toolchain table. The frozen predecessor `f30f9c1c38e8` exposed the wrong value inside the supervised child. The same failure reproduced in the portable Rust unit test.

Inventory and Cargo admission now share the framework TOML parser. It resolves the requested table and requires a string value. This handles comments on headers, quoted keys, dotted assignments and Unicode escapes, and excludes unrelated fields, duplicate definitions, dates and booleans. Named and dated rustup channels retain their platform suffix behavior. Inventory distinguishes a present empty string from a missing field.

The corrected macOS executable `0d2dfb02c5c718ff409c4a16631787aadad96e3be4b60b24d643df86020a95c5` passed all 14 public captured Cargo runs. A registered external child reported its actual RUSTUP_TOOLCHAIN, which matched Python tomllib every time. Each run retired its grant. Ten further public ledger checks and the focused inventory, request and parser unit suites passed. These public probes used one macOS host and a controlled external child. [Public oracle](verify-cargo-pin-public.py) · [Exact output](🗑️generated/routes/cargo-pins-0d2dfb02c5c7.json) · [Rust source set](tool-pin-rust-materials.txt)

## Independent public inventory comparison

The independently authored [public inventory verifier](verify-tools-list-cargo-pin.py) exercised isolated physical roots and used Python `tomllib` as oracle. Frozen `0d2dfb02c5c7` matched eight Cargo pin cases, including commented table/quoted key, dotted and escaped keys, unrelated/top-level values, duplicate invalid TOML and boolean values. Predecessor `3af9ca5c4436` actually returned null for the valid commented/quoted, dotted and escaped forms, and returned `stable` for invalid duplicate-key TOML. Both languages were exercised by alternating cases. No Cargo process was run. Exact hashes, profiles and rows are in `🗑️generated/routes/tools-list-cargo-pin.json`; [separate scope note](cargo-tools-list-pin-proof.md).
