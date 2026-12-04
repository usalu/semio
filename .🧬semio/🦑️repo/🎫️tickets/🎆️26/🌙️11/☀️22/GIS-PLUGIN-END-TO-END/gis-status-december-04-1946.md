# GIS status at 19:46 Berlin on December 4

## Progress and timing

The trusted local Hub release for source cut `32546a530889` is active. It had produced 758 non-fresh compiler-artifact events at 18:46 UTC, including optimized Store engine and replay, Binary mutations, the new Binary editor, Binary I/O registry and Binary facade. XML mutations was the active compiler. Cargo had reported no structured compiler errors. The planner emitted 2,219 graph units. Those units and Cargo artifact events use different accounting, so this does not establish a percentage.

Earlier runs reached Map compilation around 2 hours 22 minutes into compilation and Terrain around 3 hours 31 minutes in. Those are historical comparisons with different source cuts, cache outcomes and pressure. The current build is about 1 hour 14 minutes into its Cargo process. Several substantive compilation and publication stages remain and the remaining work can take hours. There is no dependable completion time.

The signed map screenshot is still pending. The supervisor must finish the release and catalog, start the normal playground, obtain a local signed session, and render the persisted document in the Map Viewer. The full browser journey then verifies Map history and Terrain with its overlays. The capture runner and live source scopes were checked independently. See [Hub progress](hub-32546a530889-progress.md) and [signed capture live-source audit](signed-capture-live-source-audit.md).

## Problems fixed and current risks

The previous compiler stop on Binary mutations motivated separating Binary Editor ownership into its own crate and updating the dependency graph and locks. The current optimized build compiled both crates. It also compiled the Store engine after the public export repair in the shared tree. Earlier verified product evidence includes one focused production Map provider test and all 21 Terrain library tests on their recorded cuts. Current signed acceptance remains separate.

Two fleet probes were refused before worker execution by the central content store. A guarded collection reclaimed 24.68 MiB, and the next probe received HTTP 507 again. Agents reproduced a projected reserve recovery bug in the local server code and fixed larger concurrent requests being lost during relief. Tests passed 5 pressure laws with 19 assertions and 3 pin-ceiling laws with 60 assertions. The fix has not been deployed to the central service. See [actual fleet recovery](central-fleet-cas-recovery-audit.md) and [reserve regression](fleet-content-reserve-507-audit.md).

The build risk is memory pressure in later optimized units. The repository memory guard already paused and resumed processes during this compile. The Hub checks the completed input and resource roster against its live origin before serving and automatically recaptures after classified drift. Large additions to the live closure can invalidate work late. Catalog publication, normal signed startup and browser rendering have yet to run on this cut. See [completed-source scope](hub-completed-source-scope-audit.md).

## Resources

The host has 10 cores and 16 GiB RAM. At 18:46 UTC it reported about 2.8 GiB available, about 23.3 GiB swap in use, and warning pressure. The Hub has one admitted compiler job and an independent build holds three jobs. Adding concurrent local compilers would compete for memory under the existing guard. The central fleet has reported ready workers, but the proven upload failure prevented them from executing this batch. The current release uses the local lane. Earlier releases proved real fleet execution and cache restores. Agents have worked in parallel on implementation, source and launch auditing, progress accounting, and the independent review of the cache regression.

## Long-term improvements

The biggest avoidable path cost is coupling the signed GIS playground to the full optimized Hub and catalog. Use a scoped signed development profile whose authority, native codec contributions, capabilities and source receipts match the playground. Preserve the full profile for full-integration acceptance. A representative dependency is the Deflate catalog contribution, which leads to a crate named tests that actually exports production I/O and viewer code. The name alone provides no safe way to exclude it.

Reuse source snapshots and Cargo plans keyed to exact source, lock, toolchain and profile inputs. Make lease and guard waits visible and resumable. Gate fleet dispatch on a demonstrated toolchain, compatible live source, and upload headroom before starting an expensive capture. Maintain projected write reserve and show end-to-end room for incoming blobs in the operator view. See the [development speed report](development-speed-december-03.md).
