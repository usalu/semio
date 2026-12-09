# Member-indexed packs and the optional graph headroom retirement

## Root cause
`pairs` in `closures/🟦️.ts` required a sibling `.idx` for every row of kind `pack` and threw "Complete closure record index required". Packs of a selection or context group are vouched for by the group's append-only `members.jsonl`, have no `.idx` by design, and `resolveIncrementalRows` marks every proven member `trusted`. The refusal ignored that trust, so the optional headroom retirement threw, froze the graph service slice worker and blocked builds.

## Fix (already applied by the dev)
`row.kind==="pack"&&!row.trusted&&!proof.rows.has(<idx>)`. Plain record stores such as `inference/mr` keep the refusal.

## Observation
`inference/selections/<digest>/oc/NN.pack` is classified as a process-private spill by `🏷️names` (`spill`) and is skipped by `directories()` before it can become a proof row, so on the current tree those files cannot reach `pairs`. The packs that do reach it with a member index are the record-store packs `np/<id>.json.records/<stamp>-<pid>-<hex16>.pack`. The fixture uses that shape. If `oc` packs did reach `pairs`, check that the failing build ran a tree older than the spill rule.

## Follow-up fix: killed-writer debris
Selection f74f... held 384 `np/*.json.records/*.pack` and `mr/*.pack` files with neither `.idx` nor a `members.jsonl` entry (debris of a killed writer). `pairs()` now throws `IncompleteClosureRefusalV1(path)` ("Complete retained closure publication required") for an untrusted pack without `.idx` whose path matches `memberGroupOfPathV1`; the optional headroom retirement turns that into a bilingual skip that retains everything. Decision update: every untrusted pack without `.idx` now throws `IncompleteClosureRefusalV1`; the message "Complete closure record index required" no longer exists and strict captures still throw.

## Test (group harness `🧪️tests/♻️groups/🟦️.ts`, cases in `🧪️tests/🧫️cases.json`)
Fixture: `inference/selections/<64 c>/np/<24 1>.json.records/<stamp>.pack` recorded through `recordMemberLeafV1`, no `.idx`.
- `member-indexed-pack`: vouched pack, proof capture succeeds.
- `member-unlisted-pack`: a second pack that `members.jsonl` does not list. `retireBuildGraphOptionalGroupsHeadroomV1` returns a `refusal`, retires 0 files, leaves both packs; a proof capture then throws `IncompleteClosureRefusalV1` (rethrown as the scenario's declared rejection).
- `member-unindexed-group`: `members.jsonl` removed; same expectations.
A refused capture closes the fixture reader admission, so each refusal case ends with the rethrown capture.

## Results (pinned bun, `BUN_RUNTIME_TRANSPILER_CACHE_PATH=0`, `timeout 600`)
`-t "pack|new-generation|retirement complete|member-unindexed-group"`: 7 pass, 0 fail (`complete`, `new-generation`, `known-missing-pack`, `unindexed-pack`, `member-indexed-pack`, `member-unlisted-pack`, `member-unindexed-group`).
`unindexed-pack` now expects the skip: `retireBuildGraphOptionalGroupsHeadroomV1` returns a `refusal`, retires 0 files, the source leaf and group stay byte- and identity-equal, then the capture rethrows `IncompleteClosureRefusalV1` ("Complete retained closure publication required"). No reference to the old message remains in the tests.

## Files
- `🧰️framework/.../🧾️closures/🧪️tests/♻️groups/🟦️.ts`
- `🧰️framework/.../🧾️closures/🧪️tests/🧫️cases.json`
