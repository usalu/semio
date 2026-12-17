# CAD End-to-End: Progress, Outlook and Development-Speed Proposals (2026-12-14, ~17:55)

## 1. Progress

| Acceptance gate | State |
|---|---|
| Native/dev CAD unit suites (368 dev CAD, 6 extensions, 3 staged, 6 stale journal) | ✅ pass (direct runner) |
| `os-hub-ts:test-authenticated-cad` (release, live Hub, two clients, sqlite) | 🔄 run PID 85215: 17/18 dependencies passed, the remaining build tasks are running |
| `@semio-tech/cad-cad-rs:test-browser-acceptance` (en+de, undo) | ⏸️ stopped after 28 passing prototype tasks (memory contention); rerun after Hub |
| Managed `repo test-file` of the 4 CAD extension suites + in-source suites | ⏳ pending (needs a quiet host) |

The Hub run got further each attempt. Every early failure (storage quote, remote cache 401, gate selection, idml compile, release fonts) has been fixed. The last run proved the full Hub release build compiles (2023 units restored, 127 compiled). Only the release fonts artifact was missing when the test started.

## 2. Expected finish

- **Hub acceptance:** the units are cached, so the dependencies plus the Hub build take about 30–40 min, and the live two-client CAD test about 30 min. The first attempt ending in the `CAD_ROOT_E2E_COMPLETED_V1` marker could land in **about 1 h** (≈ 19:00) if no new defect appears.
- **Browser acceptance:** about 1–1.5 h after the Hub run, because its graph read and one wasm build remain.
- **Managed suites, promotion of the graph-staleness fix, fresh graph check, ticket close:** about 1 h after that.
- **Realistic end to end:** this evening (≈ 21:00–22:00), assuming at most one more defect. Each new defect found by a release run has cost 0.5–7 h, so this is not a promise.

## 3. Problems found and fixed today

| # | Problem | Fix | Evidence |
|---|---|---|---|
| 1 | Native storage receipt quoted a retired journal allocation, so every native build refused at "Planning build tool storage" | Non-refusing `nativeStorageOwnerRetiredV1` probe; writers re-quote under the exclusive charge lease ([native-allocation-quote.md](native-allocation-quote.md)) | storage planning passed; fresh `nx.json` written |
| 2 | Raising the refusal inside an admitted operation closed the whole process admission | Probe before the operation, never inside it | same |
| 3 | Remote cache: this machine (`g1-m16`) is retired for writes on the group server. The loopback single-flight front passed the 401 to Nx and failed tasks | 401/403 degrade to a local miss with a bilingual notice ([remote-cache-unauthorized.md](remote-cache-unauthorized.md)) | `channel-version-descriptors-check` passes |
| 4 | Hub gate demanded `repo run …`, but Nx children carry `nx run …` | Strict Nx-form selection plus per-coordinate bilingual refusal ([hub-cad-gate.md](hub-cad-gate.md)) | gate passed; law 6/6 |
| 5 | `semio-s-artifact-stdio-idml` still used the removed `ArtifactExecutable::from_function_pointer` | Bind via `ArtifactExecutable::named`, as gltf does | Hub release build compiled |
| 6 | Release fonts artifact not produced; raw ENOENT | `dependsOn: semio-os-infinite:fonts` plus a bilingual `missing` refusal ([hub-cad-fonts.md](hub-cad-fonts.md)); artifact built | manifest present |
| 7 | A sealed graph selection was reused after a member `project.json` changed, so the new `dependsOn` was ignored | Member-source check in `🔭️sealed-selection` ([graph-selection-staleness.md](graph-selection-staleness.md)) | 5 tests pass; **not yet promoted** |
| 8 | Earlier today: `reclaimHostGrantV1` missing, warden `hardHandoff` regression, graph-wait handoff hang, budget row, stale native journal, spatial session wasm owner | see [session-2026-12-14.md](session-2026-12-14.md) | tests pass |

Operational problems handled:
- **Mac idle-sleep:** paused the runs; keep-awake is now held.
- **`semio` MCP launcher:** restarted repeatedly and each time started its own 2.5–6.5 GB graph and cargo builds; I stopped it.
- **Two release runs at once:** they serialised to one rustc and about 35 crates/h, so I stopped the browser run.
- **Lane disk image:** a second cargo lane could not start next to the Hub run.

## 4. Anticipated risks

