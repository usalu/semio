# 🔎️ Graph Read Restarts Under Live Churn

Log: `🗑️generated/gw-component-build20.txt` (read of `semio-hub-note-component:component:prototype`, 6000+ s). Code root `BUILD` = `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/`.

## What the log shows

- The line "a new pass over the owners starts (round R): N path(s) changed under the read, K owner(s) forgotten" is the schema text `BUILD/🕸️graph/📥️load/♻️pass-reuse/🧬️schema/🔣️.json` (`boundary`), emitted by `createPassReuseV1.boundary` and relayed by `BUILD/🏡️resident/🏗️composition/🌐️host/👷️slice-pool/👷️worker.ts`. The progress line repeats the last notice on every tick: the 98 repeats of "1 path, 0 owners forgotten" are ONE boundary. The generation has 4 real boundaries (rounds 1 to 4: 1/0, 22/9, 1/1, 1/0).
- Each boundary is one more full pass of `loadBuildGraphAttemptV1` (`BUILD/🕸️graph/📥️load/🟦️.ts`, loop `for(;;)` after `reuse.boundary`): `discoverOnce` over 1344 owners, then `settledInventory(true)` (inventory attempts 1..3: read the admission memo, seed owner facts, scan the owners, publish the memo, about 700k verified memo rows), then `verify` of the observed rows. One pass costs 5 to 20 minutes on the live tree. The pass bound `repairRounds` = 4 makes the read finite (the current pass, round 5, seals), but 5 passes of this size is over an hour.

## Root cause

A pass starts again when `verify` finds stale rows (or the membership/admission digest moved). The repair then evicts the owners whose rows name the moved paths. The pass restarts even when the eviction forgets nobody: the moved path is a row of the capture that no owner memo (neither the owner facts memo of the loader nor the taken memo of the pass) references, for example `offload-reachable.json` or `.gitignore` next to the root listing. Another pass cannot change anything for those paths: every owner is answered from memory and the graph is the one the pass already produced. It only re-verifies 700k rows and re-walks the inventory while peers edit again, so a "changed with 0 owners forgotten" costs a full pass and the next edit costs another, up to the bound (and the registry loop restarts the bound).

## Choice

Option (b), incremental convergence, applied where it removes the restart: a change that forgets 0 owners ends the read on the pass it has. Option (a) (immutable snapshot for the read) is the larger architecture change (`repo run` is `digest` mode on purpose, see `🔎️snapshot-live-reads.md`); it stays a separate decision. The existing bounds are kept: at most `repairRounds` (4) follow-up passes, the shared `roundBudget`, owner-level forgetting (a change forgets only the owners that read it), the seal verdict naming the rows that moved later (`sealedWithLaterChanges`, `laterChangedOwners`) so the next read observes exactly those.

Rule (`idleChangeV1`): stale rows exist, membership and admission did not move, and `evictOwnerFactsReferencingV1(scope, moved) + reuse.references(moved) === 0` (owner facts memo plus taken memo). Then the loop seals now and reports `[graph-idle]` with an English and German text from the schema. Otherwise nothing changes: the forgotten owners are observed again in the next pass, and the bound seals as before. A repeated stale signature that was already refreshed keeps its existing "unrefreshed facts" refusal.

## Fix

- `BUILD/🕸️graph/📥️load/💤️idle-change/🟦️.ts` (new, with `🧬️schema/🔣️.json` texts en/de): `idleChangeV1`, `idleChangeTextV1`.
- `BUILD/🕸️graph/📥️inference/📦️project-nodes/♻️taken-memo/🟨️.mjs` and `.d.mts`: `countReferencing(paths)` (same matcher as `evictReferencing`, forgets nothing).
- `BUILD/🕸️graph/📥️load/♻️pass-reuse/🟦️.ts`: `references(moved)`.
- `BUILD/🕸️graph/📥️load/🟦️.ts`: the check before the refresh and repair sites; the eviction done by the check is not repeated by the following sites.

## Tests

- `BUILD/🕸️graph/📥️load/💤️idle-change/🧪️tests/🔣️replay.json` (language-agnostic fixture: streams of edits per pass with expected scans and seal kind) replayed by `🧪️tests/🟦️.ts` against the real taken memo and against an independent set model; 500 edits no owner reads cost 1 scan, 500 edits owners read stop at the bound (5 scans); bilingual text checked with Ajv.
- `BUILD/🧪️tests/🕸️graph/🌊️seal-under-churn/🟦️.ts`: 200 seeded worlds through the real `loadBuildGraphAttemptV1` with the real owner facts memo: every world seals within `1+repairRounds` scans and names its later changes; churn confined to a row no owner reads costs exactly 1 scan (and emits `[graph-idle]` in over 20 worlds).
- The other loader harnesses (`stale-facts`, `repair-rounds`, `candidate`) got `references` stubs that say "an owner reads it", so their scenarios keep their meaning.

## Not changed

- Churn that forgets owners still costs a pass per round, bounded by 4. A cheaper pass (no full 700k-row verification for owners the boundary did not forget, no full inventory walk) is the next step toward a pure incremental read; it is not part of this fix.
- The running build is untouched; its read picks the change up by itself.
