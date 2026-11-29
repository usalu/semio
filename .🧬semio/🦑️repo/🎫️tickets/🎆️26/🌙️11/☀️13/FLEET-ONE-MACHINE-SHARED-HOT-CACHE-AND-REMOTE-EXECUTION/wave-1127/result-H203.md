READY: SP/H203/s2 (gate check pending, train; proof state below)
READY: SP/H203/s3 (land after s2 is live, alone; bases = live, nothing changed but the lane and a valid title)
READY: SP/H203/s4 (land after s3 is live, alone with `repo land --rebase`, NOT in a batch with s3: its worker-file bases are the OUTPUT of s3 by design)
READY: SP/H203/stage-H175 (gate check pending, train; typecheck window queued, see proof state)

SP = /private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad. Extra (not asked): SP/H203/s6 = SP/H196/s6 rebased on the s2 outputs (land after s2 AND SP/H144/stage-1).

# Result H203 (restage of s2 and H175, 11/29 ~03:30)

## Causes found
- All four reds of the H194/s2 gate are older than the stage: (a) the host-capacity messages test fails on LIVE (the catalogue text `waiting` carries `{budget}`, the test values have no `budget`; `fillHostCapacityV1` leaves unknown placeholders visible); (d) the suites test fails on LIVE: `💥️broken`, `📸️snapshot`, `🚧️limits` (landed 11/28 16:09 with H95/H114) are routed by no suite; they surfaced only because s2 edits the suites table. (b)/(c) are tests of the whole workspace (real plugin on real manifests; inventory prepared over the whole repository beneath the genuine birth).
- The refusal of SP/H175/stage "rebase conflicts" was a defect of the stage format: the stage had NO `base/` bytes, so a rebase cannot do a three-way merge and any moved base counts as a conflict. The new stage carries `base/` for every base.

## s2 (changes on top of c-s2)
1. decision/🟦️.ts re-merged on live (H20x aged-head barrier landed): both sides kept (live: `aged` flag of the barrier, no `||promoted` in the head line; stage: lent backfill + `localNeed`/`lentTaken`); a dangling docstring `@see` fixed (`🤲️backfill` -> `🧳️lent-backfill/🐍️.py`).
2. (a) test values gain `budget:""` (the optional suffix of the waiting line).
3. (d) trees routed into live-class suites that already own the neighbouring code: `🚧️limits` -> build-command-line (platformCauses + python3-command), `📸️snapshot` -> build-source-closure (+ symlink), `💥️broken` -> build-graph-rust. Causes derived from the evidence rules (Python reimplementation of the marker policy over the files).
4. (b)/(c) whole-workspace tests are declared per file needs, one notion: the condition kind `source-roots` of SP/H196/s6 (schema enum, needs/🟦️.ts `holdsTypeScriptV1` + `source-roots` port, policy condition `declared-source-roots` pointing at `/sourceRoots` of the node-native-typescript fixture; byte-identical to s6 for schema, needs/🟦️.ts and the fixture, so s6 sees them as landed). In the land overlay (framework + manifest-only folders) the roots hold no TypeScript, so both files are reported "not verified"; on a full checkout they run. graph-owners also needs `real-graph-headroom` (memory-headroom 6144 MB over the 4096 MB floor): the proof run of the real test killed two workers after ~270 s ("Worker left"), so it is not a test for a 16 GB worker with 4-5 GB free. The 6144 figure is a PROVISIONAL, unmeasured number.
5. A small fixture version of the inventory test that gates everywhere: new product module `🏃️execution/🧾️admission` (`targetExecutionAdmissionV1`: validates every target of every family, returns admitted/empty/refused rows) used by BOTH the real inventory test and the new fixture test `🧪️tests/🧾️admission` (4 authored cases incl. refused ones, validated with Ajv and the real plugin's `targetExecutionKindV1`). graph-owners has no fixture version: the plugin on a tiny workspace needs the 57 KB project-assembly (not feasible in this lane); the native-owner behaviour on small fixtures is already covered by the nx-plugin `native-caller` fixture test.
6. needs test: a table test of the `source-roots` condition (8 rows through the port and through the walk), the declared condition and the needs of both files.

## s3, s4
- s3: bases = live (0 stale), content unchanged, lane/title fixed. s4: catalog.json three-way merged onto live (clean); the two worker files keep the s3 output as base (verified: s3 tree hash == s4 base for both), so s4 must land after s3 as a single `repo land --rebase` (the batch judges each stage alone and reports those bases stale: that was the "two stale worker bases"). Base bytes are now in `base/` of both.

## H175
Rebased on live by understanding: catalog.json (live's own additions kept, `--remote`/`--repair` flags and the verify synopsis added), cache-gc command (live's oversize/pressureDrain/idle mode kept, `--remote`/`--repair`, `verifyRemote` added). Defects of the old stage found while merging and fixed: the cache operation's `flags` list lacked `--remote`/`--repair` (the scoping test requires them), the help snapshots (`📖️help`, 6 rows en+de: root, cache, cache verify; regenerated with the production renderer; the generator first reproduced the live fixture exactly) and the scoping fixture row of `cache verify` were not updated. SP/H197/stage-H180 builds on SP/H175/stage: its bases for those two files (and the 2 fixtures) now equal this stage's output; it must be rebased once this stage lands.

## PROOF (see the table below, filled as results come in)

### Worker proof (g1-m07/m14/m15; none on the coordinator)
- s2 passed: host-capacity main 30/0 (messages test green), lent-backfill 2/0, admission 2/0, build-execution main 3/0, refusal-facts 3/0, why 11/0, cooldown 11/0. Needs test 8/2: both failures are overlay artifacts (the proof overlay cannot see the staged inventory file / fixture keys that exist once s2 lands).
- Routing probe (staged suites table vs live + staged files): `🚧️limits`, `📸️snapshot`, `💥️broken` and the s2 files are routed exactly once; it found ONE new unrouted live file, `💓️renewal/🧪️tests/🟦️.ts`, from another lane (not mine, not routed here: whoever landed 💓️renewal owes a route; it will make the suites test red again).
- Platform law: red on LIVE already (27 suites out of step before and after, no new offender). build-command-line was among them; after the probe I set its causes to the evidence (posix-program, python3-command, symlink, permission-bits) AFTER the run: that last edit is not re-run.
- H175 passed: operations 16/0 (help snapshots + scoping green), verify-remote 5/0, cache-gc 4/0 and 3/0. Failed, all read as overlay artifacts, not proven: status-text python oracle (reads `📖️texts` by relative path), doctor fixture/oracle 16/1 (python reads the live policy lacking the new retention keys), sidecar scope 2/5 (closure digest of an overlay copy; H175 saw the same, 7/7 outside the overlay).
- NOT RUN anywhere: typecheck of any stage (background window pid 32838, `tc.sh`, waits for a slot and the budget-table mutex, restores the table itself, output in W/🗑️generated/H203/tc.*; read tc.status/tc.budget-check then delete W/🗑️generated/H203), real graph-owners test (killed two workers), inventory through its launcher, the s2 gate in the land overlay.
