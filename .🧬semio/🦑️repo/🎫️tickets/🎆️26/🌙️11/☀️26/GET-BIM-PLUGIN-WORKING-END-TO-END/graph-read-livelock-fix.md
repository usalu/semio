# Graph read livelock: root cause, fix, tests

Scope: `repo run semio-hub-bim-component:component` spent hours in "Reading the project graph slice" (evidence: `guest-component3.log`, 4.5 h; `lifecycle-stall-7.log` was deleted while I worked).

## What the logs prove (and what they cannot)

- The slice worker's stderr lines that name paths (`[graph-repair]`, `[graph-settle]`, `[graph-retry]`) are not persisted anywhere (checked the ticket logs and `.cache`/`.repo`); only the progress renderer reaches the log. So the exact moved path of each pass cannot be read back from the log. What can be read:
  - The "a new pass over the owners starts (round N)" line is repeated by every progress tick. The 687 hits are about six distinct passes: round 1 (2x), 2, 3, and then round 4 forever (`1 path changed`, `1` or `9` owners forgotten, heap 2.5 to 3.5 GB).
  - `repairRounds` is 4 (`🕸️graph/🧬️schema/🔣️.json`). Round 4 is the bound. The success path seals at the bound; the failure path (`discoverOnce` throws because an owner source moved mid-read) rethrew at the bound (`||rounds>=GRAPH_LIMITS_V1.repairRounds)throw error`). A thrown error leaves the worker, the pool restarts it, and the counters start again. That is the unbounded loop: each pass needs a cold inventory of 115k observations, which takes 10 to 30 minutes (`checking the file inventory of the tree (attempt 1/2/3)`, ~3400 ticks), and the tree moves meanwhile.
  - Three handovers (`handover 1/2/3 of 3`, heaps 2494, 2962, 3025 MB) each restarted a cold worker. Each fresh worker was as large or larger than the one it replaced (2494, then 2962, then 3025), so the handover never lowered the heap: the live set, not garbage, was above the 2048 MB threshold. Each handover cost a full cold inventory.
  - 151 + 144 + 118 + 99 ticks of "the slice worker grew to 8.9 to 10 GB, more than the 6.5 to 8.5 GB a plan may take, so the work is cut smaller": the pool cuts and restarts without counting a restart.
- Ticket-folder hypothesis: refuted for the observation rows and the inventory. I read the sealed authority of the newest selected graph (`.cache/b/g/m/selected/e4102521…authority.json`, 372,087 rows: 153k `lstat`, 101k `readdir`, 34k `exists`, 28k `analysis`, 16k `resolve`). Not one row lies under `.🧬semio`, `🗑️generated` or `*.log`; the only hits are `🎫️tickets` as a module name (`🔨️modules/🎫️tickets`) and `node_modules`. The membership walk already skips `.🧬semio`, `.cache`, `🗑️generated` and `temp` (roster `excluded`), and a `.log` file is never a member.
- What the data does show as moving: of 6,477 `file` rows of that sealed read, 978 no longer match the disk (517 under `🧰️framework`, 456 under `✏️s`, 4 under `🌎️hub`, plus `📋️build-owners.json`). That is genuine source churn (peers refactor the tree, `📋️build-owners.json` is rewritten with real content changes several times an hour). Of the observed paths only `🤖️generated`, `.🧾️store` and the root `/units/` are gitignored, and they are already filtered. Conclusion: the restarts are driven by real edits, and the defect is that a read answers any edit with another pass or a refusal instead of sealing.
- Directories the walk did enter although git ignores them (the real gap): `.gitignore` ignores `local`, `debug`, `old`, `generated`, `reports`, `🧾️runs`, `🧪️runs`, `🗑generated`, `🗑️temp`, `📤️distribution`, `target*`, `.tmp*` at any depth, but the walk excluded only the cache-policy names. A temporary directory of a test (`.tmp-…`, `🧪️runs/…`) that is listed and gone by the membership hash raises `BUILD_MEMBERSHIP_CHANGED` and costs a full pass. Likewise directory facts hashed `*.log*` files and ignored directories of the listing, so a log written beside an owner's sources moved the fact of that directory.

## Fix

