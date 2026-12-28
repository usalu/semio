# Static part cache integrity recovery

A focused route reproduction seeded a same-length corrupt cached response under the valid SHA-256 address. Before the fix it returned corrupt bytes, with zero network fetches and zero evictions.

Both boot and routed reads now use the same bounded size and SHA-256 validation as network reads. Invalid cached entries are removed before network recovery; valid entries retain response status and headers. Cache read cancellation cancels its stream without treating an aborted read as corruption. Boot retains its existing deduplicated part queue and progress behavior.

Lightweight verification loaded the actual transpiled route module, checked the neutral fixture digest against the independent @noble/hashes SHA-256 implementation, and exercised a corrupted cached part through the route: correct bytes were returned twice with one eviction and one network fetch. An in-flight cache read was cancelled, its reader was cancelled, and its cache entry was not evicted. TypeScript transpilation reported no syntax diagnostics for the two runtime files and the new test.

The full Bun test runner and browser tests were not run because the native build is memory constrained; the focused regression test is 🌐️static-site/🧪️tests/cache.test.ts. Valid cache hits necessarily read and hash each part before use; large warm starts should be measured in the mounted acceptance run.

All five authored regression cases also passed in a lightweight Node harness using the transpiled actual test and route files, the installed @noble/hashes oracle, and a minimal bun:test assertion shim. This is not a substitute for running the Bun test target.

The repository-managed Bun run subsequently passed all five cache tests and 16 assertions (`20261227T085314885Z-90806-5dcnom`). No mounted browser result yet.
