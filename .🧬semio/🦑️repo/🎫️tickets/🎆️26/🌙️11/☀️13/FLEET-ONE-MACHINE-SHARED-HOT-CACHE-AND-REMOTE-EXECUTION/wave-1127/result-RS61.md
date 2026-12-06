ready to land: HR1c, CB1b, CB2b (stages under /Users/ueli/semio-wave-sp/1205/RS61/<id>); precheck OK for HR1c, CB1b, CB2b, SP1a, FS1, FS2a, FS2c, FO1d, N5f, HR2a.

# RS61 (12/05): serialize HR1b (policy hot reload) with CB1 and CB2 on the remote-cache server

## Overlap
- `🌐️remote-cache/🖥️server/🟦️.ts`: HR1b (status type line, `generations:` in the status literal, 2 imports), CB1 (admission import, option, `ceiling`/`entry` block), CB2 (lanes, lease, `Response.json(status)` line directly under the status literal).
- `🏃️execution/🧬️schema/🌐️remote-cache.json`: HR1b and CB2.
- Whichever landed second would have been refused: CB2's `return Response.json(...)` change sits next to HR1b's changed status literal line.

## Order: HR1 -> CB1 -> CB2
HR1b was queued at line 84, after only FO1d, with no hold. CB1 follows FS2c and FO1d, and CB2 follows CB1 and N5f. HR1b is closer to landing, so CB1 and CB2 rebase onto it.

## Restaged
- **HR1b -> HR1c** (`RS61/HR1c`, queue line 84, after FO1d as before). The server tree now also has the `/healthz` line that live already has (an identical insertion, so it merges clean against live). Every other file, base and the `after` are unchanged. Reason: the precheck chain simulation refused CB1 on HR1b's tree because live's healthz line touches CB1's replaced block; HR1c's tree carries that line so the chain bases agree.
- **CB1 -> CB1b** (`RS61/CB1b`, after `FS2c,FO1d,HR1c`). Server file: base is HR1c's tree file, tree is that plus CB1's admission hunks (3-way merge, no conflict). The 11 other files are unchanged.
- **CB2 -> CB2b** (`RS61/CB2b`, after `CB1b,N5f,HR1c`). Server file: base is CB1b's tree file; one hand-merged hunk keeps HR1c's `generations:[remoteCacheStorePolicyHostV1.status()]` in the status literal and CB2's `{...status,admission}` return line. Schema `remote-cache.json`: base is HR1c's tree file, tree is that plus CB2's lane policy (clean merge). The other 10 files are unchanged.
- `after` rewritten: HR2a, HR2b2g (HR1b -> HR1c); CB2 (CB1 -> CB1b). SP1a (`FS2a,FS2c`) shares no file with them and is unchanged: OK.
- Old stages `RS38/HR1b`, `CB1/a`, `CB2/a` are untouched, no longer queued.

## Not done
- Tests were not rerun (merge-only restage; the CB1b and CB2b server tree equals the old tree plus HR1b's three hunks, no other bytes changed). `repo stage chain` not run.
- HR2b2g stays red from earlier (chain conflicts at H461h, MM1c-a7, A1k), not mine.
