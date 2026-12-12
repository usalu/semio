# Process Progress and Development Speed

Status at 02:44 CET on December 6, 2026.

## Progress

- Playwright ran installed Google Chrome 158 against the retained V11 build. Startup rendered the canvas. The timeline drag changed the order correctly. The delayed cancellation scenario passed all 16 steps with zero browser errors. It restored Demo, held it for 60 seconds, and then switched to Viewer and back to Editor.
- The latest complete native Process3D run passed 525 tests across 73 Rust test and documentation groups, including the cursor and workshop regressions. Today's 11 Process JavaScript tests and scoped strict TypeScript checks passed. The retained-route audit covered all 34 declared routes.
- Thirty receipt and fleet tests passed. The managed six-file typecheck passed. A separate witness read a real WASM package in the relocated cache and verified its seven files through the new receipt path.
- Current-source verification remains open. The scoped dev build passed dependency admission and several Cargo lock and fetch phases. It is retrying source capture because shared native storage code changed during preparation. The fresh browser publication must serve the current source successfully before the final Chrome acceptance run.

## Expected finish

The critical path is stable source capture, fresh guest publication, then Chrome acceptance. Earlier local component builds took roughly 55–80 minutes once admitted, with additional component time on cold runs. If the retry captures stable sources and the compiler can reuse its cache, the working estimate is 1–2 hours from stable admission. A cold rebuild of multiple components or another hard build failure can extend that. The next dependable estimate will come after the dev build reports its first compiler and linker progress.

## Problems found and fixed

- WASM publication rejected artifacts outside the checkout after the machine cache moved. Receipt paths now resolve through the machine-state contract at publication and verification. Fleet round-trip tests also verify restoring an associated package link to a different machine store. A stale checkout mirror fails the receipt check.
- The first Chrome replay could treat unresolved or string-valued conditions as success. The Playwright runner now polls the resolved value and requires an explicit true result. That correction produced the strict 16-step cancellation verdict.
- TypeScript checks exposed an incomplete fleet memory observation contract and a disk policy type mismatch. The agent updated the schema and native/TypeScript observation paths. The scoped strict Process compiler check passed. The wider native storage architecture checks are still under repair.
- The launcher on PATH offers only the bootstrap MCP route. The freshly built workspace-native executable completed the MCP handshake and read the goals resource directly. User-wide installation refused the executable already owned by another installer.
- The targeted Deflate regression was blocked at a hard test-target source-size limit. The current agent is separating standalone tests from the runtime crate's unit-test closure. The historical Deflate error has not recurred against the retained Chrome application.

## Resources

Three parallel agents cover browser and dev, runtime and build, and TypeScript and storage. All available collaboration slots are in use. The latest host reading was 9.65 load on 10 cores, 8.6 GiB admitted across five grants, 1.5 GiB spare above the 2 GiB floor under the scheduler's accounting, and about 39 GB free on disk. A second memory-heavy Chrome or linker run can make the critical path slower, so overlapping work uses focused tests and leaves headroom for the active browser and compiler. Linux and Windows fleet dispatch both reported no fleet. Local verification continued without a retry loop on remote admission.

## Long-term improvements

1. **Separate source capture from build admission.** Capture the dependency closure once, retain that immutable source and its lockfiles through the final receipt, and pass its identity to every compiler, bundler and browser job. Resume on the same identity after an interruption. This would remove the repeated preparation when a live file changes during a build.
2. **Make one acceptance target for a plugin.** Declare native tests, strict types, component publication, provenance and Chrome journeys as separate gates with machine-readable verdicts. Resume by source and artifact digest. Have the top-level target reject stale guests before launching Chrome and preserve which actions actually ran.
3. **Keep the slowest links off the edit loop.** Publish content-addressed bundles per component and retain reusable compiler units on each worker. Measure warm and cold build times, cache hit rates and peak memory per gate. Run independent extensions in parallel only when measured headroom can support them.
4. **Make machine paths and resource accounting shared contracts.** Keep one portable address contract for build, cache, artifact and test code. Add relocation, cold-cache and first-run conformance on macOS, Windows, Linux and devcontainers. Calibrate admission reservations against observed process trees and publish the reason, progress and remaining units for every wait.
5. **Keep regression targets small.** Move tests with large fixtures or separate dependencies into their own Cargo targets while keeping production behavior unchanged. Check target source size and memory at planning time. An agent should be able to run a single law without compiling unrelated test helpers.
6. **Make recovery durable.** Persist in-flight gate identities and terminal receipts outside temporary process state. Restart interrupted gates after a host restart, reuse the surviving snapshot and cache where verified, and surface the first actionable failure in one place.
