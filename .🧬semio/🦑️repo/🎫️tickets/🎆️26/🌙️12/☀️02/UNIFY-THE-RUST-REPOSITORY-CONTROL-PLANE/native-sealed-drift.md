# Native Sealed Tree Drift

## Authority and execution

The public fleet status command still admits the current pointers and sealed receipts through the existing TypeScript store readers. It computes the selected package manager’s required stamp files from the same package-manager authority as promotion. The launcher-bound Rust reader receives only these admitted trees and required stamp names. It performs the physical filesystem work in a separate process under the existing fleet reader deadline.

The Rust task checks file identity, byte length, link count and modification and change time. A moved stamp triggers a bounded descriptor read and SHA-256 comparison, so touching or rewriting identical bytes still leaves the file fresh. Directory identity, byte-sorted listings and formerly absent paths retain the existing decisions and ordering. The task shares identical observations across receipts, refuses noncanonical input paths and caps request size, work and concurrent reads. Fleet status publishes the admitted entries before physical comparison, then publishes each completed receipt. Cancellation retains completed observations. The same receipt authority continues to own promotion and the launch gate.

## macOS release measurements

The live store held two receipts with about 3.1 MB of request data. The five paired runs returned identical drift counts, 3,082 and 3,061. The isolated sealed reader median fell from 225 ms with the TypeScript implementation to 87 ms with the optimized native reader.

Three additional pairs ran all 17 production readers and switched only sealed drift. Median collection time fell from 1,936 to 1,608 ms. The median worst delay of a 20 ms event-loop pulse fell from 359 to 58 ms. All sources completed in those six runs. A separate public release-binary series measured first JSON bytes at 2,212 ms for summary and 3,256 ms for detail. Under concurrent host and store load, a collector series still reached the shared deadline waiting for workers, rates or backlog. English and German public sealed-section JSON returned the same two records. [Paired measurement](trace-sealed-drift.mjs) · [Public measurement](trace-fleet-human.mjs)

## Verification

The native fixture and the TypeScript implementation agreed on fresh trees, a changed file, a changed listing, a path that appeared, a required manager file absent from the receipt, and an unchanged rewrite. Ajv validated the transport contract. The fixture also exercised traversal rejection, cancellation after the first result and the real fleet reader’s initial and completed publications. The release-binary fleet, sealed store, promotion gate and drift suites passed 69 tests with 11,073 assertions. The Windows GNU CLI target compiled. Runtime parity on Windows remains unverified.

An actual disconnected ARM64 Linux kernel passed the native worker readiness, rates, backlog and sealed drift fixtures. The Go probe built the same receipt fixture with Linux stat data and independently computed SHA-256 using the Go standard library. The final boot measured the isolated workers fixture at 8.92 ms, rates at 17.85 ms, backlog at 7.45 ms and sealed drift at 8.72 ms. Pinned Linux Bun in the same guest passed the earlier asynchronous physical record fixture, including symlink custody, limits, stale and missing records, and cancellation after the first observed batch record. [Guest runner](run-linux-guest.py) · [Go oracle](linux-guest-probe.go) · [Bun fixture](guest-records.ts)
