# BIM acceptance and fleet development status

Measured December 9, 2026 at 4:21 p.m. Pacific. The BIM goal is still active.

## Verified progress

| Workstream | Verified now | Next acceptance |
| --- | --- | --- |
| Browser | Surface and Editor were published and their declared files checked on source cut `62431105116a…`. NodeGraph had active Rust compiler children at the latest sample. Browser watcher is live. | Publish the remaining engines and BIM package, prove the server serves the same cut, then run all nine smoke phases. |
| IFC4 | Official sample suite passed 2/2 on its recorded source cut. | Check IFC transport as part of browser smoke and registered Stdio composition. |
| Stdio composition | Found and fixed the private native worker's rejection of the registered suites' `--manifest-path` form. Eight language-neutral cases passed Ajv, including Windows and Unicode paths. The implementation retains the admitted-launch check. | Run the focused Rust regression and all six composition cases through the registered route on a compatible tool and source cut. The ordinary native retry finished with zero compiled units after the capacity-contract check rejected the live checkout. |
| Native WGPU | Mapped the native build and verified that old binaries lack the host/guest receipt the launcher requires. | Build the host and guest on one cut, open House, verify Plan and World rendering, then close and reopen and verify fresh renderer ingress. |
| Memory prevention | Traced the earlier macOS incident to recursive UI builds. The process sample had 388 descendants and about 23.5 GiB combined RSS on a 16 GiB Mac, with about 13.4 GiB swap. This acceptance run uses Warden. A second audit proved that the retained unthreaded Wasm path omits per-compiler memory admission and that the threaded Cargo branch also needs wiring. | Land the shared admission wiring, exercise both branches, and confirm the wrapper and broker are present in actual compiler children. Verify peak memory and absence of duplicate build trees in a managed replay. |

The browser cache originally treated an expected cold miss as a hard failure. The optional lookup now falls back on a documented absent publication while a strict group read still verifies its declared files. Both real Surface and Editor publications have since appeared. On the Stdio side, multiple pre-ingress failures were traced to executable/source contract mismatches and one tool-argument mismatch. Selecting a compatible repo binary moved the registered route far enough to expose the malformed allowlist. The latest direct retry shows that a mutable live tree can still invalidate a check between preflight and launch. The current Stdio investigation will compare the exact live and released contracts and bind the next retry to stable inputs.

## Timing

Planning estimate from 4:21 p.m. Pacific. The first browser smoke verdicts are roughly 30–75 minutes away if the remaining cold Wasm builds and same-cut publication proceed without another restart. Full acceptance is roughly 2–4 hours away if the next stable Stdio run is admitted and the native host and guest build can start in sequence. That points to approximately 6:20–8:20 p.m. Pacific. These bounds are provisional. A new compiler lane, another executable-contract mismatch, or a cold native link can extend them. Browser publication, first Stdio compiler ingress, and native admission are the milestones for revising the estimate.

## Resource use

The local Mac has 10 logical CPUs and 16 GiB RAM. The latest process sample showed about 6.8 cores of aggregate process CPU activity, macOS reported 62% system-wide memory free, swap was about 1.44 GiB, and the filesystem showed 21 GiB available. Aggregate activity includes other work on the machine. The active browser Cargo child had four Rust compiler processes with one outer browser admission. Its per-unit memory-admission gap is assigned for implementation. Terra High has handled browser and Stdio fixes and Terra Low has handled source, build, and pressure audits. Two agents are assigned to the remaining Wasm admission and Stdio compatibility work. Work that requires only inspection or contract tests runs during the cold build. The current fleet operation catalogue could not offer an eligible worker for the required Cargo or native path, so the verified local route is in use. The full native host build is queued behind a measured memory and storage fit check, with its native-link reserve included. Maximizing eligible throughput means keeping ready work scheduled while preserving enough local RAM and disk to keep the coding sessions responsive.

## Long-term improvements, in priority order

1. **One admission boundary for every heavy process tree.** Route tool bootstrap, UI launch, Wasm, native Cargo and linkers through Warden. Require per-unit memory admission on every compiler path and inherit the admitted jobserver. Schedule against measured CPU, memory, swap trend, storage, and a desktop responsiveness reserve. When capacity drops, throttle queued or owned compiler work. Replay the incident with verified ownership, prove lease continuity over sleep and binary upgrades, and surface untracked heavy trees as defects.
2. **Atomic executable and source selection.** Resolve one immutable source cut and a compatible executable before queuing. Verify their contract together, including worker protocol and capacity policy, and hold both for the job. Publish tool installs with one authoritative single-flight lock, input digest and ready receipt. Route to the ready generation only after exact receipt validation. This removes stale-tool retries and duplicate installer process trees.
3. **Reuse compilation outputs across machines.** Add enforceable remote-only routing for the actual native Cargo, Wasm and native WGPU operations. Report why a worker is ineligible. Cache by the declared input closure, target, toolchain and flags. Pin active artifacts, budget products and compiler stores separately, and reclaim inactive lanes before they reach the hard storage gate. Publish same-cut host/guest receipts and module validation metadata atomically.
4. **Shorten the edit-to-proof path.** Give each plugin surface a fast independent test target backed by shared contract fixtures. Run real-parser interoperability and artifact validation early. Let the full browser/native run reuse the exact verified inputs and report each phase independently, so a failed transport or example does not require rerunning every other one.
5. **Expose the actual critical path to agents.** Give each job a compact receipt that shows queue time, active phase, process ownership, per-unit peak memory, cache hits, source digests, and test verdicts. For expected source overlap, publish precise ownership and tested hashes and revalidate them before handoff. Measure queue-to-first-test, rebuild time, cache-hit rate, and repeated work before changing scheduling policy.

## Evidence

- [Browser publication](bim-surface-publication-0011.md)
- [Stdio worker implementation and registered runs](stdio-registered-run-20261209.md)
- [Wasm compiler admission trace](wasm-compiler-admission-boundary.md)
- [Native renderer preflight](native-preflight-2352.md)
- [Warden mixed-generation recovery boundary](warden-mixed-generation-boundary.md)

The Stdio follow-up isolated the current executable mismatch to the replicated live capacity schema. The required `Protocol.const.argvEnvironment` field disappeared again. The build policy still matches the released binary. The next launch will use an immutable compatible source cut so another replica write cannot change it between verification and execution.
