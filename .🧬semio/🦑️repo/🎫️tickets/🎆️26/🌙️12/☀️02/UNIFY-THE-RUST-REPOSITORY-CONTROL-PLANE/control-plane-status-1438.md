# Control plane progress at 14:38 CET, December 4

## Installed and verified

The installed macOS release 6009de91 answers the adversarial 4,096-project task-inputs request in 73 ms median. The prior installation exceeded the 30-second test timeout. Help and version took approximately 10 ms median in seven launches. The release passed 24 checks including 412 English and German help comparisons. This sample measures command launches and one graph-query shape. [Release measurements](controlled-decoder-release.md)

## Fixes and work in flight

Rust and the original JavaScript writer now respect each other’s published place in the macOS queue. A neutral regression fixture exposed a distinct failure in which another process rewrote the contents of the reader’s own ticket in place. The reader now rechecks its ticket identity and bytes around admission. The latest transaction suite passed seven tests. Equal-arrival ordering now uses canonical ASCII bytes across implementations. The fairness suite passed 22 tests. Full queued-reader Linux verification is in progress. [Queue interoperation](native-lease-queue-fairness.md) · [Ordering](queue-ticket-order.md)

## Timing and open risks

Release preparation for the lazy parser index was authorized at 14:38. A reasonable planning window is 15:00–15:25 CET for a verified macOS candidate if source admission, compilation and installation checks pass. The last two comparable compile lanes took approximately 10 and 20 minutes, excluding the remaining validations. The Windows CLI library has only 5,580 bytes of budget headroom. There is no defensible end-to-end date yet. Nine native command handlers remain, a current graph read needs recovered storage reservation and ownership, and Windows execution needs a usable worker. Cross-compilation and source audits provide partial Windows coverage. [Release preflight](lazy-index-release-preflight.md)

## Resources

The coordinator dispatched three concurrent lanes for release, Linux runtime verification, and storage reservation plus macOS interoperation. This fills the four available agent slots including coordination. At 14:38 this 10-logical-CPU, 16 GiB Mac showed 67% CPU idle in one sample, 15 GiB used and about 3.7 GiB compressed. The release uses a measured 3,587 MiB admission. Running duplicate release builds would contend for the same memory and cache. No fleet-wide CPU saturation is claimed.

## Development speed

1. Retain compiler outputs by exact unit key across adjacent release cuts and record the reason for eviction or rejection. In the last release, 27 previously seen unit keys compiled again, alongside 32 local or fleet restores. Measure repeat compilations and wall time per verified release.
2. Run source budgets and platform unit-graph checks before reserving a compiler lane. Publish one immutable source manifest so agents can keep editing the live worktree during the build. Reuse an artifact only with matching material and toolchain identities.
3. Give each command one schema-owned contract shared by the human dashboard and agent API. Run portable input/output fixtures in each implementation. Track the nine outstanding front doors by handler, fixture and actual platform execution.
4. Keep a small mixed-process integration suite for leases. A unit suite can verify a priority function while SQLite still admits a later reader. Track acquisition order, cancellation and artifact cleanup against an independent process on each supported OS.
5. Benchmark startup, ordered, disordered and late-disorder graphs separately. Record child CPU alongside wall time and compare identical outputs so scheduler contention cannot mask a parser regression. [Paired measurement and cache evidence](lazy-index-release-preflight.md)
