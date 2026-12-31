# A capacity stop of another owner is not swallowed (31 December 2026)

Stage `a-foreign-owner-stop-is-not-swallowed-stage`, on top of `the-plan-limit-asks-the-given-host-stage`, which lies on `closures-are-derived-beside-the-take-stage`. Not landed. Red and green runs: not yet in.

## What happens on live (by reading)

The read loop (`📦️project-nodes/🟨️.mjs` line 835) does `catch(error){if(ownerTooHeavyOfV1(error)===undefined)throw error;}` and then looks at `scope.exceeded`. For a stop of another owner that is undefined:

1. Nothing is added to `tooHeavy`, nothing is queued again.
2. After `governor.run`, `finished++`, `countedNames.add`, `ledger.mark(name,"inferred")`.
3. `result.projects[name]` still holds the authored declaration read from `📋️project.json` (with `root`): the assignment of the inferred project never happened.
4. The orphan sweep (line 949) leaves out every name the ledger calls `inferred`. After the loop there is no other check: `tooHeavy` is empty, so `createNodes` returns.

So the project is not missing: it stands in the graph **uninferred**, counted as inferred, without a word.

## Can such a stop get that far

Inside `inferProject` most roads end differently. `BUILD_GRAPH_OWNER_TOO_HEAVY` is not among the `finalCodes` of owner isolation, so the catch of `inferProjectBodyV1` and the one of the reference phase (line 796) treat it as this owner's failure: it is observed again, or the project becomes `unavailable` with a reason that names the **other** owner. That is wrong too, but not silent.

It reaches the loop only from a step of `inferProject` outside those two catches, such as the check of a stored record before the body runs. Joined shared steps: the three users of `retryForeignOwnerStopV1` retry once (walk node, config node, closure entry); `closureReasksV1` swallows its errors; the group lists wait and run again themselves; **the joined layer verdict (`🧭️script-inputs/🟨️.mjs` line 1834, `layerFlightsV1`) awaits another owner's check with no retry**, and that check runs through `step`. Whether `step` of that flight raises an owner stop, and whether a joiner sits outside both catches, is not shown. The road to the loop is therefore possible by the text and not reproduced in a real read.

## What the loud end costs (by reading)

The read does not start from nothing: it continues from what is stored.

- On the failure the loop stops taking new projects and waits for the running ones (live line 957: `stopped=true`, then `allSettled` of the workers), so their work is finished and stored.
- Every inferred project has its own stored record, and derived closures lie in the closure store. The next read checks them and takes them; it computes the stopped project and those not yet started.
- What is lost: this read publishes no graph, so the generation stays the last one, and the next read pays the whole read's setup and the check of every stored record again.
- Not looked into: whether anything starts the next read by itself, or a person or the next command has to.

## Open point

`🧭️script-inputs/🟨️.mjs` line 1834 (`layerFlightsV1`): a joined layer verdict is awaited without a retry. No code for it now.

## Test and mend

- `🧪️tests/🎯️foreign-owner-stop`: a real read of two invented projects; the observation of project `b` raises the stop of owner `a`. Law: the read ends naming `a`, or `b` stands as a clean read has it. The stop is injected at `observeProjectInferenceV1` (module mock), because no seam raises it for real.
- Mend (one line and its import): `catch(error){if(!ownerStopBelongsToScopeV1(error,scope))throw error;}`. A foreign stop then ends the read with its own message. It does not read the project again.
- This is also the line `🛑️too-heavy` line 25 and `🪂️set-aside` line 43 ask for. Not run here.

## Landing

- Sum: `9a0c945c0ed13f0a62b7222b96526f95999da3ba11734bad590a5c6e1deebe97` (5 files).
- Landing steps: one. Stage reach: clean; contract 0, rust 0, native 0, worktree 0; one file in the sync digest; graph version not moved.

## Other missing halves from the same hour (28 December, 08:10 to 08:50)

`missing-halves.py "28 08:10" "28 08:50"`: 16 files under `📚️library` and `🏃️process` still carry a time of that hour; names were compared, nothing was run. Rust is not covered, nor are files changed since.

- No name is declared in a `.d.mts` that its `.mjs` does not export. The other way round one: `ownerRefsCountsV1` of `📦️project-nodes` is missing in the `.d.mts` (a counter used by a test; harmless at run time).
- Exports that only tests use: `ownerStopBelongsToScopeV1` (mended here) and **`taskClosureV1`** in `🏡️resident/🔌️ports/🗺️graph/🟨️.mjs`: "the projects a client that named `named` may have built on its behalf". No program calls it. Whether a check of rights in the resident build service was to use it, or whether something else does that check, is NOT known; the author has to say.
- Exports nobody uses outside their own file, without a test asking for more: `ALL_TARGETS_V1`, `MissingQualifiedDependencyErrorV1`, `rosterTaskIdsV1`, `estimatedGraphBytesV1` (`🧭️plan`), `artifactsReadingSchema`, `readingGroupSchema` (an entry file for clients). Nothing points to a missing half.

## Order changed (word of the main session, 31 December)

The foreign-owner-stop mend lands first, as `a-foreign-owner-stop-first-stage` (561182d6…, laid by the coordinator on live's text). `a-foreign-owner-stop-is-not-swallowed-stage` **lands no more**; it stays only for the shared run 4. My own queued single runs of it are ended. After the first stage is live, `closures-are-derived` and then `the-plan-limit` are rebased onto it (only `📦️project-nodes/🟨️.mjs`); `records-are-checked` follows the same way if it holds that file.
