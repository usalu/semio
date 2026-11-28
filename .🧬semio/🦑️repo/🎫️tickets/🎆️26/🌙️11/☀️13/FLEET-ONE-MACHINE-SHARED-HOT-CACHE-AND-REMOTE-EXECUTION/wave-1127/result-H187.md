not ready: proof pending (gate check pending (train)). Stage: /private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad/H187/stage-H180 (supersedes /private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad/H180/stage-H180). Land order: stage-H122, then SP/H175/stage, then this stage (it carries 4 H175 files as bases and 9 H122 files).

# H187: H180 proven on workers, ticket writers registered, eviction rows for every removal, one retention rule, scheduled quiet retire

Scripts: T/🧰️scripts/H187/ (make-proof.py = H175's string-safe overlay builder, prove.sh, select.py, also.txt, select.txt). Stage tooling: SP/H187/{addbase.py,addbase2.py,ed.py,summ.py}.

## Drift
Re-read live and SP/H122/stage-H122 before editing: 9 of the 18 H180 bases are the H122 versions (H122 still unlanded), the other 9 equal live. No other drift.

## 2. Ticket writers get callers
- Every driver that writes into a ticket resolves its folder through `ticketOutput` (setup, cache verify, nx inventory/audit, storage report: the only sites that read SEMIO_TICKET_DIR / --ticket). `ticketOutput` now registers the process (`registerTicketOutputWriter`: pid + start time, purpose = script + first 3 args, once per ticket, released on process exit and by `releaseTicketOutputWriters`) before it creates anything; a dead process is reclaimed by the next reader (`liveTicketWritersV1`, exact pid + start time). Tests (`⚡️caching/🎫️output/🧪️tests`, 4): fake identity and injected clock, dead/reused pid reclaim, own process once per ticket, refused ticket registers nothing.
- ticket_close (CLI and MCP both end in `FinishTicket`, Go): the purge it runs now reads the same registry (`LiveTicketWriters`, key = first 24 hex of SHA-256 of the repo-relative slash path) and skips a ticket with a live writer (`writers-live`). Go tests added (registry reader, purge leaves a ticket with a live writer alone and equals the dry plan without). **Not done:** the closing actor is not issued in Go and the TS worker sweep still clears closed tickets' `🗑️generated` as worker; making ticket_close the only deleting path means removing the worker from `decideLocalOutputActorV1` for ticket paths (the sweep becomes plan-only) and changing the frozen Go purge fixtures; that needs your decision.

## 3. Eviction rows for every removal
Lane removals (`removeLaneV1`, scope lane => kind lane, scope incremental => kind session; reasons `gc-plan` from the collector and `retire` from pool/launcher), lane-unit prune (kind unit, reason superseded-lane), spill drops (uploaded objects/entries, and the spill bound's temporary / unreferenced / bound removals through a new `removed` callback of `pruneSpillV1`). New bases: lane module, lane-units, spill-bound. Tests added to `📒️eviction-rows` (2).
H183's question: see Proof (data section).

## 4. One retention policy
Shared module: `B/🛡️retention` (B = ⚡️caching/💾️storage/🔒️enforcement/📦️budget/🏦️host-budget), now exporting `hostBudgetRetentionYoungV1`, `hostBudgetRetentionCompareV1` and the order built from both. H175's stage was finished, so THIS stage carries the 4 H175 files that import it (bases = H175 tree versions): remote collector (guard and budget order use the two functions), `🏠️hosted` (minimum age = the shared policy value), build `🔣️policy.json` and the remote-cache schema (`retention.minimumAgeSeconds` removed: one number, no second declaration). Test in the retention test file: the remote collector's plan equals the shared order on 40 rows and the policy declares no second minimum age. Land AFTER H175.

## 5. Quiet-partition retire
`B/🕰️quiet-retire` (schema, module, Python oracle, tests): the retire step of `repo cache gc` no longer answers "held" at the first busy partition; it waits (bounded 10 min, poll 5 s, cancellable, progress) for a moment with no holder, announces the wait in en/de lines and in `<images>/host-budget-quiet.json`, names the lease holders, removes the record on retire / cancel and keeps it as `timed-out` with the last holders. `repo doctor`: new finding `caches.quiet-retire` (info while waiting, warn when timed out; facts, schema, rule en/de, analysis, Python model, 2 fixture cases). Oracle test: 300 seeded timelines equal the Python model.

