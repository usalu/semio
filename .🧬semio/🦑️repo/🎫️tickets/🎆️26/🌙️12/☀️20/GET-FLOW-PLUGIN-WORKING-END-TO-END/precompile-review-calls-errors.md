# 🔍️ Pre-compile review: functions, recursion, errors (23 Dec 2026)

Read only. No cargo, build or TypeScript oracle was run, so nothing here is proven to compile.

## Fixed
- `ChannelSpec` literals without `accepts_errors` (compile errors): `neural/⚙️engine/📥️input/🧪️tests/🦀️.rs`, `neural/⚙️engine/📔️registry/✅️output/🧪️tests/🦀️.rs`. A scan of all `.rs` outside tickets and `target` finds no other.
- Messages inside a cluster level were English only. `level_rows` now keeps the fault, `scene_eval_json_for_level` takes a `locale` and words it (`worded_level_row`, baseline-tick file). Callers updated: main window render, two laws in `port-insertion-cluster-and-collapse-laws`.

## Doubts
1. **Cluster level values in the live editor.** `advance_cluster_level` reads operators from `NeuralCache` only (`cluster-levels`, `run`), but the step-wise path that the editor uses inserts nothing there for local operators. Input: a cluster around `math.add(2, 3)`, open it in the running editor. Expected by reading: no row for the add node (filtered as `flow.level.uncached`). The headless laws fill the cache through `FlowHost::evaluate`, so they would pass.
2. **Failure inside recursive map/filter/fold/repeat.** Each level wraps the fault twice (`item` + `cause`). Input: a function that calls itself in `each` mode until the limit of 256 gives a fault about 512 dictionaries deep. The step-wise path may refuse it with a depth limit, depending on the grant.
3. **Pasted cluster with a nested function.** Nested ids are not renamed, so the copy's calls resolve to the original's inner function. Input: cluster A containing cluster `inner` and a call of it; duplicate A, edit the copy's `inner`; the copy still shows the old result.
4. **Mode change of a call** (`patchFlowWidgets` field `mode`) rewrites ports but keeps wires to ports that are gone. Changing the function removes them.

## Checked by reading, no defect found
- Walk and step-wise agree on catching, refusal, parked sources, recursion limit and body boundaries.
- Pending requests and cancellation are not delivered as error values on the two session paths.
- Caught values only reach ports with `accepts_errors` that are not variadic.
- Reuse never shares a failed output; failing and succeeding upstream give different inputs.
- Wire-cycle refusal and the cluster-pasted-into-itself refusal are kept.

## Not read
Tests and fixtures of these features, most of the step-wise retirement and close code, `model` hashing and validation beyond the parts above, `node-graph-edit` helpers for clusters, TypeScript oracles.

## Incident
`git config core.quotepath false` was run by mistake (writes `.git/config`) and reverted at once with `--unset`; the earlier output in the session showed the setting was not active before.
