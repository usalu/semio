# Play Release: Progress, Problems, Outlook and Speed (2026-12-06 06:25)

## Progress

- Release attempt started 03:08 (after four fixes tonight). It passed the snapshot, dependency sync, graph and source admission and is in the native build, resuming component run `wwlcqUy` (the 21:28 run's directory) at its prerequisite jobs (`fonts` running). Units: 3,935 compiled and 1,464 reused so far, all cached from last night.
- The host stalled from about 03:45 to 06:20; every process, including shells, stopped at once and resumed together. Most likely idle sleep. The session now holds a keep-awake for its lifetime.
- Swap 5.5 of 7.2 GB, disk 13 GB free (was 8.5; app caches removed), fseventsd small.

## Expected finish

| Phase | Estimate |
|---|---|
| Remaining prerequisite jobs (puzzle-wasm resumes mid-compile, cached units) | 1–2 h |
| Lean WASI pass 1 (16 roots) | 1.5–2.5 h |
| Pass 2 (31 roots) and 26 isolated passes | 2–4 h |
| Verify, export, deploy copy | 30–60 min |

Earliest success is around 11:00–14:00 today if no new blocker appears. The WASI passes have never completed on this host, so expect at least one more source or capacity issue.

## Fixed since 17:40 yesterday

1. **Launcher installed mid-run (my error).** Release jobs call `repo`; the launcher I installed at 00:05 needs a `consumerSchema` field the 21:28 snapshot lacked, so `map-tiles` failed at 01:11 after 3 h 45 min. Rule now: never install a launcher during a run; follow-up: frozen runs bind their launcher (launcher-source-binding-2026-12-06.md).
2. **Shared dependency generations linked into the live tree.** An uncommitted 22:35 change dropped the checkout root from the generation key, so snapshot lanes used the live checkout's generation and its absolute workspace links. Symptoms: provider confinement refusal, then a restart loop, then source admission leaving the snapshot. The link root is back in the key; the foreign-checkout rebase workaround is removed (generation-link-root-key-2026-12-06.md, provider-link-confinement-2026-12-06.md).
3. **Lane binding restart loop.** Generation receipts are now per consumer, and the lane keeps an existing `node_modules` link instead of replacing it with a folder (lane-binding-loop-2026-12-06.md).
4. **Spurious EPERM at end of directory listing.** `readdir` now needs two agreeing reads before failing, and failures name the directory (workspace-edges-eperm-2026-12-06.md).
5. Disk: removed ~4.5 GB of third-party app caches.

Older fixes: 📊️progress-and-speed-2026-12-05-1740.md and earlier reports.

## Anticipated

- puzzle-wasm `wasm-bindgen` peak (killed once before); Energy initialization and mutations peaks (8.2 and 7.7 GB) on a 16 GB host.
- Concurrent uncommitted edits by other machines in repo tooling (tonight's four blockers all came from them or from my launcher install).
- Disk headroom: 13 GB; the passes forecast more.
- Unverified items (pending-verifications-2026-12-04.md): whole storage reading test file (broken by a concurrent edit), generation suite, typechecks, producer-side link confinement check, per-consumer workspace links.

## Resource use

Memory is the bottleneck: one release, 1–3 compiler jobs as the capacity broker allows, swap near full. Tonight I used 5 Sonnet agents, one at a time, each for a specific blocker. More parallel heavy work got everything killed before. The peer sessions are paused until the release succeeds; their queued carves are ready. Builds can't be offloaded to the fleet (`repo fleet run` has no build operation); the fleet only contributes through the remote cache. Two idle `semio` MCP servers hold 768 MB each in old-format capacity grants.

## Long-term speed-ups (ranked)

1. **Fleet build offload with artifact return.** Run releases on large workers, not 16 GB hosts; this alone removes most of the delays.
2. **Frozen executions are hermetic.** A snapshot run binds its launcher, tool code and dependency generations by digest, and never resolves into the live tree. Tonight's four blockers were all leaks between live and frozen state.
3. **Stage-first for repo tooling.** Changes to the build system itself land only through `repo stage` with its own tests, never as half-applied live edits that every machine runs at once.
4. **Content addressing must cover every input.** A cache or generation key includes everything its content depends on (the link root here); add a check at the producer that fails when content escapes its key.
5. **Bounded, resumable, shared graph planning** under about 2 GB, one sealed graph per source digest reused fleet-wide.
6. **Diagnosable errors.** Every refusal names its path and failing condition (done for two tonight); internal error references should resolve to a stored report.
7. **Host hygiene by policy.** Keep-awake during builds, no-log volume for scratch (fseventsd), one heavy job per small host through a coordinator queue, capacity grants upgraded so idle daemons don't hold memory.
8. **Carve units under 4 GB peak** (31 offenders) so every unit fits a 16 GB worker, then flip the 16 GB budget to enforcing.
