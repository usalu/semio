# PDF Editor Progress and Development Speed

13 December 2026, 21:37 UTC

## Progress and what changed

- The retained preview at http://127.0.0.1:62285/ returned HTTP 200. Its earlier English and German large-PDF journeys passed 8/8 each for opening, rendering, editing, export, and reopen. Independent pypdf and PyMuPDF checks validated the exported PDF, the exact original byte prefix, and preserved pages 2–65. The large Source-panel journey on that preview stopped after 2/6 checks when its browser worker hit the guest memory limit.
- The current staged native PDF 1.7 editor passed 3/3 tests in run `20261213T203110936Z-54779-qrpaic`. I fixed retained source ownership across incremental publication, cancellation during serialization and publication, and replacement by a new revision. Addressed page delivery and snapshot lease return are covered. The corrected native code still needs to run inside the actual browser worker.
- I also restored and tested normal request admission, grouped factory publication, and per-receipt WebAssembly selection. Seven focused checks passed on managed snapshot `ab36bb2ec205`. The repaired route still needs a fresh matching component and an official launcher run.
- I built the exact browser acceptance runner for large Source and small Apply/export journeys in English and German. It checks final outbound Source dispatch, addressed page delivery, the displayed Source checksum, export with the independent parsers, and reopen in a fresh editor. The worker diagnostics and post-link materialization stages have focused test evidence. The four real journeys are pending.
- I verified the 30 native-stage files against the frozen archive and shared base hashes. The local recovery archive preserves the exact source and publication changes. I forked the compiler experiment into a separate ticket-local stage and restored nine archived base blobs there. The current preview, its data, and the original candidate were preserved. The replica has incoming changes and outbound publication remains unconfirmed. See [the recovery evidence](pdf-managed-proof-and-replica-recovery-2117.md).

## Finish criteria and estimate

1. Build the exact PDF 1.7 editor component. Two governed attempts timed out on the aggregate Rust unit's 5,924 MB compiler estimate before that unit compiled. A 6,200 MB up-front reservation then failed after 180 seconds because the host could grant at most 3,459 MB in that run. Capture `20261213T213021720Z-15766-wijbk2` and its browser watcher are terminal. The capture produced no component.
2. Keep the 1.4 and 1.7 declaration and codec behavior intact while removing the aggregate Rust package from the three 1.7 editor dependency paths. The implementation is in progress on the isolated stage. Its effect on compiler memory is unmeasured. The retained archive and unchanged candidate give us a second build route on a suitable worker.
3. Materialize the exact component, pass the four browser journeys, and verify that the standard launcher selects the same editor with coherent build receipts. Then recheck shared preimages and publication against coordinator state.

Once a build is admitted, allow roughly **20–40 minutes** for component build, materialization, and the first browser verdict. This is a planning range informed by the previous 18-minute build attempt and excludes time to obtain capacity, validating the split, any new failures, and the standard launcher recut. There is no reliable finish time yet. The next measurable milestone is a compiler plan that fits available capacity or a successful admission on an eligible worker.

## Resource use

The host has 10 CPU cores and 16 GB of RAM. The 21:36 UTC capacity sample had 7,136 MB OS-available before the broker's floor and commitments, 3,672 MB reachable under its policy, and 43.4 GB disk free. The limiting resource was compiler memory. Extra Cargo jobs would compete for that memory. Native work, browser and publication validation, compiler decomposition, and read-only audits have been split among Terra High and Low agents. The work continues through native tools. The latest full census available to the audit showed zero ready or idle workers, and the fleet scheduler detail returned HTTP 401. Host CPU is below full utilization while compilation is held by memory admission. I found no zombie processes in the last process audit.

## Clean improvements, in priority order

| Improvement | Work and success measure |
| --- | --- |
| Exact-target build planning and smaller Rust units | Resolve the target closure, cache state, per-unit memory estimates and their provenance before launching. Surface the first unit that does not fit, the actual shortfall, and eligible workers. Move PDF declarations and format implementations behind schema-driven compile boundaries. Measure cold and warm latency, peak RSS, and admission success on 16 GB hosts. Verify registration and codec equivalence against the full build. |
| Authenticated fleet readiness and predictable fallback | Publish fresh scheduler and worker readiness with credentials, supported capabilities, measured memory, queue age, and bootstrap-stage failures. Provide an actionable result on credential failure and select the native fallback immediately when no eligible fleet worker exists. Track eligible workers per supported platform, successful offload, and reason-coded fallback rates. |
| A fast development loop with the same acceptance contract | Make one command run exact-target native laws and an isolated browser smoke test on a small PDF, keeping the real transport and receipts. Run the larger multilingual, cancellation, and export journeys against the same content IDs when the candidate changes. Track time to first useful failure, cache hit rates, and acceptance duration. |
| Snapshot and product custody built into the tools | Make a guarded stage retain base blobs, recheck preimages on publish, and show separate local, built, and replica-acknowledged states. Link each test and browser output to the same source hash, factory and build receipt. Track missing bases, stale or mismatched product selection, and convergence delay. |

## 21:40 UTC checkpoint

The dependency split is prepared as an 11-file candidate in a shorter, ignored ticket staging input. The declaration crate has 40 direct dependencies. The previous aggregate has 77. These counts describe the dependency boundary; compiler peak and format equivalence still need verification. The longest staged absolute path is 254 UTF-16 code units. The change bundle retains candidate and preimage bytes under the ticket’s generated directory. The offline managed lock resolution started as `20261213T214014632Z-55921-57j2xu`. The next gate is to verify the resolved editor graph and run an admitted compiler check.

The recovered coordinator reports the replica daemon running and its checkpoint converged. The local origin remains retired for outbound modified files. I rehashed the 47-entry recovery archive and checked it for corrupt members. The staged experiment writes no shared source files.

Managed verification run `20261213T214120340Z-58221-flq5es` is queued behind lock resolution. It checks the exact Wasm dependency graph for the new declaration and the absence of the old aggregate, then starts a single-job Wasm type check on success.