1. Liveness (`🕸️graph/📥️load/🔁️inventory-rounds/🟦️.ts`, `🕸️graph/📥️load/🟦️.ts`): new `followBoundV1({round,limit,sealable})` returns `follow | seal | fail`. The load asks it after a failed round (it used to throw at the bound) and after a round that produced a graph. After the budget (`repairRounds`) a failed round now seals on the snapshot an earlier round produced: the facts of that snapshot are verified once, the basis is restored to the one the snapshot was inferred against, the rows that moved later are named in the seal verdict, and the next invocation picks them up. Only a read that never produced a graph still fails (nothing to seal), and a stable owner failure still throws at once. A changed owner is already re-read alone (`forgetOwnerFactsReferencingV1` evicts only the owners that read the moved path); the bound makes the loop converge.
2. Exclusion (`🕸️graph/🧭️roster/🧬️schema/🔣️.json`, `🕸️graph/🧭️roster/🟨️.mjs`, `👁️observation/📂️source-names/🟨️.mjs`): one declaration, `NeverInput` (directory names, prefixes `target`/`.tmp`, the file infix `.log`, the ticket path `.🧬semio/🦑️repo/🎫️tickets`). The roster `descends` rule (shared by the inventory, the membership frontier and the closure inventory) never enters those directories; the directory facts (`sourceTreeFilterV1`) drop the ignored directories and `.log` entries; `isMachineLocalPathV1` treats the ticket path as machine local, so no row is recorded below it. The ticket path (not the common names) is used for rows because rows hold absolute paths and a checkout below a directory called `local` or `old` must keep its rows. No tracked file lies below any of the declared names (`git ls-files`: 0).
3. Memory (`🧠️memory/♻️recycle`): `futileBasisPoints` (9000). After a first handover, a fresh worker whose heap is not at least 10 % below the heap that ended the previous one stays in its worker: its heap is a live set, and another handover only repeats a cold inventory. This removes handovers 2 and 3 of the log (about 2 x 20 minutes of cold inventory per read). Why the heap itself is 2.5 to 3.5 GB: the read holds 372k observation rows (about 110 MB serialized, 28k `analysis` rows 19 MB), the owner fact memo, the taken memo, the per-owner checkpoint rows, `failedFacts`, and the current plus the previous inventory basis; I could not pin a single dominant retainer without a heap snapshot of a live read, which I did not run. I did not change the 2048 MB threshold (it is `heapMegabytes` in the recycle schema) because the evidence supports a bound on futile handovers, not a number.

## Changed files

- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/📥️load/🔁️inventory-rounds/🟦️.ts` (`followBoundV1`)
- `…/🕸️graph/📥️load/🟦️.ts` (failure path seals at the bound; `capturedBasis`)
- `…/🕸️graph/🧭️roster/🧬️schema/🔣️.json` (new), `🟨️.mjs`, `🟨️.d.mts`
- `…/👁️observation/📂️source-names/🟨️.mjs`
- `…/🧠️memory/♻️recycle/🟨️.mjs`, `🟨️.d.mts`, `🧬️schema/🔣️.json`
- Tests: `…/🕸️graph/🧭️roster/🧪️tests/🚷️never-input/{🟦️.ts,🐍️.py,🔣️.json}` (new; JSON fixture, Python walker and the `ignore` library over the root `.gitignore` answer the same fixture), `…/🕸️graph/📥️load/🔁️inventory-rounds/🧪️tests/🟦️.ts`, `…/🧠️memory/♻️recycle/🧪️tests/🟦️.ts` (SQL oracle)

## Test results (`repo test-file`)

Passing:
- `🧠️memory/♻️recycle/🧪️tests` 6 pass (new SQL-oracle test for `futileBasisPoints`).
- `🕸️graph/🧭️roster/🧪️tests/🚷️never-input` 5 pass (new; fixture + Python walker + `ignore` over the root `.gitignore`).
- `🕸️graph/📥️load/🔁️inventory-rounds/🧪️tests` 12 pass (3 new: bound model, exact budget, the load asks the bound at both sites).
- `🏡️resident/🧪️tests/🔄️pass-notice` 3 pass; `🕸️graph/🧭️roster/🧪️tests/🚫️non-inputs` 2 pass; `👁️observation/📂️source-names/🧪️tests` (+ `🕳️hollow`, `🤖️machine-local-dirs`) 17 pass; `🕸️graph/🧭️slice-inventory/🧪️tests` 13 pass; `🕸️graph/📥️load/🧪️tests/🚫️excluded-membership` 1 pass.
- The load module imports and parses (throwaway import test, deleted).

Not passing, not caused by this change:
- `📂️source-names/🧪️tests/🤖️machine-local-paths`: 1 fail, the verifier now has a `global` fact kind that the schema's kind list lacks (peer work).
- `📥️load/📌️plan-pin/🧪️tests` (new, untracked, written by a peer at 22:27): "period 2" needs 3 rounds, the test expects at most 2.
- `🧪️tests/🕸️graph/{🌊️seal-under-churn,🩹️repair-rounds,🔄️candidate,🧊️stale-facts}`: these extract `loadBuildGraphAttemptV1` from `📥️load/🟦️.ts` and evaluate it with a hand-written binding list. The peer's plan-pin edit of that function (`planPinRootsV1(dirname(fileURLToPath(physicalSourceOriginV1(import.meta.url,…))),2)`) needs `fileURLToPath`, `dirname` and `physicalSourceOriginV1` and cannot use `import.meta` inside `Function(...)`; the four files failed with `planPinRootsV1 is not defined` and then `fileURLToPath is not defined`. I added the bindings `followBoundV1`, `createPlanPinV1`, `planPinDeferredTextV1`, `planPinRootsV1` to all four (my change needs `followBoundV1`), but the pin-root expression still has to be injected by the owner of plan-pin. The four suites therefore did not run to the end, so my change to the failure path of `loadBuildGraphAttemptV1` is covered by the pure bound tests and the source guard, not yet by the seeded-world laws. Re-run them once plan-pin is bound.

## What the coordinator should look for in the next run

- `[graph-repair] {"…","failure":true,"sealed":true,…}` in the worker stderr: a failed round sealed on the earlier snapshot (the new path).
- `handover 1 of 3` at most once per read (after the change a second handover needs a heap 10 % below the first).
- If the read still does not end, the per-pass `[graph-settle]`/`[graph-repair]`/`[graph-retry]` lines name the moved paths; they are not forwarded to the run log (only the progress renderer is), so the next step is to persist the slice worker's stderr tail under `🗑️generated` of the ticket (`stderrTail` of the slice pool exists).

## Follow-up: coordinator's `PLAN_PIN_ROOTS_V1` and the `repair-rounds` suite

`🧪️tests/🕸️graph/🩹️repair-rounds/🟦️.ts` now passes (32). Of the 6 failures, one was a law my change made obsolete and five were a test setup error:

- Handover test (law changed, implementation right): it fed a constant heap of 2049 MB and expected 3 handovers. With `futileBasisPoints` a fresh worker that is not at least 10 % smaller keeps the read, so a constant heap now ends after one handover. The test now asserts both laws: a shrinking heap (9000 MB, x0.8 per handover) hands over up to `maximumRecycles` with the read equal to the uninterrupted one, and a constant heap gives exactly one handover, two workers, the same graph and seal. `recycledRead` got a `shrinking` option; the invariant (the read ends as an uninterrupted one) is unchanged.
- Five failures (pinned-mismatch x2, volatile-seal row, two standing-fault rows; rounds 2 instead of 3 or 4): the binding `PLAN_PIN_ROOTS_V1:planPinRootsV1("/owned/graph",2)` resolves to `/`, which pins the whole fake tree (`/owned/...`), so every moved path was tolerated at once. The failing counts were never my bound (those reads fail in round 1 with no snapshot, where `followBoundV1` answers `fail`). I bound the roots to `planPinRootsV1("/planner/build/graph",2)` in this suite, so the fake tree stays outside the pin; no expectation was loosened. The other three graph-law suites do not depend on the root and keep the coordinator's binding, but they pass either way; the same wrong root should be changed there too when convenient.

Re-run after the change, all passing: repair-rounds 32, seal-under-churn 3, candidate 2, stale-facts 3, inventory-rounds 12, recycle 6, never-input 5, pass-notice 3.
