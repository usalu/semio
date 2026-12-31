# Frozen Writer artifact lock audit

The active frozen resolver `20261230T160755434Z-88724-v4z5k0` completed workspace 3/254, `✏️s/🔌️plugins/✒️writer/🗿️artifacts/✒️writer`, with child `20261230T182916754Z-88997-bf6w9l` exit 0. Cargo contacted crates.io and reported two newly locked local packages. The physical overlay is `/Users/ueli/.l/5512/pool-0`; the retained base is `/Users/ueli/.l/3f08/c/11ee309f406c`.

The frozen base `Cargo.lock` has SHA-256 `19c4111b682877e67bc092f18ecd6ee22c639f4efa9deefeacc67c70f4ec0cef`, matching the retained checkout's `.snapshot.rows` entry. The current physical overlay file has SHA-256 `60f8595ebe8fc830c844fb00d9903164a4c2d50015aea499c0c6ded1c02040bc`. Parsed TOML comparison gives 1,317 to 1,319 package records: two additions, no removals and three changed dependency lists. All 303 registry package records, including source and checksum, and non-package lock metadata are unchanged. Registry contact does not prove offline reproducibility.

The local additions are `semio-plugin-decl-media-ingress` and `semio-s-artifact-stdio-pdf-page-drawing`. `semio-os-store-engine-derived` adds `semio-framework-replication-ids`. `semio-plugin-decl-media` replaces direct hash, replication-command-ingress and value-persistent edges with its media-ingress edge. `semio-s-artifact-stdio-pdf-mut-family-11` adds framework-deflate and PDF page-drawing edges. Their reviewed manifest custody is documented in [the Writer bridge audit](bim-native-writer-lock-audit-1830.md); these are the same local graph changes in a distinct workspace lock.

The resolver has advanced to workspace 4/254, `✏️s/🔌️plugins/➗️mathematical/🏭️bridge`, child `20261230T192831027Z-46357-8fbtor`, PID 46357. The live process ancestry is 46357 → 88734 → 88724. The priority monitor reported promoting its exact request `2ee9a4e4c0e9822108a3e4d01c25a13d`; the capacity ledger independently showed it waiting at top priority for a 512 MB tool-query grant. No additional resolver or monitor was started.

This is one mutable overlay result, not a sealed stage or complete native lock closure. No compiler or release readiness follows from it.
