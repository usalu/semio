# Paged test helper SHA-256 dependency

The ISO native producer failed with E0433 because the restored `load_paged_document` seals the archive using `semio_framework_hash::Sha256::digest`, but the `semio-plugin-testing-laws` manifest omitted that crate. The receiving ingress uses the same local SHA-256 implementation. No public binary digest reexport was found in the framework; the repo MCP hex export is not the seal type.

Added the local `🔏️hash` path dependency to the testing-laws manifest under an exact live-byte guard. Manifest SHA-256 before: `76fe7262271570fb2b1d9c9d0345d5f9e7178c00dcfdb645e69cc5c96d8e3455`; after: `60d6f211fdfdeb902df8ce9df6feb8fc3a42858f904245c3c3b4b51f2276458d`. The target package has no runtime dependencies. The helper’s protocol and store names alias the existing `semio-os-kernel` dependency; job and instance-stores are also declared.

`repo limits --strict` reports a missing lock edge for this new dependency and recommends the maintained Cargo generate-lockfile ingress. The hash package already appears in the ISO and EN lockfiles, but their testing-laws records omit the edge. Lockfiles have not been edited and type checking remains pending.

Under an all-file preflight and per-file live-byte guards, 130 existing lock records received exactly the `semio-framework-hash` dependency edge. Every target already had one unambiguous hash package record; the EN1993, ISO16757, Norm and root locks are included. A post-write inventory checked 131 entries with no missing edge. `repo limits --strict` on the testing-laws manifest now passes with nothing near or over. Native type checking remains pending.

Independent Python `tomllib` parsing verified all 131 discovered testing-laws records contain exactly one hash package and one hash dependency edge (run `20261212T071300644Z-32893-tnc0b9`).
