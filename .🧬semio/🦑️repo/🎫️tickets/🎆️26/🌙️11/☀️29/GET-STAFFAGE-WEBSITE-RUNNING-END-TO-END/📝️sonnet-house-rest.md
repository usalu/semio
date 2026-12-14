# 📝️ Lane sonnet-house-rest (2026-12-12): remaining items of the house ticket

Runner for native fallbacks: `🧰️sonnet-house-rest/run.sh <name> <MB> <timeoutS> <cwd> -- <cmd>` (capacity-gated, logs in `🗑️generated/sonnet-house-rest/`).

## Item status

| Item | Status | Evidence |
| --- | --- | --- |
| Solver tests (structure solver, `solveFrame`, frame-with-slings vs anastruct) | Done, green | repo MCP `test_file`: indeterminate-member 14/14 (parity 7/7, includes `released-bearing`), cantilever 12/12, simply-supported 12/12, inertial-consistency 16/16, equilibrium 12/12 |
| Red found on the way: simply-supported, equilibrium, inertial-consistency reverted to the pre-contract format (untagged feature, no `defineTestAdapter`) | Fixed at the cause | A stale re-put (lineage: m03 holds the contract-wave versions, the server head and m05 put the old ones). Restored 9 files from the store blobs (`4b9590bc6e`, `ec107b92d8`, `1f966fa56b`, `32d6a626d1`, `40a720368c`, `0eefeb520e`, `22467a23d7`, `a102e7c709`, `93481db0c4`), all 3 green. Fixtures were never changed |
| House tests `🧪️tests/🏠️house-*` | Green | house-building 10, house-drawing-set 8, house-drawings 18 |
| Truss set-down heel tension | Already fixed, not reopened | `solver-propped-deflection.md` round 4 (push-only supports released in the whole-frame solve, heels 0, slings 1503.26 N, `released-bearing` scenario vs anastruct, in the 14/14 above). A live probe (`probe.ts reclaimed-timber-roof-truss/set-down`, log `🗑️generated/sonnet-house-rest/truss-probe.log`) ran: heels 0, slings 1503.26 N each, residual 0, no pulling support |
| garden-veranda-house publish | Done without republish | The published catalog file (`ed429097c0`) is the solver-proven one (pipe-prop on bone `cantilever`, x 5.15). The ticket candidate and author script were stale (pipe-prop on `house`). Realigned `author-garden-veranda-house.py` (member `cantilever`, anchor on `cantilever` at 5.15, assumptions text); the regenerated JSON is byte-identical to the catalog file and now stored as the candidate. No republish needed |
| twin-cantilever-house | Verified only | Candidate differs from the catalog file in exactly 6 geometry arrays (arrow barb, 5 points vs 3 at 1:50, 1:100, 1:200 in two drawings); that is the Fable agent's pending HG fix, so the catalog file equals the previous proven candidate and the republish is Fable's |
| Replica conflict files (26 of `replica-conflict-merges.md`) | Done, one leftover removed | Rows 1 to 26 were merged by lineage evidence in that report. Row 17's leftover `let hlc = self.mint()?;` before the `lineage::stale` check in `⚙️engine/🦀️.rs` is moved after the check (not compiled: Rust cannot run, see Open) |
| Budget host-growth gap | Still open, not mine this round | `repo test-file` failed with `Closed repository cache partition declaration required` (budget schema vs `🔣️policy.json`, both edited at 04:37 by another agent); later runs of test-file passed, so the gap closed or the run was caught mid-edit |
| Repo install and test-file run | test-file works (snapshot runs above) ; earlier blockers seen and gone: `RetirementPolicy` missing in the tiers schema (`🎣️tiers/🧬️schema`, ts and rs already read it) and the budget policy |
| 2D items deferred to Fable | Not touched (as assigned) | |
| Staffage React suite (default level) | Green | 49 files, 462 passed, 1 skipped, exit 0 (native vitest under `capacity run`, `repo run` could not read the graph) |
| React typecheck | Green | `tsc -p tsconfig.json` exit 0 |
| Site typecheck | Staffage code green, 18 errors left, all in repo framework files | `🗑️generated/sonnet-house-rest/tc-site.log`: 0 errors in staffage files (overview, house rules, vite build-tooling export and deferred-payload test fixed); 18 errors in `🧰️framework/🛍️products/🦑️repo/...` (schema JSON lacks properties its ts reads, see Open) |
| Site test target (default level) | Not run to a verdict | `repo test-file` on the site tests stops at the prerequisite `@semio-tech/assets:build` ("Strict inherited partition admission required", repo infra). Native vitest from the site package picked the wrong project (staffage contract adapters) or found no files with a path filter; it needs the router (`repo ./📜️script.ts test`), which `repo run` cannot start now (graph service). It was green at 21 passed / 11 skipped in `🌐️site-e2e.md`; no site source other than the deferred-payload test cast changed |

## Fixes in this lane (reds found by the website checks)

- `🎯️targets/⚛️react/🔨️modules/🏠️overview/🟦️.tsx`: the tenth category `houses` had no icon (TS2741) and the root grid had no export for its layout test. Added the `home` icon; exported `placementOf`, `Placement`, new `rootRows` and `rowWeightsOf` (the weights follow the page count, the last page stretches over the free columns). `🧪️tests/🗂️overview-layout` passes in the 462.
- `🔨️modules/🗂️catalog/🏠️house/🟦️.ts` line 236: `missingDrawings` read `.drawings` of an unavailable representation; now narrowed to `status === "authored"`.
- `🧰️framework/🔨️modules/🖱️ui/🎯️targets/⚛️react/📦️packages/🟦️typescript/🛠️build-tooling/🟦️.ts`: the public surface lacked `uiMinifyBuildPlugin` that the site Vite config imports.
- `🌐️site/🧪️tests/🧳️deferred-payload/🟦️.ts`: the owned plugin type is handed to Vite's `build` as `PluginOption` at the oracle boundary.

## Open

- The site typecheck also lists errors in repo files (`🏗️build/🕸️graph/📥️load`, `🏗️build/🌐️remote-execution`, `🏥️compile-health`, `🤝️shared-worktree/🔁️replica/🟦️.ts`, `🎣️tiers/🟦️.ts`): properties missing in their schema JSON files (`RetirementPolicy`, `backlogEntries`, `jobWaitSeconds`, ...). These are in-flight or stale schema files of the replica and build lanes, not staffage.
- Many other staffage test folders are still in the pre-contract format (e.g. thermal-span, reference-environment, leaf-transpiration, clip-sampling, plan-dimension, dwg-format, line-hierarchy, pmv-comfort, forward-kinematics, thermal-scenarios, two-node-gagge, respiration, phase-change, plus adapters without `defineTestAdapter`). Whether they never were migrated or were reverted by the same stale puts needs the lineage check done above for each.
- Rust edit (row 17) not compiled.
