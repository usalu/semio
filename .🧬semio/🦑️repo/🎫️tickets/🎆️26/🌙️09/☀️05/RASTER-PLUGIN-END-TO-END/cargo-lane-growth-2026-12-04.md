# Direct Cargo Lane Growth

A direct Cargo stream or capture returned its failed execution after in-place disk-full retries, even when the lane-full report had proven that the reusable pooled image could grow. The outer image relief only retries thrown out-of-space errors, so it could not retire and reacquire that lane.

The Cargo launcher now emits a typed ENOSPC signal after the in-place retries only if the failed execution is full, the request uses a shared non-fresh lane, the lane exists, the reported verdict proves growth, and the existing relief retry budget remains. Existing cleanup unwinds the compiler and lane before the outer relief retries. The last retry and capped, unknown, isolated, fresh and non-full cases consume the original execution result while its lane is held. Cancellation is checked before signaling and during relief.

Changed files:

- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🦀️cargo/🚪️launcher/🟦️.ts`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🦀️cargo/📥️dependencies/🧪️tests/📥️consumption/🟦️.ts`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🦀️cargo/📥️dependencies/🧪️tests/📥️consumption/cargo-growth.json`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🦀️cargo/📥️dependencies/🧪️tests/📥️consumption/cargo-growth-lifecycle.json`

The focused consumption suite passed 10 tests and 291 assertions. The neutral decision table is checked against SQLite; lifecycle fixtures cover release before retry, bounded exhaustion, capped failure, and cancellation; an additional test uses the real image-relief implementation. Existing WASM extraction fixtures needed the current owner’s `isAbsolute` binding. The launcher passed Bun syntax transpilation. No real full-image build was run while other builds occupied capacity.
