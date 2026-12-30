# Reconstruction test targets

The engine package owns the realistic-capture integration target. It reuses the synthetic-scene fixture in place, retains its fixture paths and assertions, and calls the public engine bridge. The reconstruction package owns the exact-surface integration target, using its public camera, dense, mesh and reconstruction APIs. Private-state unit tests remain mounted in their owning library.

Offline Cargo metadata accepted both manifests. Fixture paths in realistic-capture and synthetic-scene were checked. No Rust compilation or test execution was attempted because a cold build was prohibited while the release build and disk limits were in effect.

A targeted repo limits check no longer reported the engine target over limit; it still reported the reconstruction test closure at 5,069 active lines (limit 4,000) and 276,254 physical bytes (limit 262,144). The remaining oversized closure needs a production module split or a deliberately designed public test boundary.
