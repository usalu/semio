# Control plane progress on December 5

The installed macOS release from source `48d2412e18e6` measured median help, version and MCP startup at 17.3, 18.7 and 17.4 ms respectively. The same source ran under a booted Linux ARM64 kernel and in an Ubuntu container. Windows x64 passed binary and import validation. A native Windows runtime test remains outstanding.

## Release decision

The installed macOS release is 48d2412e18e6. Candidate 5d38db57cbdb passed the macOS planner and interface gates and the booted Linux guest, including two Ubuntu container workloads. Windows x64 linked and passed binary inspection. No eligible Windows runtime has been established. The exact candidate's macOS dashboard task repeatedly launched a dependency collector for an absent cache. It is being held from promotion. The successor passed 71 disk recovery and watermark tests. Its dashboard task completion is being tested using the same Rust entry point against physically verified corrected modules. [Recovery and dashboard receipts](dashboard-recursive-disk-recovery.md) · [Windows runtime audit](windows-and-next-rust-route-2026-12-05.md)

## Initial build submission

All 464 selected inputs match the sealed source `5d38db57cbdb`. The registered macOS release build is running. Linux ARM64 and Windows x64 builds are submitted under the same source hold and waiting for memory admission. A watcher will run 11 planner and 18 interface groups followed by placement, Stage and fleet-stream checks against the macOS binary. Activation depends on those results. The preceding Linux build took 13 minutes 49 seconds after admission. The current queue prevents a reliable wall-clock completion forecast.

## Fixes and outstanding risks

A registered Cargo build executed the exact sealed compiler wrapper. A real pinned Cargo metadata call completed in 100 ms. Its admitted child took 2.48 seconds and the full command took 472 seconds. Queueing and post-command cleanup need separate timings and ownership. Fleet source upload deadlines now produce an accurate bilingual error and stop retries when the recovery window expires. A real enrolled worker still timed out before execution. Graph descriptor reuse nearly halved the time spent reading leaves in isolation. Whole-command measurements have yet to demonstrate a speedup.

## Development throughput

1. Reuse an immutable source receipt, including executable mode and lockfile, across build, test and promotion. Qualify the exact candidate once and retain the evidence alongside its hash.
2. Run portable wire fixtures against the Rust implementation and an independent decoder. Exercise cancellation, split Unicode, partial output and actor loss through public paths.
3. Record request-to-admission, source capture, child work, cleanup and client return separately. Optimize representative end-to-end distributions alongside small benchmarks.
4. Keep cleanup under a durable owner so a finished lightweight query can return promptly. Verify bounded storage, cancellation and restart recovery first.
5. Keep dependency closures statically discoverable. Moving an embedded child program into a checked-in fixture made its named test eligible for scoped health checks while retaining real subprocess coverage.
6. Measure queue throughput and oldest-wait percentiles with recorded workloads before changing admission. A sampled 4096 MB request blocked smaller jobs with 2669 MB currently free under the budget. The scheduler already permits bounded backfill after 30 minutes. Extra parallel links would compete for the same memory.

## Published macOS candidate

The producer published a 36,426,880-byte executable with SHA-256 `a9590b4b1f083cef4a06e17b4dd7a27ecd90121c09d5a67446535d913871fe5a`. Its receipt references the exact verified 5d38 source. The build recorded 402 compiled units, 19 local restores and one fleet restore. The initial qualification observer incorrectly pointed at the artifact directory. After correcting that path, the planner began testing the verified immutable executable. Activation has not taken place. [Qualification](🗑️generated/routes/fleet-release-5d38db57cbdb-macos-qualification.log)

The postcut checkout reader now resumes after a midstream native reader failure and enforces the published byte and record ceilings. [Implementation and tests](checkout-stream-acknowledged-continuation.md)

## Qualification results

The registered macOS release build exited zero. All 11 planner groups and 18 interface groups passed on the immutable subject `a9590b4b1f083cef4a06e17b4dd7a27ecd90121c09d5a67446535d913871fe5a`. The additional MCP initialization, named placement, default Stage lock, Cargo lock and fleet-output wire tests passed. Nine direct MCP initializations measured 12.04 ms median wall time and 1.69 ms inside initialization. These are candidate measurements. [Additional checks](🗑️generated/routes/fleet-release-5d38db57cbdb-macos-extra.log)

