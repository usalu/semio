# Control plane progress · 6 December 2026, 07:30 CET

## Delivery and timing

The registered optimized build had emitted 442 Cargo artifact records at 07:30 CET. The source capture took 136 seconds for 174,681 files. The next deliverable is the digest-verified release binary followed by public CLI/MCP qualification and a resident-input latency measurement. Linking, publication and those checks are pending. There is no measured remaining build duration. The build started at 07:01 CET. It predates the escaped-header and latest search changes, so those need a subsequent release. A finish date for the full Rust conversion and four-environment qualification is not yet defensible.

## Working today

- The Rust Inputs worker passed 46 public CLI and MCP assertions. It authenticates the original graph bytes while accepting valid escaped JSON headers. All 16 development benchmark outputs matched. [Inputs qualification](resident-request-json-qualification.md)
- Native verification passed for .NET, Bazel, three Cargo-installed tools and Binaryen. Micromamba is in progress. Chromium requires proof of all expected executables and host dependencies. Tectonic requires proof of the prepared material and its custody. [Binaryen receipts](native-binaryen-version-verification.md) · [Remaining tool audit](tool-verify-remaining-audit.md)
- The dashboard passed standalone task, cancellation and reconnect journeys on macOS and Linux. Linux also passed public command and SDK attachment. Genuine Windows ConPTY testing awaits an eligible worker. [Dashboard qualification](dashboard-entry-release-qualification.md)
- Fleet admission and workers now use the same memory calculation. Four Land integration errors were repaired and the original scoped typecheck passed. The full product typecheck ended with exit 137. A named Linux upload timed out before execution and the next signed preflight found no eligible worker. [Fleet changes](operation-memory-placement.md) · [Linux retry](linux-inventory-and-named-upload-audit.md)
- A Linux test verified the fix for distinct physical filenames collapsing to one Unicode path. Samples of slow Rust searches put the main thread in directory inventory. Whole-checkout before/after latency is still outstanding. [Search evidence](native-search-query-audit.md)

## Resource use

All four local coordination slots have assignments: the coordinator, two Sol implementation agents and a Terra auditor. At 07:30 CET this host had 10 logical CPUs, 16 GiB installed RAM, one-minute load average 6.33, and 3.73 GiB disk free. Load average is a runnable-work indicator, not CPU utilization. macOS memory_pressure reported 77% free. The release build and qualification watcher share its output. A second full build would duplicate compilation and consume scarce disk. Independent search, tool verification and fleet investigations run alongside it. Shared-fleet admission and remote upload remain limiting factors.

## Changes that will save future agents time

1. Publish one immutable executable and source receipt per cut. Reuse it across CLI, SDK and terminal qualification. Measure capture, queue, compile, link, publish and first response separately so the next estimate can use observed stage durations.
2. Give each operation a schema and shared bilingual fixtures. Run the smallest affected Rust and reference tests first. Retain cancellation, reconnect and failure cases in the same fixture set to catch regressions across interfaces.
3. Track whole-repository search from command entry to first results and completion against a stable inventory. Measure cold and warm runs separately, and require exact result parity when changing traversal.
4. Report fleet readiness and the last completed upload phase with each job receipt. That would let an agent distinguish waiting for a worker, missing source blobs and a failed transfer before deciding what to retry.
5. Treat physical OS receipts as reusable build outputs keyed to the binary digest and fixture revision. Keep one Windows ConPTY execution path available so Windows qualification can proceed independently of Linux capacity.

The bounded parallel inventory implementation passed 36 of 36 Codebase tests after its new fixture failed against the predecessor. Initial mixed-fixture public search and query results were byte-identical after subtree pruning. The complete parallel binary and whole-checkout timings remain pending.
