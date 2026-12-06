# Control plane status at 02:41 CET on December 6

## Verified since the previous checkpoint

The same public nested-grant workload that previously credited 120 MiB and 89 MiB now credits 120 MiB once. Both grants remained live, both advanced through two heartbeats, and both commands exited zero. On the same frozen binary, the independent-tree probe measured 226 MiB with both trees, then 134 MiB after one exited. It refused three overlapping claims and cleaned up both grants. See [nested grant verification](nested-base-credit.md).

Running the Rust ledger tests in parallel also exposed a file-lock race during child launch. A child between fork and exec could retain a lock after the owning transaction dropped its descriptor. Explicit release by the acquiring process fixed the deterministic reproduction on macOS and Linux. The 21-test ledger suite then passed 20 consecutive parallel runs. A Windows test executable links. Runtime execution on Windows is outstanding. See [file-lock verification](native-lock-owner-release.md).

A 512 MiB native graph grant successfully started a worker in another paired checkout. The test independently verified the worker's working directory, canceled the worker, reaped it and confirmed an empty ledger. An unpaired checkout returned status 2 without leaking a reservation. Four scoped TypeScript roots also passed strict checks. A successful graph result with all required inputs in the selected workspace is still being exercised. See [graph worker verification](native-graph-plan-owner-verification.md).

The dashboard completed three paired bilingual Fleet journeys on each binary, including navigation, real task output and Stop. All 126 active terminal laws passed. Deliberate navigation stayed below the 125 ms test bound. On the loaded retained-Fleet run, first-frame medians rose from 33.68 to 60.69 ms in English and from 20.80 to 108.12 ms in German. Earlier alternating startup-only measurements differed by at most 0.51 ms at the median. The two measurements exercise different user journeys. The 384-worker Fleet first frame remains a performance target. See [dashboard timing](dashboard-first-frame-tail.md).

The resolver now reads a declared alias's primary pin once. The former implementation read it twice and returned the second value if the source changed. All 39 resolver tests passed, including the new regression. Bilingual public alias-output checks passed on the preceding binary. The revised Rust CLI is building for the same check. See [tool registry qualification](rust-tool-registry-ownership.md).

## Release and forecast

The private optimized macOS build for sealed source 706d83b4acab was still running at 02:41. Cargo had been running for 14m37s and had emitted 181 compiler-artifact events. A live rustc process was compiling semio_framework_pack_record. This historical source has a different identity from the newer CLI used for the accounting and graph checks. Its successful completion would establish a reproducible build of that revision. A subsequent current-revision release and platform qualification would still be needed.

Allow roughly 15–45 minutes from this checkpoint for the next public alias and graph-fixture results under similar host load. At 14m43s elapsed the release owner counted 191 build events, including 157 actual recompilations. Its provisional estimate is another 16–27 minutes, roughly 02:58–03:09 CET, allowing for the final link. CPU contention and the remaining mix of crates can move that window. A calendar estimate for the whole control plane needs an inventory of the remaining script-backed operations and a native Windows execution path.

## Resources

All four agent slots were active. Three Sol Medium agents were assigned to graph integration, dashboard performance and release qualification while the coordinator verified shared accounting and tool behavior. Terra Medium agents had previously completed read-only audits. The 10-logical-CPU machine showed 0% CPU idle at the snapshot. It reported about 15 GiB of 16 GiB RAM in use, including 5.6 GiB in the compressor, and about 5.47 GB of backing storage free. These are point-in-time host measurements. More compiler processes would contend for the same CPU, memory and disk. The scheduler admits additional work when it fits.

## Improvements that will shorten future development cycles

1. **Build once per source revision, target, toolchain and profile.** Give the CLI, dashboard and graph teams the same immutable binary digest. Carry its source identity into every result. This already let two teams test separate behaviors on one frozen binary.
2. **Make cache cleanup part of build admission.** Account for physical backing space, release image readers before waiting, and reclaim idle incremental entries under their Cargo profile lock. Report the resource, request and owner whenever work queues. This recovered enough storage to start a release that had stalled.
3. **Keep policy in one Rust framework crate with a small public interface.** Publish neutral fixtures alongside it and check them against an independent implementation. The tool registry and pin reader are working examples. Keep CLI, dashboard and agent routes thin.
4. **Make the fast test path representative.** Run changed-domain tests, include parallel repetitions for ownership changes, then replay an actual public workflow. A serial-only ledger test missed the fork race. A startup-only dashboard test missed the cost of loading a large Fleet.
5. **Track migration and performance at the operation level.** Record whether each public operation launches a script, its cancellation behavior, and its native-platform receipts. Measure queue delay, first visible frame, first Fleet data and keystroke response separately. This gives future agents an actionable queue and makes a finish forecast possible.
