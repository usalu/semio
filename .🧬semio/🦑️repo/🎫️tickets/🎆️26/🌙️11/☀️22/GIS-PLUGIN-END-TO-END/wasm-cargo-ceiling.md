# Wasm Cargo Ceiling

The browser Wasm producer now limits its requested compiler capacity to a positive, safe integer `CARGO_BUILD_JOBS` when lower than its normal host maximum. The same ceiling limits the Cargo job count calculated from its grant and remote light slots. Existing inherited jobserver flags remain unchanged, and an absent or invalid ceiling preserves the prior calculation. Environment values only reduce the authenticated capacity request.

The language-neutral JSON cases cover absent, lower, higher, zero, malformed and unsafe values. The test compares the result with SQLite `min` and checks that the producer uses the restriction in admission and Cargo configuration. Before the implementation the focused test failed because the restriction was absent; after it, `repo tools exec bun -- test ./🧰️framework/🔨️modules/🏃️process/📦️artifacts/🕸️wasm-build/🧪️tests/🎰️parallelism/🟦️.ts` passed (1 test, 18 assertions). `repo test-file` and `repo typecheck` stalled while capturing a source snapshot under current resource pressure and were cancelled; the registered Bun test was the low-memory fallback.

A capped retry can set `CARGO_BUILD_JOBS=1` in the environment of the normal launcher, provided that environment reaches the Wasm producer; launcher propagation is being checked separately. No active build was started or stopped by this work.