The same sealed source produced a Windows x64 executable with SHA-256 `6866e7f0a887642c77f8803f4468be50852abd0cc6f7d4df3a5843e710b9809c`. Compilation took 13 minutes 57 seconds. LLVM and Python independently decoded the resulting PE. No eligible enrolled Windows peer was available for execution. The Linux build has been admitted.

The successor's current expected roster covers 486 files including the bounded stream continuation, Warden-owned disk relief, and the shared Graph retry. In a twelve-owner cache-outage fixture, local inference returned all twelve correct results and a single owner waited to retry. A live 64 MiB disk admission handed cleanup to its existing Warden in 4.6 ms and emitted one durable request. The earlier query spent about 231 seconds in optional cleanup. The measurements cover different invocations. [Graph recovery](graph-lookup-recovery.md) · [Disk handoff](post-command-disk-relief-handoff.md)

## Linux, Stage, dashboard and resource update

The Linux ARM64 build finished in 13m43s. Its SHA-256 is `c30bcda19b51b8b75eca3e6d5b30cfec8547465fa3de703628b4f2d5d7ad2012`. Inside the Linux guest the Stage, global and SDK root checks passed. A fast dashboard activity produced the terminal event with sequence 2. The consumer projects the latest state per job and may coalesce intermediate updates. The next guest check holds a real job open so it can observe running and finished independently. The matching Windows artifact still needs a Windows kernel.

The exact macOS release passed English and German Stage metadata runs with isolated build and target cleanup. English took 58.273s. The German owner recorded a 457s terminal run. Dashboard keyboard launch and cancellation while queued passed in both languages. A successful launch through to visible task output remains under test. The installed release is still 48d2412e18e6.

The successor's integrated checkout reader passed 79 requester tests with 1,248 assertions, 185 actual encoding splits, and a real actor's 4,096-frame boundary. Qualification and promotion of that successor are separate from the current release.

Four of four agent slots were occupied at sampling. The host has ten CPU cores and 16 GiB RAM. Its one-minute load average was 9.37, with 4.6 GiB free disk space. Load average measures runnable work over time. Tight disk headroom and queue waits have already delayed short tests. The active audit identifies reproducible old compiler intermediates independently of release evidence and other agents' work.

**Forecast.** The next milestone is a Linux activity and dashboard qualification result. A dashboard language run has a 30-minute observation window. For both languages, allow roughly an hour after admission, plus any capacity wait or diagnosis. This is a verification window, not a promised promotion time. Full migration still needs a command-by-command inventory of external runtime paths and native Windows execution before a credible overall date.

**Priorities for faster future development.** Split queue wait, startup, execution and cleanup timings in each receipt. Classify read-only metadata at the outer scheduler so it does not reserve a compiler's budget. Retain immutable candidates and reuse proofs keyed by source, target and inputs. Give cached build intermediates an owner, lease and retirement lifecycle. Use fast scoped conformance tests for iteration, then exercise the public executable on each operating system. Keep a Windows runtime available for execution. These changes directly address the delays observed in this release.

The successor outer scheduler now lowers the reservation for attested isolated Cargo metadata from 4800 MiB to 768 MiB. Under the same held compile and booking budget the sealed implementation queued while the successor ran. Shared and resolving controls maintained the full reservation. A changed manifest invalidated the attestation, and a change after submission triggered normal rebooking. A public replay is underway.

The successor material roster now verifies 487 current checkout files, including the corrected outer scheduler and stream offset fixtures. The roster digest is `a1af18ee70d09c3464c91108a636bee7ccf33e0f10e9576e49266cb0ab57a1d3`. A checkout match alone does not qualify a new release. The maintained host and inspection suites passed 43 tests and 254 assertions. [Selected materials](🗑️generated/routes/stream-scheduler-expected-a1af18ee70d0.json) · [Scheduler proof](cargo-metadata-outer-scheduler.md)

The exact Linux ARM64 candidate passed on kernel 6.18.60 and inside two Ubuntu runc workloads. A held Go operation emitted Running sequence 1 before release and successful Finished sequence 2 afterward. A second completed operation under the same session legitimately coalesced to sequence 2. Stage, MCP, placement, fleet stream and physical cache checks passed. The independent capsule reader verified all 27 selected inputs. The outstanding macOS dashboard task exposed nested dependency collector processes. The previous installed release remains active during diagnosis. [Linux capsule verification](🗑️generated/routes/5d38db57cbdb-linux-capsule-verified.json) · [Dashboard investigation](dashboard-recursive-disk-recovery.md)
