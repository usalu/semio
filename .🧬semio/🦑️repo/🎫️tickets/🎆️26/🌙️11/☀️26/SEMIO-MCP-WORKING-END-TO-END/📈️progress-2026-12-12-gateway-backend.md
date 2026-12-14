# 📈️ Gateway Backend Bring-Up on g1-m14 (2026-12-12, evening)

## Blockers found and fixed

1. **Gateway build stuck on the project-graph slice (7876 s with no report).**
   - The slice worker had no silence deadline, so the build waited until the graph service went into an `adopted` restart loop and failed.
   - Fixed by a sub-agent: silent slice workers are now ended and replaced after `sliceSilence.milliseconds` (600 s).
   - Details: `🔎️graph-slice-stall-2026-12-12.md`.
   - The chain no longer runs the graph-routed gateway build, because `repo dev mcp stdio os` compiles the gateway itself (`🔁️chain8-2026-12-12.sh`).
2. **Backend refused with `storage.original-cache-charge-disagrees-with-global-policy`.**
   - The `products` image was grown in place, but its charge receipt still recorded the old artifact budget.
   - Archivist commit 31ba7e906843 had narrowed the elastic re-quote in `📦️budget/📥️opening/🟦️.ts` to `graph||rust`, even though `products` is still elastic. Earlier commits and the git index re-quote `products`.
   - Fix: re-quote every elastic partition (`graph||products||rust`). Layout test updated. Layout (3) and regrow (4) tests pass.
3. **Re-quote refused with "Exact committed native regrow predecessor within capacity required".**
   - The `products` image on m14 still carried the development persistent-state charge from before the dedicated `state` partition existed: receipt 12,881,756,160 + state 1,075,838,976 = the whole image.
   - The new layout gives machine state its own image, so `products` can never regrow over it.
   - Project rules forbid migration code, so I fixed this machine's environment instead. The `products` image was detached and moved aside to `.cache/b/p-stale-221542` (kept; 5 MB of state plus about 5 GB of recomputable browser and ep outputs), so provisioning creates fresh `products` and `state` images.
   - Other fleet machines with the old layout need the same one-time move.
4. **Archive-admission Rust test.**
   - `transportLimit` (24 MiB) is the base64 transport bound of an archive at the archive ceiling, as the TypeScript twin checks it. It is not the 8 MiB guest answer ceiling.
   - The Rust test now asserts the same base64 law.
   - The ordinal-corpus test now names the failing row. Re-running it was refused for lack of memory and is still pending.

## Discarded analysis

- A scan for files where the git index equals HEAD~1 and differs from HEAD matched 3391 of 4537 files. The index on m14 is simply the tree before 31ba7e, so this cannot tell regressions apart.
- The rollback and forward scripts (`🐍️commit-rollbacks.py`, `🐍️commit-forward.py`) remain the method.

## Environment notes

- On a 16 GB host, cargo test runs are refused while the gateway, the graph service and the replica (about 12 GB in total) are resident.
- A stray 6-hour-old `bfs` held the `products` mount.

## 2026-12-13 early morning

- **First full chain run (c31):** with the backend up, artifact-id (11/11) and framework (17/17) passed. Every flow that creates a plugin artifact failed with `PLUGIN_UNAVAILABLE model-missing`.
  - Cause: the coordinator's FLIGHT 67 landing (02:05) put the 31ba7e version of `🎛️owned-execution` live without `registerConsentStallDefaultV1`, which `🚪️door/📜️script.ts` still calls. Every `repo run` (including the gateway's component-model builds) died with a TypeError.
  - Fix: restored the function by a three-way merge.
- **My `graph||products||rust` re-quote edit is superseded** by AUT's `repositoryPartitionElasticV1` patch (live since 02:30), which derives the list from the policy table.
- **Expectation update:** `🧪️flow-gaps.jsonl` #15 `conversation_reply` now expects `ok`, because the gateway accepts a headless reply with `shells: 0`.
- **Rust gateway tests:** all 11 failed with "Cargo runs only through the native repo binary" from the stored-generation fallback. To be re-run once the live tool loads again.
