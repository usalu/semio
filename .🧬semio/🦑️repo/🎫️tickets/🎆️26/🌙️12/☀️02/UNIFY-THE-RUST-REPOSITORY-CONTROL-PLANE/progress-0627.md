# Control plane progress at 06:27 CET on 5 December

## Delivered

Installed macOS release `b46da09fb5dbdaf5` passed 11 planner and 18 interface checks. A rotated launcher benchmark measured 17.3 ms for help and 18.7 ms for version. Under higher load a separate run reached 26.8 and 25.9 ms, above the 25 ms target. The corresponding Linux release ran on native ARM64 and inside an Ubuntu container. Windows has a verified PE executable and still needs actual Windows execution.

## Current milestone and timing

macOS, Linux and Windows are building source `48d2412e18e6`. The next milestone is a qualified optimized macOS binary covering Stage, fleet placement and MCP initialization, followed by Linux guest execution and Windows executable inspection. Allow roughly 30–90 minutes from this check for the next local qualification result. This is a planning window, contingent on compilation, cache admission and bilingual Stage tests. Windows runtime qualification depends on a registered Windows worker. The complete Rust migration has no defensible ETA yet. The inventory includes 34 declared command families and 29 conditional native handlers. Family counts overstate completion when handlers delegate some paths.

## Problems and fixes

- Fixed a compiler-wrapper scanner that interpreted generated browser JavaScript as a real import. Isolated the fleet configuration reader so the wrapper can seal 643 inputs, down from 3,838. Ninety tests and 1,876 assertions passed. The current release build started with the older wrapper. The fresh wrapper has a successful seal and awaits verification on a subsequent registered compile.
- Made cache status distinguish denied credentials from inconclusive HTTP 503 responses. Added per-reason Cargo cache misses and fixed restoration when a malformed new entry masks an older usable one.
- Retired an unused Windows compiler directory under its exclusive lock and retained its verified executable. Observed free space rose by 998 MB during concurrent builds.
- A registered Stage trace took 290 seconds wall time. It spent 269 seconds waiting to open the Rust image behind exclusive garbage collection. Cargo itself took 100 ms. A scheduler lookup also exposed a missing worker registration, and a registered remote worker subsequently encountered a cache HTTP 503.

## Resources

All four agent slots were occupied. Three platform builds had been admitted. A ten-core machine snapshot showed 68.3% CPU busy, one-minute load 9.6, 15 GiB memory in use, 107 MiB unused and roughly 4 GiB compressed. Build admission, disk traffic and exclusive-store waits limit useful acceleration. Another compiler would compete for this memory. Audits and fixture checks use the remaining capacity.

## Development speed priorities

1. Publish admission wait, exclusive-lock holder, cache miss reason, compiler time and execution time in the same public operation receipt. This Stage trace would then identify its 269-second delay immediately.
2. Persist component fingerprints for build-cache namespaces so agents can identify the exact tool, flag or input that invalidated reusable artifacts. Qualify new wrapper seals by actually compiling through them.
3. Derive command discovery, ownership and portable conformance cases from a common manifest. Track completion by individual public operations, including their Rust execution paths.
4. Keep a Windows qualification worker enrolled. Run the same task start, observation, cancellation, restart and bilingual vectors on every target.
5. Give startup, first fleet row, complete fleet refresh and task acknowledgment separate performance budgets. Publish cold and warm timings alongside fleet size, sample count and host load.
