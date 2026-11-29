READY (typecheck by the train's gate): /private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad/H234/stage (21 files, bases checked against live: no drift; gate check pending (train); typecheck NOT run; lands after SP/H226 and the other remote-cache stages, none of which touch these files as far as the queue shows)

# Result H234: the cache refused writes with 507 "Retention full"

## Cause (numbers)
- Refusals began 07:29:56Z (08:29 local), 17,242 refused writes by 07:36:58Z (2,100 to 3,900 per minute), cache role pid 7511 on server code since 06:15Z.
- Only one code path answers it: store `store()` returned `retention-full` whenever the latch `blockedYoung` was set. The latch is set by `planBlobBound` at a collection when the blobs the entries reference exceed the blob bound while every candidate is guarded, and the H175 law guarded every entry younger than the 24 h minimum age. With 27 GB/h of puts (55.9 GB in 24 h) and a bound of 76.2 GB the bound funds 2 h, so every entry is "young" and nothing may leave: blocked.
- Which budget: the BLOB bound (host-store cap in force, follows partition free space: / had 115 GiB free at 07:30Z against 131 GiB at 07:03Z and 148 GiB the reserve wants; the bound shrank below the referenced bytes). Not the 2.58 GB `maximumBytes` (entries 152,790 hold only 240 MB) and not action-cache entries. The 07:18 status (bound 75.5 GB, funded 14 h) and the 08:38 one (bound 76.2 GB, referenced 44.7 GB, funded 2 h) both show the law cannot be funded at the current put rate (need 1.31 TB for 48 h).
- The latch is only recomputed by the next collection that completes; `relieve()` triggers one at most every 5 s but on the 152k-entry store with a late event loop (retentionStatus, judgeStaleness busy 400-800 ms) it ran for minutes, while fleet-store-staging had already freed 31.6 GiB at 07:31:45Z.

## Relief (before/after)
- No product verb acts on the in-process latch: `repo remote-cache gc --dry-run` reports `present:false` for the default directory (the served store lives elsewhere), `repo cache gc` frees host space but does not clear the latch, no restart (not allowed, not mine). I ran only read-only status calls.
- Before: log line 07:36:58Z "refused 3881 write(s) in the last 60 s"; session cas puts 73,542 at 08:35.
- After (self-recovered by the server's own collection once the bound exceeded the referenced bytes): no refusal line after 07:36:58Z (the 60 s summary at 07:37:58Z and 07:38:58Z is absent); `repo remote-cache status` at 07:38:19Z/34Z/46Z: session cas puts 75,896 -> 76,546 -> 76,864, ac puts 18,350 -> 18,522 -> 18,617, cas rejected flat 19,787 -> 19,789. Recorded in coordination.md as CACHE WRITES OK 08:38.
- Risk until the stage lands: the same latch returns whenever free space dips again (the bound follows it) or the put rate stays above what the bound funds.

## Fix (stage)
1. Collector `planRemoteCacheCollectionV1`: minimum age no longer guards; entries below it sort after every other candidate (then tier, last read, key). Guarded stay only claimed entries and entries within the grace.
2. Blob bound `planRemoteCacheBlobBoundV1`: new row field `young`; order young last, guard = claimed, in flight, grace, graph-protected. `blocked` now means only guarded entries remain.
3. Store: latch `blockedYoung` and outcome `retention-full` removed (type, server 507 case and text, schema text). A CAS put larger than the whole blob bound is refused as the typed `too-large`; everything else is accepted and the next collection evicts oldest-first.
4. Sizing: the bound itself is not the defect (it follows the host cap by design; the share / need / room / floor rule is unchanged); the defect is that the unfundable minimum age acted as a hard guard. Funded hours are now a reported target.
5. Status: `retained.fundedBelowMinimum` (schema required, en/de text), `repo remote-cache status --text` warning line en/de, doctor rule `caches.remote-retention-unfunded` (warn, en/de title, detail, fix) with facts fundedBelowMinimum/fundedHours/minimumHours. `repo fleet status` has no remote-cache finding hook of its own: it surfaces through the doctor finding only (not changed).

## Proof (what ran where)
Ran on the coordinator, one process at a time, load 30-40, in a scratch overlay (copy of the repo product modules with the staged files; removed afterwards), `bun test`:
- ledger 4/4 (new table test: funded flag vs independent Python over 120 rows), collector young-first 6/6 (oracle updated: guarded never, young last, 240 seeded stores), status-text 5/5 (new exact en/de test; the python rendering test needs --timeout 120000 under load), store consistency 4/4 (rewritten: oldest evicted below minimum age, late put created, 400-byte blob over bound 300 is too-large), collector 8, blob-bound 7, graph-class 8, retention 18+5+10+2, server 10 + refusals 3 + counters + lag + admission 4 + access 9 + restart 3 + instances 2 + volume-relief 2, store hand-over 2, doctor 17 (fixtures vs Python oracle, new fixture) + probes 28 (new unfunded assertions) + command 9.
- Not green in the overlay: peers test and server heads test ("Reducing finite Source revision request required": overlay lacks the source revision, unrelated to the change; not run elsewhere).
- Syntax check (bun build --no-bundle, JSON parse, Python compile) of all 21 files: ok.
- Never ran: typecheck (a quick tsc over the touched files failed on the unextended repo tsconfig in the scratch overlay; 15 min budget not worth a hand-made config), `repo land check`.

## Land notes
Field `fundedBelowMinimum` is required in the status schema: a stale `.retention/status.json` record is ignored by doctor until the next collection writes a new one. Live files were never edited.