- **The live two-client CAD test** has not yet run past bootstrap on this host. Expect test-level defects: timing, the bootstrap font, sqlite backend or undo.
- **Browser acceptance** may need the same release/prototype artifact fixes as the Hub, for example prototype fonts (already present).
- **Promoting the staleness fix** restarts graph generations. It also adds a conservative reselect, which makes the first read after any manifest edit slower.
- **Peers keep changing shared crates.** The idml break was one; another API change can break a 30–60 min release build again.

## 5. Am I using all resources?

**No, and only partly by choice.** Host: 10 cores, 16 GB. The hard limit is memory:
- **Memory:** the graph read alone needs about 6.5 GB, and single crates need 5.9–8.1 GB (`stdio-pdf`, `stdio-semio`), against a 3.3 GB floor. Two heavy jobs at once ran *slower* than one, so I deliberately serialise heavy work.
- **Fleet:** 0 of 9 workers are present, so nothing can be offloaded. The remote cache is read-only for this machine (identity retired), and nx single-flight is unavailable.
- **Agents:** I ran one Sonnet agent per defect, in sequence, because each defect only becomes visible after a long run. Parallel agents running repo tests would compete for the same memory and graph slot. I kept agents to reading code and running direct bun tests, without promotion while a run is live. More agents would not have made the critical path shorter.
- **CPU:** mostly underused (load 1–3 of 10), because memory admission, not CPU, decides the pace.

## 6. Clean long-term proposals to speed up development

Ordered by expected impact on agent throughput.

1. **Fail fast before expensive work: a pre-flight for acceptance targets.**
   - Before any 30 min+ release run, check statically and in seconds:
     - the dependency closure contains every artifact producer the test reads, declared schema-first as `reads` next to `dependsOn` and verified by a law;
     - every crate in the release closure passes `cargo check` (cached per unit);
     - gates and selections accept the real Nx invocation form.
   - Today four of the six run failures (1, 4, 5, 6) were detectable in under 5 min, but each cost a 0.5–7 h run.

2. **A memory-aware single scheduler for all heavy work on a host.**
   - The graph read, cargo units, MCP servers and dev services should all go through one broker with priorities, so a foreground acceptance run preempts background builds.
   - Today the MCP launcher, a second acceptance run and lane disk images competed with no notion of priority.
   - Add `repo capacity reserve --exclusive` for acceptance runs.

3. **Shrink the peak memory of the graph read and of the giant crates.**
   - Stream or shard the owner scan so a slice read fits in about 2 GB instead of 6.5 GB.
   - Split `stdio-semio` (8.1 GB) and `stdio-pdf` (5.9 GB) into smaller crates.
   - Both directly limit how many jobs a 16 GB machine can run at once.

4. **Make the fleet and remote cache dependable, or detect their absence immediately.**
   - Today the machine is retired for cache writes and no fleet worker is present, so every unit is compiled locally and never shared.
   - Each machine should repair or renew its own cache identity automatically, and show "fleet absent / cache read-only" in one line at run start.

5. **Incremental acceptance: resumable phases with persisted checkpoints.**
   - The authenticated CAD run should resume from its last green phase (deps, Hub build, server boot, test) instead of starting over after every fix.
   - Checkpoints can be keyed by the inputs of each phase.

6. **Cache invalidation correctness as a tested invariant.**
   - The sealed-selection staleness (problem 7) silently ran a stale plan.
   - Add a generic property test: changing any input file of a sealed artifact must change its receipt.
   - Run it for every sealed cache (graph selection, nx graph, unit cache, receipts).

7. **Shared-crate API changes must ship with all their call sites.**
   - A peer removed `ArtifactExecutable::from_function_pointer` while idml still used it.
   - A workspace-wide `cargo check` gate on public API changes would have caught it.
   - So would a `repo affected --check` that compiles every dependent crate before the change is declared done.

8. **Agent ergonomics.**
   - Keep-awake by default while a background run is held by an agent.
   - A `repo run --notify` that emits structured phase/finish events, instead of agents tailing logs.
   - One short machine-readable failure summary per run, the first real cause without stack noise, so agents spend fewer tokens on 90 000-line logs.
   - MCP servers must not build or read the graph on startup while an exclusive reservation is held.

## 7. Next steps

1. Watch the Hub run to `CAD_ROOT_E2E_COMPLETED_V1`, then fix any test-level defect.
2. Promote the sealed-selection fix, then confirm the fresh graph carries the fonts dependency.
3. Rerun browser acceptance (en+de, undo).
4. Run the managed suites, clean `🗑️generated`, close the ticket.
