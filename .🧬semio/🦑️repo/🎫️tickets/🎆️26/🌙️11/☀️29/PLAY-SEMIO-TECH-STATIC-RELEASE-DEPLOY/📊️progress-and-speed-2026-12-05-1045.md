# Play Release: Progress, Problems, Outlook and Speed (2026-12-05 10:45)

## Progress

- fseventsd was restarted at 10:42 (22 GB to 3.6 MB; swap 19.4 to 5.3 GB). Release attempt 1 of the retry loop (`run-release-retry.sh`) started 10:42:29 and is capturing its snapshot.
- Every earlier blocker of the release path is fixed and was verified by a real run getting past it: frozen snapshot execution, owner-only planning, snapshot inventory, lane dependency binding, `.nx` tooling link, batched lockfile refresh and lean-by-default WASI links (see 📊️status-2026-12-05-0405.md).
- No release has reached Cargo compilation yet. The previous successful-looking runs (Nov 29 to Dec 2) compiled the browser jobs and the first lean WASI pass, so cached units exist for part of the graph; the Rust image was not yet retired.

## Expected finish

| Phase | Estimate | Basis |
|---|---|---|
| Snapshot, binding restart, graph | 20–35 min | today's attempts |
| 14 prerequisite jobs (5 browser WASM, fonts, map, bundle, …) | 1–2 h | Dec 2 run |
| Lean WASI pass 1 (16 roots, about 3,200 units) | 1.5–2.5 h, less with warm cache | Dec 2 run (84 min at about 42 %) |
| Pass 2 (31 roots, now lean) and 26 isolated passes | 2–4 h | forecast only, never run |
| Cohort verification, export, deploy copy | 30–60 min | release-handoff-2026-12-04.md |

Realistic total: about 6–9 h, so this evening at the earliest. This is not a commitment: pass 2 and the isolated passes have never completed, and fseventsd grows back at about 1–2 GB per hour, so a second reset may be needed during the run.

## Problems faced and fixed (chronological)

1. `repo` CLI broken by a module move (`🚪️door/🚀️launch` to `📥️caller/🚪️command`); 6 importers fixed and tests moved.
2. Disk 8 GB free; source snapshots 22.7 GB over budget; collected to 31 GB free.
3. Builds ran on the live tree, which 50+ machines edit; added first-class snapshot execution (`--source=snapshot`, `executionSource`).
4. Full graph read cannot finish on 16 GB (5.5 GB slice worker, killed and restarted from zero); owner-only planning plus a resume fix (immutable vouch) and post-owner peak reductions.
5. Snapshot inventory looped on live changes; it now binds to the immutable lane.
6. Spotlight indexing 182k-file lanes; `.metadata_never_index` on machine-state roots.
7. Full lane re-clone on log compaction; reconcile by manifest diff.
8. Edit-health grant charged 4 GB statically for a daemon; now measured by descendants.
9. Lane `node_modules` rebound each pass (restart loop); per-lane generation kept.
10. Nx in the lane resolved from the dependency generation without the tooling marker; `.nx` linked into lanes.
11. One restart per lagging Cargo.lock; batch refresh.
12. Release stale catalog (verify vs. build in separate lanes); verify regenerates.
13. 30 thin-LTO WASI roots forecast 6 GB each; lean by default with explicit thin opt-out (landed).
14. Crates over limits (WFC ×3, procedural, architect schema); carved; lock checker false positive fixed.
15. Slow lands (full walks after interrupted lands, 1.5 s journal fence); marker and manifest kept, journal-driven refresh (landed ×2).
16. Stale-count consumption test; data-derived oracle (landed).
17. fseventsd grew to 22 GB (root-only); diagnosed, documented, own ticket opened for test sandboxes on a no-log volume; reset by the user.

## Anticipated risks

- Never-compiled carves: Energy snapshot-state, WFC fill, procedural descriptor. The release is their first compile; a compile error stops the cohort.
- Energy initialization (8.2 GB) and mutations (7.7 GB) peaks; with fseventsd reset the host can fund them alone; their carves are staged, not landed.
- Disk: free space about 25 GB; the 96 GB Rust image is oversize and retired at the next quiet moment, so the release may start cold.
- fseventsd regrowth; the loop parks automatically above 6 GB.

## Resource use

- CPU is not the limit; memory is. One compiler slot under the capacity broker is the safe maximum on this host; more slots got everything killed today.
- Agents: up to 8 concurrent Sonnet/Haiku agents plus 2 peer sessions earlier; each Claude agent costs host memory, so during the release they are paused or edit-only.
- Fleet: `repo fleet run` only dispatches 11 maintenance operations, so builds cannot be offloaded; native fallback is used.

## Long-term speed-ups (ranked)

1. **Fleet build offload with artefact return.** A declared `run` operation for whole tasks, with a content-addressed result transfer, so a release runs on a 48 GB worker instead of this 16 GB host. This is the biggest lever.
2. **Bounded graph read.** Make planning stream per owner and resume, with a hard memory ceiling of about 2 GB; a durable, shared sealed graph per source digest, so one machine reads and every machine reuses it.
3. **Content-addressed prerequisite reuse.** Skip release jobs and prerequisite passes whose exact input and toolchain receipt was already published (browser WASM, fonts, map, bundle).
4. **fseventsd hygiene.** Test sandboxes and scratch on a no-log image volume; fewer full-lane clones; per-client attribution (ticket opened).
5. **Smaller compile units.** Land the staged Energy, TXT and member carves, measured in a stage with `repo stage cargo`; generic-erased cores in framework crates.
6. **Stage-first workflow everywhere.** `repo stage lock`, `stage cargo` and journal-driven `repo land` now exist; make them the default path for agents, so the live tree is never half-carved.
7. **Accurate progress.** The heartbeat names the running phase (staged); per-phase timings feed forecasts.
8. **Agent hygiene rules.** Agents run heavy commands only through one coordinator queue per host, never in parallel on 16 GB hosts, and edit live only through stages.
