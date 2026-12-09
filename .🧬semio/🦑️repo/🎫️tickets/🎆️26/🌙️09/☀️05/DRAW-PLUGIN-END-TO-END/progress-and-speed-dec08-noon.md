# Progress and Speed — Dec 8, 12:30

Follows `progress-and-speed-dec08.md` (morning). Details are in `status-dec07.md` and `status-dec08.md`.

## Progress

| Step | State |
|---|---|
| Draw crate code (`targets.rs`, tests, budget schema rows, json-text manifest path) | done earlier, not yet compiled natively in a full run |
| Nested native Cargo fixes (environment, PATH for nextest, profile selectors) | done; unit tests pass (8); not yet confirmed by a real compile |
| `activate-draw-react-prototype` (30 tasks: typegen, wasm stages, component, describe, registry, prepare, activate) | **not passed yet**; sixth attempt running since 11:51, in graph planning (527 of 858 owners at 12:28) |
| `@semio-tech/draw-js` tests | waits for the activation |
| Dev app on port 6064 and browser checks (draw, colour, undo/redo, English and German) | waits for the activation |
| Native and wasm32-wasip2 crate checks | waits; deliberately not run alongside, because memory admission would just queue it |
| Ticket close | at the end |

## Expected finish

- **Graph planning:** about 2 hours per attempt on this host (16 GB, load 10–14, one slice worker). This attempt should finish planning around 13:30–14:00. Execution of the 30 tasks, mostly cached, then takes perhaps 20–60 minutes.
- **If nothing external breaks:** the activation passes about 14:00–14:30. draw-js tests, serving and browser checks take 30–60 minutes after that, so I'd expect to finish about 15:00–16:00.
- **Realistic risk:** every attempt today was killed by something outside the draw code, each costing a full planning pass. Each further incident adds about 2–2.5 hours.

## Problems faced and fixed today

1. **"Original derivative source changed" (the root blocker since yesterday): fixed.**
   - The CAS adopter (`🗄️cas/🧲️adopt`) re-cloned every large file in reflink places on every run, because a clone has `nlink=1` and nothing remembered it was already adopted. That gave new inodes and ctimes every 3–7 minutes across `.cache/b/t/m`, including the custodied Nx SDK base.
   - Fix: a schema-declared per-place `exclude` list (`tool-installs` excludes `sdk` and `nx`) and a reflink clone ledger, so each file is cloned once.
   - Tests and the fixture `🧲️adopt/🧪️tests/🧫️clones.json` pass. The pristine base has not been rewritten since.
2. **Peer trace instrumentation crashed the graph service:** `__tr` = `appendFileSync` wrote to another ticket's `🗑️generated` folder, which was missing here. Worked around by creating the folder; the peer has since removed the tracing.
3. **Worktree-wide loss of about 76,900 files on this machine:** all root files and most plugin trees, during a replica reload. I watched the replica restore it (08:13–09:10) instead of racing it, then restarted.
4. **Stale-implementation restart, then graph-service exit during the restart** (11:15): retried.
5. **`Unsupported build option: --lang=en`:** the build now rejects `--lang`, which killed the 11:16 attempt right after a full planning pass. Ticket script fixed to use `SEMIO_LANGUAGE=en`.
6. Earlier (Dec 7 and the Dec 8 night): 13 issues, listed in `progress-and-speed-dec08.md`, including the nested Cargo admission and profile issues, the stale native-transpile directory, a missing import, peer half-edits and zombie hosts.

## What I anticipate

- Snapshot runs still re-plan whenever the live tree changes enough (about 3,500 files changed between runs), so each retry costs a full planning pass again.
- Memory admission: a peer's `cargo check` holding about 2.3 GB of grants stalls admission (3,276 MB floor on 16 GB). The wasm and component stages of the activation may wait for capacity.
- Disk: 11–16 GiB free against a 12 GiB reserve, so collectors run before each command. Fine for now; I'll prune old ticket outputs or runs if it drops.
- Possible next failures: the never-exercised wasm32-wasip2 stage of the draw component, descriptor acceptance, and the profile-selector fix meeting a real nextest run.

## Am I using all resources?

**Partially — honestly not saturated.**
- **CPU and memory:** effectively saturated by the build system itself (load 10–14, 41% memory free, the memory compressor active). Starting more `repo run` jobs in parallel makes everything slower: they share one slice-worker slot and memory admission, and they fight over the same graph service.
- **Agents:** none are running now. Earlier I used a Sonnet agent (nested Cargo fixes, which worked) and a Haiku-type exploration; one agent got stuck on a permission prompt and had to be stopped.
  - The work today was a serial chain of single blockers, each needing direct investigation. I could have run agents in parallel on read-only pre-checks (draw-js test code, wasm component descriptor, browser test plan) while planning ran, and I'll do that during this planning pass.

## Clean, long-term speed-ups (new today, adding to the 8 in the morning report)

1. **Make every mutating background sweeper respect custody.** The CAS adopter and other collectors must take the same resource lease the readers hold (`nx-sdk-snapshot:<hash>`), not only path excludes. One shared "custodied tree" registry in the schema, consulted by every sweeper.
2. **Idempotence as a tested contract for every periodic job:** a second run must change nothing (same inodes, ctimes and bytes). Add a framework test harness ("run twice, diff the stat tree") and apply it to all collectors, adopters and replica converge steps.
3. **Persist graph planning results across attempts and snapshots:** key the slice results by owner content hash, not by snapshot id, so a retry after an unrelated failure costs minutes, not 2 hours. Today about 8 hours went into re-planning the same graph.
4. **Validate options before planning:** `--lang` was rejected only at execution, after 2 hours of planning. Parse and validate all forwarded options up front (schema-first CLI catalogue), and fail in milliseconds.
5. **Ban live debug instrumentation in shared code:** a lint or replica pre-publish check refusing absolute ticket paths or `appendFileSync`-to-file traces in `🧰️framework`. Provide a framework trace facility that writes to the caller's own `🗑️generated` folder and never throws.
6. **Replica safety rails:** refuse to apply or publish a delete wave over N% of the tracked tree (or all root files) without an explicit marker; prefer an atomic swap of a re-materialised tree over delete-then-restore. Expose `repo replica status` in the native CLI; it is currently "Unknown command".
7. **Version skew in capacity grants** ("newer format 7, reader 6"): one schema-versioned grant format, readers that understand N and N−1, and a launcher that refuses to run a stale native generation.
8. **One "goal health" command for agents:** report in one call whether the tree is complete, the replica converged, the native CLI current, the graph warm and capacity available. Most of today's time went into finding these out by hand.
