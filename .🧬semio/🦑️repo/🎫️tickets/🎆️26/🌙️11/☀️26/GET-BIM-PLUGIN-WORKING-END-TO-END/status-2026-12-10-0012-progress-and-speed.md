# BIM progress and development speed

Observed December 10 at 08:12 UTC (12:12 a.m. Pacific). BIM is still in acceptance.

## Verified and remaining

| Surface | Verified | Remaining |
| --- | --- | --- |
| Stdio | Six managed native Rust cases passed on the held cut. The installed registered entry point now resolves the real Cargo targets. | Run both through the normal installed entry point and retain terminal verdicts. The registered replay is gated on host space. |
| Browser | The exact WASI guest built, its packaged cores and served bytes were checked, and the publication is available on loopback. Retained artifacts validated the content oracles for the House formats. | Fresh House exports and viewer, Office and edited Demo. The House IFC browser phase is queued for memory. Rebuild and republish the BCF fix, then prove selection and isolation against the matching exported IFC. |
| Native | The independently built guest matched the browser guest byte for byte. Config serialization parity and warm startup with zero missing guests passed focused checks. | Admit the normal native host run and exercise House Plan, World and viewer storey switching, then close and reopen the editor. Verify canonical descriptor writeback. |

The most concrete next checkpoints are promotion of the corrected installed repo build and the first actual runtime admissions. The final repo compiler was still running at 08:12 UTC. Host storage and memory gates determine when acceptance can begin, and the BCF repair still needs compilation and fresh publication. The previous finish window is no longer credible. A wall-clock completion estimate depends on admissions and the BCF build, and there is no reliable date or time yet.

## Failures and repairs

- The first normal Stdio replay hit ENOSPC in the managed Rust volume. At recovery the volume had about 32 MiB free, and compaction recovered about 4.8 GiB against an 8 GiB requested floor. The old runner retried and failed again. The corrected retry requires recovery on the actual affected volumes before recompiling. Fourteen focused Rust cases passed, and the patched production CLI library compiled on the exact retained cut. The final installed executable and real replay still need verification.
- Independent parsing found that the old House BCF referred to authored stair and wall GUIDs absent from its paired IFC. The correction takes GUIDs from the actual IFC4 exporter output and stages browser and registered serialization changes. A synthetic positive and retained negative verified the acceptance oracle. The staged production Rust and fresh paired output remain unverified.
- The memory incident coincided with roughly 23.5 GiB of summed RSS across 388 descendants and about 13.4 GiB swap on a 16 GiB Mac. Summed RSS can double-count shared pages. The precise historical contribution of each process is unknown. The Warden is enforcing admissions. At 08:12 UTC it reported normal pressure, zero measured swap-out and zero suspend, resume or cancel actions. That sample establishes the current state; preventing recurrence still depends on keeping real workloads inside enforced grants.
- The active host cache reclaim was independently traced through its sealed implementation. Both patched producer files were present with exact hashes. The idle nonce-bound result still needs an eligible real idle invocation. The consumer handover remains staged. It corrects a false success signal where unrelated host free-space gains could reset compaction backoff.
- Native host startup had two distinct failures, configuration fields inconsistent with the Serde contract and a warm build trying to submit an empty guest plan. Both are fixed in source and passed focused regression checks. Native UI acceptance remains the production confirmation.

## Resource use

The active final compiler, browser publication and three queued acceptance paths retain their existing owners. Two Terra High agents are staging the BCF fix and the retained browser publication path. A Terra Low audit independently checked the live cache producer and is tracing scheduler accounting. Lightweight content verification and resource diagnosis run in parallel with the compiler. Around 08:12 UTC the host had about 16.7 GB free and the Rust image about 11.5 GB. New local heavy work is limited by the actual host holds. CPU can be idle during this period because spare CPU does not supply memory or disk. The browser publisher itself retains a 2 GiB reservation while serving the verified package. A detailed scheduler sample left 89 MiB after the floor and existing unrealized and managed-budget charges. The older 3 GiB browser request is ahead of the 2 GiB native request. Separately, disk lookahead and the hard watermark together were about 19.1 GB in the audit sample, above physical free space. Remote fleet dispatch and later read-only cache authorization probes returned HTTP 401 before a worker compiled material, so local execution is the active fallback.

## Long-term improvements, in priority order

1. **Separate build and serve ownership.** Serve authenticated immutable publications from a low-memory process. Hold the source and artifact lease for the actual publication lifetime. Admit lazy rebuilds separately, and switch only after checking the new endpoint and acknowledging custody. Release the old admission after successful handoff. This addresses the verified browser package tying up a compiler-sized reservation while serving.
2. **Estimate peaks per physical resource and workload.** Measure reserved and actual process-tree memory, swap-out, CPU and peak scratch writes by target and mounted volume. Use separate host and managed-volume floors, expose the exact waiter blocker and owner in a cheap status route, and verify post-GC relief using the producer receipt. Keep hysteresis and preserve warm cache lanes when they can satisfy the next build.
3. **Prove fleet readiness with a cheap real job.** Bind worker capability, source-cut availability, CAS authorization and scheduling in one preflight with a small upload and verified readback. Queue expensive work only when that probe succeeds. Publish job grants and terminal evidence through the same scheduler interface locally and remotely.
4. **Build once and test narrow changes first.** Key shared immutable artifacts by exact source and toolchain. Reuse the guest across browser and native after hash verification. Run schema and independent artifact checks before rebuilding the full host matrix. Send only affected targets to the acceptance queue and preserve actionable compiler diagnostics after lane eviction.
5. **Machine-check acceptance and handoffs.** Put required artifact, source and ownership receipts in the same versioned contracts as their producers. Independently parse real IFC and BCF outputs together and record explicit pre-admission versus runtime failures. Resume only failed or unstarted phases with verified custody and surface the exact remaining cases to agents.

Supporting notes are linked below.

- [Registered ENOSPC recovery](stdio-enospc-retry-fence-0710.md) and [retry regression evidence](cargo-retry-helper-revision.md)
- [Patched release source custody](repo-patched-release-cut-0804.md)
- [Paired IFC and BCF acceptance](house-paired-browser-evidence-0759.md) and [staged producer work](ifc-bcf-registered-stage-0812.md)
- [Browser publication handoff](browser-retained-reader-integration.md) and [native interaction runbook](native-acceptance-runbook.md)
- [Compaction attribution](compact-result-attribution.md) and [House SVG checks](house-svg-content-evidence-0802.md)
