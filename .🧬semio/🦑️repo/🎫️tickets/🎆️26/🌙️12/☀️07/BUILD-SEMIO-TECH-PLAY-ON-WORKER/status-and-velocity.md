# 📊 Status and Development Velocity

As of 2026-12-07 17:55 PST. The attempt-by-attempt log is in `worker-play-build-findings.md`.

## Progress

| Stage | State |
|---|---|
| Native `repo` install, repo MCP | works (generation `c1810e6a`) |
| Source snapshot, bootstrap, store gate | works |
| Graph planning (565 owners, budget 1000) | works, planned and verified |
| Nx execution: dependency tasks | 16 of 30 pass (attempt 15: 14) |
| Remaining blockers | 2: native capacity-policy drift refusal, offline Cargo registry missing `parry3d` |
| Not yet reached | `deps-wasm` (wasm-bindgen 0.2.129), `deps-wasm-opt`, `deps-trunk`, the three wasm crates, `semio-tech-play:build` itself |

ETA: the two fixes take about 1 h, the attempt 17 build about 1–2 h. Expect one or two more new blockers in the wasm and release stages: `wasm-opt` memory on 16 GB, trunk, publishing back to the live tree. A realistic finish is 3–5 h from now, if no new class of failure appears.

## Problems Fixed (16 Root Causes)

1. `native-producer/targets.rs` missing, so the native install was broken.
2. Admission schema over the 256 KiB source boundary; split per concern.
3. Installer ownership contract (launcher seed).
4. Snapshot bootstrap root (`buildBootstrapRootV1`).
5. Graph client following a replaced, quiet service (1 h stall).
6. Store gate sharing an `ok` verdict, so processes blocked in `openat` on the NFS fleet store.
7. Owner discovery missing taxonomy generator owners.
8. Cargo argument bound below real invocations.
9. Growth ledger borrowing from a non-borrowable parent.
10. Cache instance topology fact (the stale `/etc` exports need sudo, which is yours).
11. Nx artifact and capability roots derived from the snapshot (`machineRootOfV1`).
12. Graph reader issued for the snapshot root, while the consumer looked under the live root.
13. Systematic machine-root sweep: store primitives, publication namespace, leases, maintenance.
14. Graph budget overrun: `graph-generate` declared no execution kind, which pulled in Cargo closures; 1354 owners down to 565.
15. Nx command runner ran snapshot commands from the live cwd (`callerSourcePathV1`).
16. Graph cache headroom: host floor 24 to 8 GiB, plus an LRU retirement class for selections (442 MiB reclaimed); native binary freshness (the readiness stage follows the Rust sources; the installer verifies the active generation); lease directories with explicit roots.

All reports are in this ticket folder, one md per root cause.

## Resource Use

- CPU and memory are saturated. The 16 GB host sits at load 8–11 with swap pressure. The capacity gate queues every heavy job (`repo run`, `test-rust`, typecheck) behind the graph plan (about 6–8 GB) and fleet jobs (edit-health typecheck at 4 GB, replica test-file work).
- Agents: 2 Sonnet agents now, peaking at 4. More parallel agents would not help on this host. Each one queues behind the same memory gate, and their live edits make running builds re-plan; attempt 15 and `deps-wasm` re-planned 4 times because sources moved mid-run. The bottleneck is serial: one build attempt at a time reveals the next failure.
- Haiku agents: unused. Every blocker so far needed a code fix; read-only audits would not have shortened the critical path.

## Clean Long-Term Speed-Ups for Future Agents

0. **Agents typecheck every touched file before reporting done.** One agent's test edit with 5 type errors flagged this machine as broken in fleet edit-health and held other runs. Make `repo typecheck` over the touched set a hard exit condition for agent turns, enforced by the edit-health gate per writer, not left to briefs.

Ordered by expected impact for fleet workers like this one (16 GB macOS).

1. **One root model, enforced by types.** Six of the 16 fixes were snapshot-versus-live root confusion. Replace bare `workspace: string` parameters with two branded types, `SourceRoot` and `MachineRoot`, issued only by the invocation authority. A function that opens a store or lease accepts only `MachineRoot`; a manifest reader accepts only `SourceRoot`. The compiler then rejects the bug class this ticket fixed six times at run time.
2. **Data over embedded copies in native binaries.** The native binary refuses when the checkout's capacity policy differs from the one it embeds. With dozens of agents editing policies daily, this breaks every worker most of the time. Native code should validate data against its compiled schema shape at runtime and refuse only on shape incompatibility (fix in progress).
3. **A fast end-to-end smoke target.** A 30-task release build is the only thing that catches these integration failures, and each attempt costs 15–120 min. Add `repo smoke play`: a tiny release fixture with one Cargo crate, one wasm crate and one generator, run under snapshot execution. Fleet CI on every landing would surface root, grant, registry and staleness bugs in minutes, before a worker hits them.
4. **Fail fast with a full failure list.** Nx bails after the first failing wave, and the store-receipt repair loop then re-plans for 30+ min. Run all independent tasks to completion (no bail), report every root cause at once, and never auto-repair after a non-retryable failure. That turns three attempts into one.
5. **Stable sources during a run.** Live edits by other agents make running commands re-plan ("authorizer sources changed", "sources of the build implementation moved"). Bind a whole `repo run` to the sealed implementation it started with, never re-admitting mid-run, and surface new seals only to the next command.
6. **Native binary dispatch by source identity.** Embed a source digest in each native generation. On dispatch, if the checkout's native sources moved, run the sealed TS path, or a fleet-built generation from the store, instead of stale Rust. A fleet-built native artifact per landing removes the 13-minute per-worker rebuild.
7. **Offline-safe Cargo.** Every offline route must first ensure the registry holds the locked graph (fix in progress). Better still, the fleet store serves a vendored registry snapshot per `Cargo.lock` digest, so workers never fetch online mid-build.
8. **Bounded caches by construction.** Every cache partition declares a retirement class for every member role in its schema, and a schema test fails if a written role has none. The graph cache leaked 3.6 GiB because three roles had no class.
9. **Memory budget for planning.** The graph plan alone needs 6–8 GB on a 16 GB worker. Serve the plan from the fleet (a sealed graph per source digest is already published) and let workers download it instead of computing it. That frees half the host for execution.
10. **Test isolation by explicit roots.** Many test files fail only in snapshot lanes because ambient env (`SEMIO_SOURCE_SNAPSHOT_LIVE_ROOT`) redirects private test roots into the live store. With item 1, private test repositories pass explicit roots and never read ambient lane state.
11. **Agent tooling.**
    - `repo why-failed <run>` prints the deduplicated root causes of a run, without ANSI noise.
    - `repo status --native` shows native staleness, cache headroom and capacity holders.
    - Shell-free waits: agents should not spawn `until pgrep …` loops.
    - The repo MCP should reconnect after a native reinstall; it has been disconnected for this whole ticket.
