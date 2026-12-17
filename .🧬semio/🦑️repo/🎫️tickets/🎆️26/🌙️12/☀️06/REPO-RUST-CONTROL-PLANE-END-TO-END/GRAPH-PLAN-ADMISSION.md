# Graph plan admission and selected receipt precheck

The largest observed graph reservation belonged to the active readiness build. It represented real resident work. The retention checks found a separate, unnecessary inventory verification in the read-only selected publication path.

## Host evidence on December 16, 2026 UTC

| Observation | Evidence |
| --- | --- |
| About 05:42, Graph Plan used 5,499 MB reserved and 4,372 MB observed. | Grant `d_g6LG8Xi6UXk61XtZH--Q` belonged to graph-service PID 33654. Its baseline grant separately observed 274 MB. A 640 MB command had been queued 171 seconds with 23 MB of system-wide capacity left above the configured deductions. The graph grant had been active 202 seconds. |
| The graph had a real client and substantial work. | Readiness run `20261216T053247666Z-33812-aha2hs` invoked `repo run-many --projects=@semio-tech/norm-din4108,@semio-tech/norm-din4108-rs,repo-mcp --targets=build`. Its source cut had 211,640 files, with one copied entry on a two-round capture. The worker advanced through 92,376–98,392 distinct source observations, 318,812 verified memo rows, and 648 admitted owners. The outer command was parked on a 512 MB forecast reservation. |
| The same readiness run admitted another real slice. | About 05:51 the same service PID held grant `y0yhu_xPhX94uhdej9OKmA` at 3,713 MB reserved and 1,293 MB observed. The earlier grant had left the ledger. The run log had passed 1,100 seconds in `graph.host.plan`. The current progress reported 454,023 verified memo rows, 33 restored checkpoints, and 78 completed owner checks. Repeated progress lines within each stage reported the same counters. |
| Warden holds and host conditions added delay. | The readiness client observed seven hold notices including swap churn. A later Warden snapshot recorded cancellation of a graph pool child at 836 MB with 579.52 MB/s swap activity and critical pressure. The volume had 5.87 GiB free at the first sample and 6.68 GiB at the second, below the configured 13.5 GiB hard mark. Futile disk recoveries increased from 421 to 439. The last cycle returned zero bytes. |
| The previous readiness build incurred graph work before an execution refusal. | The previous workspace log recorded two `caching.daemon.service-required` failures after the plan had been answered and verified. One failure preceded an automatic retry. This is a separate readiness execution problem from graph-plan admission. |
| q6 made forward progress with one job. | The frozen run `20261216T043656348Z-32232-sp0m0k` independently reported a roughly 294 MB compiler unit held back by active swapping. By 05:51 it had completed replica-watcher, replica-converge, replica-entry, repo-profile, trust, process-JS-runtime, replica-daemon, and replica-undo artifacts. It was still compiling in that sample. |

The graph-plan observer attaches the slice worker and excludes the baseline service process tree. The observed reservations and replacement grant are consistent with that code. These observations establish pressure and repeated admission during a single outer plan. They do not establish an abandoned grant or show that the live readiness run used the precise stale-publication case below.

A held source cut cannot use the live sealed generation solely on the strength of the registry name. The selected graph scope includes the physical lane, and its facts must be checked against the selected cut. Reusing verified owner facts across physical lanes, reducing readiness restarts after daemon failures, and suppressing futile GC retries when the candidate evidence is unchanged are separate follow-on investigations. None requires relaxing a host floor.

## Avoided duplicate inventory verification

The selected shared reader previously verified its admission inventory before it examined the receipt's version and producer stamps. A stale producer or publication stamp can never pass the full verifier. The shared attempt could therefore verify hundreds of thousands of memo observations before declining to the writer, which would then recheck the inputs anyway.

The selected reader now makes the preliminary version and producer check while it retains the existing shared custody. A current canonical receipt reads only its small prefix before proceeding. An uncertain prefix reads no more than the receipt extent already admitted by the selected reader and applies the same complete JSON parser. This preserves current receipts in alternative key order, including the existing parser's duplicate-key behavior. The opened descriptor, final descriptor, and final named entry must identify the same file with the same size and timestamps. Cancellation is checked between reads.

Matching header bytes only permit the old verifier to proceed. It still checks the full producer schema, membership, graph checksum, scope, source observations, cache custody and final facts. A malformed tail on a matching header still fails there. The precheck runs only for retained selected publications and does not change the writer or graph plan grants.

## Verification

- Exact helper fixture exercised 11 cases with disposable receipts. The three stale version or producer cases entered zero inventory callbacks, versus 318,812 checks per callback in the synthetic model. Canonical and reordered current documents exercised the verification callback. A malformed suffix after a matching header went through normal complete authentication and failed.
- Atomic replacement during the descriptor read, a symbolic receipt, an oversized receipt, a truncated prefix, and cancellation all avoided the verification callback.
- The independent SQLite oracle reproduced every callback count. Runs `20261216T055117354Z-57720-j1nrbu` and `20261216T055117349Z-57721-putq1h`.
- Both production TypeScript modules parsed. Run `20261216T055233623Z-59833-5qwvge`. The fixture did not build a graph or mutate its live head. The change is in live source beyond the existing q6 frozen cut.
