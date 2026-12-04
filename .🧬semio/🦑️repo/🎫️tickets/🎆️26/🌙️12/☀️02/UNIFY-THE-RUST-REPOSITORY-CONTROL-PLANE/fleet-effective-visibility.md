# Fleet Worker Visibility

The native readiness reader publishes every known worker and its effective liveness before reading recent timing records. The status reader starts independent worker detail observations as soon as the readiness roster arrives. Recent outcomes and each completed source merge into the latest rows. An expired reader preserves its last published observations and cancels its native child.

For `repo fleet status --origin=ID --section=workers`, Rust reads stage timing records for the selected worker and still derives liveness for every origin. The presenter reads the selected worker's memory, disk, access, collection, mapping, and tree evidence. Host label checks continue to compare the fleet's published names. The complete fleet liveness counts remain available in the scoped selection. The authenticated scheduler and rate sources remain available for identity lookup when the readiness roster does not name the requested origin. The fallback uses the remaining reader time allowance. Full summary and detail retain every source and worker.

Human status ignores expired remote-running requests and retains their records. The fleet load source reads the existing sidecar closure cache without updating it and still calculates the current tree digest. The local cache file had the same SHA-256 before and after nine live status calls after the read-only change. The isolated test also confirms that a valid expired request record remains byte-identical after human status.

## Live macOS measurements

Three sequential public calls per shape used the same checkout and fleet, with first stdout byte as the endpoint. The original measurements used the pre-change binary and source. The final candidate used SHA-256 `2cfcc54d8b3e8398740bd6c03c73f03b82cee2d7127af032af6e2c831ca46ecf`.

| Measurement | Before | After |
| --- | ---: | ---: |
| Full detail first output | 3,305 ms | 1,565 ms |
| One worker first output | 2,492 ms | 600 ms |
| Default summary first output | 2,067 ms | 1,582 ms |
| Worker source within the full report | 3,051 ms | 1,442 ms |
| Backlog source within the full report | 2,894 ms | 1,496 ms |
| Rate source within the full report | 2,065 ms | 1,171 ms |

Final full reports contained all 16 worker rows and all 16 source outcomes. Every source completed in the final measured samples. A separate intermediate noisy run crossed the five-second source deadline and retained partial output. The live fleet and host work changed during the measurements.

The existing profiling benchmark separately measured a 2,701 ms median action and 2,817 ms total wall time over three samples. Its earlier sample attributed 3,883 ms to the action and 4,165 ms total. The authored 1,000 ms action objective remains open. Backlog was the slowest source in the final timed full reports.

## Contract verification

The three focused suites passed 56 tests and 6,270 assertions on macOS. The language-neutral readiness fixture drives Rust and the independent TypeScript implementation. Ajv validates all native stream frames and the derived public sections. The fixture checks that a scoped request opens stage timings for only the selected worker, retains every liveness row and clears the process on cancellation. It also checks partial results at the scan bound and shutdown under a backpressured pipe. The independent Python access oracle verifies the on-disk records. The public projection suite verifies scheduler-only origins, fallback, malformed data, existing language output, and preservation of valid expired requests.

The isolated signed scheduler and agent fixture passed 23 assertions, including the current tree digest and the unchanged local closure cache. The strict scoped TypeScript compiler finished without diagnostics. Cargo checked the public binary for `x86_64-pc-windows-gnu` after the host interrupted earlier attempts. The live before-and-after measurements and process tests ran on macOS.

[Public timing harness](measure-fleet-visibility.py)
