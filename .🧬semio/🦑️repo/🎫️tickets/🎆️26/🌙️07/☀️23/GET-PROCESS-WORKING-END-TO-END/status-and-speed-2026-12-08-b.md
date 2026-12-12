# Status and speed, 2026-12-08 12:30 (follow-up to status-and-speed-2026-12-08.md)

## Progress on the goal

| Area | State |
|---|---|
| Extension mechanism (catalogs, parameters, rules, inference) | Done. The 4 extensions (metal, wood, concrete, robotic) have rich bilingual catalogs; native tests pass. |
| Chrome scenarios | 28 of 29 files pass. `machines-all` fails at step 770 of 806 (receiving scope in long sessions). |
| Receiving-scope fix | Code and tests are written. Its verification build is queued (attempt 23). After it: a dev rebuild (about 1 h) and a re-run of `machines-all`. |
| Placement preview | Native time per move fell from 821 ms to 22 ms (37×). See preview-latency-2026-12-08.md. The editor's own work is about 5 ms; the remaining 17 ms is framework dispatch, which a new agent is profiling. Chrome is not yet re-measured. The full editor crate suite is running. |
| Two-human Hub journey | `os-hub:dev` has been building for about 56 min and is in the import inventory phase. The journeys (edit, reconnect and cross-undo in en; edit in de) start once the Hub is listening on 8787. |

## Expected finish

The expected finish is about 4–6 h from now, assuming no new tooling breakage:
- **Receiving-scope build, then dev rebuild, then `machines-all`:** about 2.5 h.
- **Hub up, then the four journeys:** about 1.5 h.
- **Dispatch fast path:** about 2–3 h.
- **Final Chrome sweep, then ticket close:** about 1 h.

The critical path is the serial cargo and LTO builds on a 16 GB, 10-core machine.

## Problems since the last report, and fixes

The capacity entries below are tooling and framework problems outside the plugin itself. I fixed them because they blocked the process work.

| Problem | Fix | Report |
|---|---|---|
| A nested `repo cargo` (re-executed from a snapshot) resolved another disk image than its parent and queued behind its own parent for 36.8 GiB | A live held reservation now nests whatever image the nested command resolves. 7/7 tests pass. | (this file) |
| Disk deadlock: the home Rust image was full of the waiting commands' own lanes, and relocation skipped lanes with queued commands | A command relocates its own lane to a shard image before it queues; the reclaim relocates other lanes under pressure. Verified live: free space went from 3.5 to 13 GiB, and the metal tests pass 10/10. | lane-shard-images-2026-12-08.md |
| `deps-wasm` failed with "different compiler store": the receipt stored absolute paths from an old cache root | The store identity is now a minted id that moves with the directory. The receipt is v2, and a stale receipt is reset automatically. Verified live: wasm-bindgen 0.2.129 is installed. | compiler-store-receipt-2026-12-08.md |
| Hub graph planning took 2 h with re-plans: every live-tree edit changed the snapshot key | The key is now a graph identity built only from manifests and task configs, and child runs share the parent's plan. Tests pass; the live speedup is still to be measured. | graph-snapshot-reuse-2026-12-08.md |
| The resource-leases suite was red: one stale test, plus a waiter that overtook a live claim when the writer pid was gone | The test is fixed. A queue ticket now leaves only once its claim lock is reaped. | resource-leases-retired-2026-12-08.md |
| The framework typecheck was red (3 errors) | All 3 are fixed and the typecheck is clean. 3 runtime test failures remain, and an agent is fixing them. | typecheck-errors-2026-12-08.md |
| Placement preview took 1.6 s per move in Chrome | The UI scope is narrowed, the catalog decode is memoized, and the assessment runs once per move. | preview-latency-2026-12-08.md |
| Two type errors in the shard image/gc tests | Fixed (typed `toBe` and the oracle cast). | (this file) |

## Anticipated risks

- **Hub build:** it may still hit planning or disk stalls. The graph-identity key and the lane relocation are its first real test.
- **Plan reuse:** the graph identity ignores import edits, so a reused plan can lag a peer's new import until a manifest changes. I'll watch for this on the Hub run.
- **Memory:** a 16 GB machine with fat-LTO component builds (about 8 GB) means compilers crash under memory pressure. One crash has already happened. Capacity admission serialises the builds, but its estimates are coarse.
- **Live-tree churn:** other machines' broken edits make `repo` wait in the edit-health gate, which costs minutes per run.

## Resource use

- **Agents:** 5 running (receiving scope, two-human, dispatch overhead, preview suite, typecheck follow-up), all Sonnet. Coordination runs here on Opus.
- **CPU:** the load average is 10 on 10 cores, so the machine is saturated.
- **Memory:** about 0.1 GB free. Builds queue for memory admission, so memory is the binding limit.
- **Disk:** the host has 21 GiB free and the Rust image 12 of 40 GiB.
- **Cargo:** runs one at a time by design; parallel cargo filled the disk and crashed compilers. More agents would only queue on the same build slot, so the agents that do not build are kept to read, profile and test-file work.

## Clean long-term ways to raise development speed

1. **Shared remote build cache across the fleet.** With 50+ machines building the same crates, a content-addressed, sharded artifact store keyed by compiler, flags and inputs would remove most local cargo and LTO time. This is the biggest win, because every agent here spends most of its time waiting for builds.
2. **Build-free test oracles.** Run language-agnostic tests (fixtures plus oracle) against a prebuilt runtime binary, so that TS and Python checks never wait for a Rust build.
3. **Crate splitting at the fat LTO boundary.** `semio_hub_process_component` takes about 30 min and 8 GB, and repo-cli hits its size gate. Split them by domain and make fat LTO a release-only setting, using thin LTO or none for prototype and dev.
4. **Incremental snapshot of the live tree.** The snapshot re-verifies every 30 min and new `[[test]]` targets are invisible until then. Keep the snapshot updated from the replica daemon's change feed instead.
5. **A protected-edit check before replication.** Broken in-flight edits block every `repo` call on 50+ machines through the edit-health gate. Typecheck each edit locally before the replica daemon publishes it, or publish edits atomically per change set.
6. **Admission estimates from measurement.** Learn per-target memory and disk peaks (the growth history already exists for disk) and use them for memory too. Pack builds by measured need instead of coarse defaults; this removes the out-of-memory crashes and the over-reservation.
7. **One fixture-replay harness for latency budgets.** Make "work counts plus a generous time bound" tests (like `placement_latency`) a standard template per editor, so performance regressions are caught natively without Chrome.
8. **Reconnect the repo and semio MCP servers on their own.** The ticket tools are down, so tickets are edited by hand. The MCP servers should reconnect automatically and should not depend on the `repo` binary that agents rebuild.
