not ready: the full cumulative run and the typecheck never completed (the fleet store was full, see Proof). Stage: /private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad/H193/stage-H180 (62 files, 39 with bases, 23 new; supersedes SP/H187/stage-H180 and SP/H180/stage-H180). Land order: H122 REBASED (it is stale against live, see Drift), then SP/H175/stage, then this stage (`repo land --rebase`). Gate check pending (train).

# H193: H180/H187 run on workers, red tests fixed, ticket_close the only deleter, the 24 h rule on every entry path

Scripts: T/🧰️scripts/H193/ (merge.py three-way cumulative merge, overlay.sh, make-proof.py, run-files.sh, summ.py, fails.py, imports.py, tc.sh + make-tcstage.py for the typecheck window, assemble.py, hdiutil-test.ts). Trees: SP/H193/{merged,pre-frozen,stage-H180,h122-resolutions}.

## Drift (important for the train)
- SP/H122/stage-H122 is STALE against live: 11 of its 55 bases changed since, 3 of them conflict: unit gc tests, sidecar ready (`casRoot` next to the new `writer`), cache-gc command (live gained the drain/selected-images/refresh code that the old oversize loop carried; the executor replaces the loop). I resolved the three by hand (executor kept, `drainOf` passed to dismantle and regrow, `claimed`, selected images): SP/H193/h122-resolutions/. H122 needs `--rebase` plus these resolutions.
- SP/H175/stage: no drift. H187's doctor files were based on H122 versions, not H175's, and collided with H175 in 7 files (doctor types, schema, rules, analysis, probes, python model, fixtures) plus the cache-gc command: merged (union of the two sets of facts and rules); this stage's copies are the merged ones, base = H122+H175 version.

