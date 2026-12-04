# Exact Source Snapshot Reuse

Unchanged capture verifies the physical roster and every source fingerprint, then retains the existing closed lane manifest byte for byte. It opens the mutation marker immediately before changing the lane. An interrupted read leaves the previous closed manifest available. The capture now updates the parsed rows in place and hashes them in the existing path order. The execution manifest hashes the exact text it writes and reuses the same immutable cut through admission and verdict. The snapshot keeps owned symlink leaves while thawing obsolete heavy-member links.

The journal-backed path waits for the recorded Cargo manifest to materialize locally. When the resolved workspace roots change, the ordinary capture invalidates the narrow journal projection and runs the full native listing immediately. A materialized Cargo annotation change with the same roots stays incremental. Pending journal events survive the full listing. The local resident watcher has exclusions, including private Python environment and bytecode directory names that the snapshot policy can capture. Full-listing verification remains the authority for a local capture without an applicable journal.

## Verification

- The retained native inventory fixture checked an unchanged manifest's bytes and inode, interrupted verification before mutation, preserved an owned link directly under a Rust root, and compared the materialized files and raw fingerprints with the existing TypeScript and independent Python oracles.
- The journal fixture staged an unmaterialized remote Cargo update, proved it stayed pending, materialized it, and verified that the newly reached package entered the lane. It also checked that a Cargo annotation with the same roster kept the journal path.
- The warm public tracked typecheck passed with zero diagnostics and verified all eight used files. It took 17.18 seconds total, including 13.20 seconds of capture, 77 incremental copies and two complete native listings of 180,186 files. The scans took 3.36 and 6.26 seconds. This run observed a moving shared checkout. The previous tracked sample was 17.24 seconds on a different cut. The unchanged-lane read-only behavior was verified in the isolated fixture. [Earlier native scanner measurements](native-source-snapshot-inventory.md)

## Captured Launch Authority

The journal acquisition pins each root or digest lane's own manifest while holding the base and lane custody. An older lane can continue using its exact cut while another lane advances the base. The ownership scan and post-run verdict use that lane cut. Ordinary lane pruning leaves the persistent base to its own lifecycle.

An entry located inside the checkout must exist inside the physical snapshot and match its admitted content hash before the child starts. Fresh root mode also requires successful publication of its execution manifest. Separate fixture cases exercise a missing captured entry and a refused execution manifest publication, and confirm the lane is available after refusal.

The installed optimized frontend passed the actual warmed tracked typecheck in 12.44 seconds, including 10.10 seconds of capture. The two native scans of 180,196 paths took 2.73 and 2.72 seconds. The command admitted the captured build door, emitted zero errors, and verified all eight used files against the live tree. It copied 68 changed paths and removed none. This macOS sample and the prior moving-checkout measurements had different live cuts.

The installed optimized executable had SHA-256 267c2dfe8b1320071a74117e6231c75d953a851fc4d380bd62c1a8a3a3eff69b. The completed snapshot, inventory, journal, execution-manifest and frozen-verdict suites passed 74 tests with 402 assertions.
