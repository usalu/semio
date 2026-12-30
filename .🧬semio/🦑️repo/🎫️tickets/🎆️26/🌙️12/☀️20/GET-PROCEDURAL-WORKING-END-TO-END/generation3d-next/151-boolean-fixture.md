# 151: fixture and laws of the stepped booleans (P10)

Files: `…/🔀️boolean/🧪️tests/🧫️fixtures/booleans-stepped/🔣️.json`, `…/🧪️tests/🔬️stepped/🟦️.test.ts`, `…/⚙️engine/🧪️tests/🔀️booleans/🦀️.rs`, its module line in `⚙️engine/🔀️boolean-transform-and-copy/🦀️.rs`.

Verdicts: the oracle passed under Node 24 with manifold-3d (all 11 cases, 3 variants). The Rust tests are neither compiled nor run; being test-first, some may fail until P4–P8 land.

Not covered (no engine API yet, belongs with P7/P9): unit law, memory receipts and grant below quote, failure mid-run, marching-pair step count, cancel inside a compound. Direct and retained are compared by volume, area and face/edge/vertex counts, not the full snapshot with ids.

Review: the analytic values (coplanar cut area 22; crossing cylinders union area 20π−16; chain area 69.5+2π); the planar tolerance 1e-6 for the far and small variants (design: 1e-9); that cancelling before `result-publication` leaves every arena count unchanged.