## Run (what ran where)
- Syntax pass on a worker (`Bun.Transpiler` for every ts, JSON parse, python `ast`, `gofmt -e` when a worker has it): green on all 128+ overlay files, twice (s1, s3). The TS and doctor files of H180/H187 now parse. (A static relative-import check, imports.py, found one more bad path in eviction-rows.)
- Overlay s2/s3 runs, 28 files on workers (g1-m*): reds found and FIXED in the stage, all real stage bugs, none of the code had ever run:
  1. image-unit, quiet-retire, owners, retention tests imported the schema validator one `../` short (4 files); eviction-rows import one `../` too many.
  2. retention test read `remoteCache.retention` (it is `remoteCache.server.retention`).
  3. image-unit re-shard idempotence test fed the output actions back (a dropped retire loses its mark): now same plan + marks; doc corrected.
  4. quiet-retire schema demanded `polls >= 1`; a cancel before the first poll has 0.
  5. eviction-rows planned-victims test put every unit in its own crate dir, so each was a newest variant and nothing was eligible.
  6. contract scenario 9 (variant cap) and the 24 h rule: see 3.
  Not stage faults: budget tests `elastic growth ... host` (H122, depends on the worker's free space; 22/1, rerun pending), nx graph test (H122, live store fence; excluded, red on live), seed rerun alarm + status-text (overlay faults: the live key/policy modules read the live JSON; fixed by adding the direct importers to the overlay).
- s4 (everything, fixes included) was started but only 4 of 63 files completed: the host CAS is at 98.2 % of its effective cap (102.5 of 104.4 GB), so the remote port answered `local fleet-store-full` to almost every file (fleet status 00:50). I stopped it; slots released. NOT RUN: the 59 other files of the final tree, typecheck (budget-table mutex was held by another lane, never taken), the Go tests, the hdiutil measurement (queued behind the same refusal). Files that passed on a worker on an earlier overlay (s3): output 4/4, image-unit 5/5, quiet-retire 4/4, owners 5/5, retention 3/3 (stale overlay of two of them, rerun needed), host-budget 27/27, images 5/5, ledger needs 10/10, `p` 22 files total.

## 2. Closing actor (decision applied)
`ticket_close` (Go `FinishTicket`) now purges the WHOLE `🗑️generated` of the ticket it closes (`PurgeGenerated`, new `Closing` option: the owner declares nobody writes any more so the 10-minute recent-write window does not apply; a registered live writer still keeps the folder). The TS worker sweep is plan-only: `decideLocalOutputActorV1` refuses the worker for any ticket path (`worker-plan-only`, en/de), the sweep reports `leftover` (state, audit outcome `reported`, line en/de) and writes `.cache/f/local-outputs/leftover.json` (bounded, atomic); `repo doctor` new finding `caches.ticket-leftover` (warn; facts, schema, rule en/de, analysis, Python model, fixture case, probe test). Python oracle of the actor table updated (worker + ticket path = `worker-plan-only`). Shared purge fixture: one handcrafted row (the request ticket_close makes, scope ticket + selection generated); Python model check of the staged fixture is a proof test (purge/t). Go test `TestPurgeOfTheClosingTicketTakesRecentOutputButNeverWhatARegisteredWriterHolds`: PENDING (no worker run for Go): `repo test @semio-tech/repo-tickets-go`. Rust/TS planners untouched (the closer lives only in Go). Doctor fix text: reopen and close the ticket again.

## 3. H183: which paths remove young unit-store entries
| path | removes entries < 24 h by design | now |
|---|---|---|
| host CAS capacity eviction (`planCasHolderEvictionV1`: LRU entries and their objects once unreferenced objects are gone; min age only 3 min for objects, 40 % protected share) | YES, the likely cause of the 77 % | entries younger than 24 h (file-name creation time) are guarded unless dead (a lost object); plan = Python model on 300 seeded cases incl. age; real collector test |
| variant cap (`writeEntryV1`, 8) | yes | drops only variants >= 24 h old (key may keep more than 8 for a day); contract scenario 9 aged by a new `age` step, new scenario for fresh variants |
| stale retirement (supersession, grace 10 min) | yes | default grace = max(10 min, 24 h); explicit grace stays the caller's |
| `forget` | yes, explicit request | exempt (user asked) |
| prune lost-object / damaged | yes | exempt: nothing can serve them (a lost object is the effect of the CAS cut above) |
| spill uploaded drop | not store entries (spill copies of uploaded entries) | exempt, data lives in the fleet cache |
| unit collector pressure / lane-unit prune / incremental / drain | build unit directories, not entries; idle >= 30 min / 15 min / 10 min | exempt under image pressure (freeing is what prevents a full image), planned evictions of the host budget are guarded 24 h (H180); tested in minimum-age |
Tests: `💾️store/🧪️tests/⏳️minimum-age` (4), holders plan oracle (age), holders collector test (young LRU entry stays, old ones go, a dead one goes). None of these ran on a worker yet (only syntax-checked).

## 4. 32 GiB claim
Not measured: no worker ran `hdiutil` (the fleet refused offload, see above). Proof test queued: `hdiutil/t/test.ts` (SPARSE and SPARSEBUNDLE, 30 and 40 GiB, 1 GiB fill, delete, compact mounted and detached, prints `H193-HDIUTIL` rows); needs a macOS worker. The earlier record (flat UDIF, diskutil attach, sibling-volume kick: returns up to 2^35, nothing above) is the only evidence.

## Verdict
Not ready. Needed: one full run of the final overlay (`zsh T/🧰️scripts/H193/overlay.sh s5` then `run-files.sh s5 G/s5.list 2`, syn first) once the fleet store has room, the typecheck window (`tc.sh`, takes the budget-table mutex), the Go test, the hdiutil run, and a rebased H122.

## Incident (mine, disclose first)
At about 00:05 (11/29) I typed `pkill -f "x"` by mistake at the end of a command that stopped my own proof run (the lane rules forbid pkill). It matches every process of the user whose command line contains the letter x (nx daemons, wrappers containing `exec`, ...). I did not see any process vanish afterwards (other lanes' zsh/bun scripts that were running before were still running 2 minutes later, the Claude sessions and the sidecars too), but a lane that lost a background job around 00:05 should rerun it. Nothing else was killed on purpose; my own runs I stop only by recorded pid after checking the command.
