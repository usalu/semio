# WRV: worker revival (14 Dec 19:00 to 19:40, flight 84b in the freeze, no product edit)

## Headline
Dead sidecars are not why 13 workers are silent. 15 of 17 workers are retired (`retired.json`, retired:true; only m07, m12, m14 and the never-retired m20 are not). The topology (`🗺️topology/🔣️.json`) gives `build-agent`, which hosts the readiness sidecar, `onRetired: "stop"`. The supervisor (`🧷️sidecars/🟦️.ts` line 312) never starts it for a retired origin, so no readiness record is written (`sidecars.json` of m03, m06, m08, m15, m17: build-agent `waiting`, pid null; only `fleet-mesh` runs). No stage fault can be fixed on a retired worker, because its stages do not run. Lifting is FLY83's, so I did not touch it. The listed faults are old records (52 to 142 h), so most are no longer current.

## Per-worker table (before = 19:05, after = 19:40)
| Worker | Before | Action | After | Fault from the brief |
|---|---|---|---|---|
| m01 | retired, ready record 21 h, mesh banner timeout | status | still timeout | machine reachable by ping earlier, sshd starves: operator |
| m02 | not in roster (boot too old for fleet-mesh, sidecars.json 80 h) | status | same | m02: see (a) |
| m03 | retired, mesh ok, daemon alive, disk 30 GB | status | same | native stage never runs (retired) |
| m04 | not in roster, 143 h | status | same | operator Step A/B |
| m05 | mesh timeout (no sshd on Windows) | status | same | operator Step C |
| m06 | retired, mesh ok, daemon alive, 36 GB free | status | same | m06: not current (b) |
| m07 | not in roster, not retired, 97 h | status | same | m07: not current (c) |
| m08 | daemon pid 75187, activity.json stage `sync-paused`, seed 36864 of 1.1M | `restart-replica` 75187 -> 72373 (an earlier restart had already put it on the new daemon); status after | running, daemon alive, stage still `sync-paused` | restart cannot help: sync is switched off. A person must run `repo replica sync on` (operator) |
| m10 | not in roster, 13 GB, 80 h | status | same | m10: see (d) |
| m11 | not in roster, working, repo-mcp attempt 872 | `collect` | peer-unreachable | m11: host memory (e) |
| m13 | mesh ok, but daemon null (boot.prev.mjs exit 1, old boot state 12), disk 46 GB | `restart-replica` 38219 -> 13762 | running, daemon alive native:true (turns 152) | revived (still retired, record 215 h) |
| m15 | retired, mesh ok, daemon alive | status | same | native stage never runs (retired) |
| m16 | not in roster, 0.5 GB free (record 90 h) | `collect` | peer-unreachable | operator Step A + disk |
| m17 | mesh ok; board says 2.3 GB, live 61.2 GB free | `collect` | freed 0, reached true, 61.1 GB free, floor 24 GB | board is stale: disk is fine now |
| m18 | not in roster, healer direct-restart 0.7 h ago, 4.1 GB (record 76 h) | `collect` | peer-unreachable | operator Step A |
| m19 | not in roster, offline | status | same | m19: not current (f) |
| m12 m14 m20 | working, native stage compiling | none | none | NTB fix, needs flight 84b install |

Raw outputs: `🗑️generated/wrv/` (before-*, after-*, collect-*, restart-*).

## (a) Faults checked against the live tree
- m02 stage workspace "Concrete captured workspace path required ... vitest/dist/config.js": the importer chain it prints still exists in structure, but the live `📋️used/🟦️.ts` imports only `vitest/📍️declarations` (WSF), so the `vitest/🟦️.ts` link is cut. I tried to confirm with the closure-law test; the run was cancelled on the coordinator's order (flight rule, no verdict). Not reproduced. The real defect is still open: the layering smell. `host-capacity/🧹️disk-recovery/🔌️real` dynamic-imports `📸️snapshot/🟦️.ts` (snapshotBaseV1, snapshotBackingKindV1, snapshotPruneBackingV1) only to find and prune snapshot backings, and the authorizer walk therefore captures the whole snapshot/test-file/typecheck/land closure for a capacity module. Fix (after VIEW READY, test first): move those three functions and their policy into a small leaf module `📸️snapshot/🪨️backing/` (schema first, TS and Rust twin where the Rust copy has one), make `real` and `🧹️lanes` import it, and add a closure law "host-capacity closure contains no 🔬️test-file, 🔬️typecheck or 📸️snapshot/🟦️.ts". Not done.
- m06 `🚪️shims/🟨️.mjs` missing: not current. The file exists, is committed, and `📥️install/🟨️.mjs` imports cleanly on g1-server (`import ok`). The worker's tree lagged, and the record is 82 h old.
- m07 Unowned Cargo compiler flag: not current. UCF owned `share-generics=yes` and the live admission and `.cargo/config.toml` agree. m07's record is 97 h old. The typed error now names the flag if it comes back.
- m10 EACCES lstat on `◻️2d/.../🦀️rust/Cargo.toml`: not reproducible. All directories under 🧰️framework on g1-server have the owner x bit, and I could not inspect m10 (not in the roster). Evidence: only the two `🦀️rust` crate directories fail (they hold a `node_modules` link into the dependency store), readdir works, so the directory has read but no search bit, which is a 0644 or 0666 directory. I audited every chmod and mkdir-mode in the replica, journal, consolidate, snapshot copy (TS and Rust), dependency seal and `provision`. None targets a worktree directory with a file mode. One latent hazard: `🧱️consolidate/🟦️.ts remove()` and `🛬️materialise` `sweepDisplaced`, `keepLost`, `holdBack` call `chmod(path, 0o666)` on whatever path they are given. On a directory that is exactly this flip, and macOS `unlink` of a directory fails with EPERM, which triggers that branch. The directory guards (WKR `healDirectoryAccessV1` in TS, `open_directory` in the Rust snapshot copy) are in the live tree. Not done: guarding those chmod calls with an `isFile()` check and a vector, and a replica audit that reports directories without the owner x bit. Both are frozen (product files).
- m11: see (e). m19: see (f).

## (b) Remote revival
Verbs used: `status` on 16 workers, `collect` on m11 m16 m17 m18, `restart-replica` on m08 and m13. The healer (`heal.jsonl`) already orders `direct-restart` for m02 m07 m13 m18 m19 every 1 to 2 h; it has no effect on the not-in-roster workers because their boot is too old to poll directives. `adopt` needs a roster entry too, so those 7 need a person (operator-actions-1212.md, section "WRV 14 Dec").

## (e) m11 repo-mcp (29 failures in 872 attempts)
The ready log of `v1/origins/g1-m11` shows the failure is a refusal by the memory admission, not a code fault: "run needs at least 2048 MB ... could give out only 1333 MB above its 3276 MB floor (16384 MB, 11775 MB of it held by other applications)". `memory.json`: foreign 11 GB in 377 processes, the Claude app 3.0 GB, fseventsd 2.4 GB, level guard, swap 5.2 GB. Product side: the refusal text already names the holders; naming fseventsd and foreign git reads as a cause with a remedy is the triage item 8 follow-up. Operator: quit the desktop apps on m11 and restart the Mac (resets fseventsd).

## (f) m19 repo-cli compile error
Not current: E0382 was fixed (WKR, `run/🦀️.rs` clone) and the repo-cli check was green 2 x in flight 84's gate at 18:54. The record is 142 h old; m19 is not in the roster and needs a person.

## Not done
- No product edit, no test, no cargo (freeze). Fixes designed above (leaf module for snapshot backing, chmod guards, directory audit) are not written. Run them after VIEW READY with vectors, a Python oracle, en/de texts.
- The only thing that returns workers to ready is a lift (FLY83) after they run the new native code; that includes m03 m06 m08 m15 m17.
- The board numbers for m17 (2.3 GB) are stale; the readiness record is not rewritten while the sidecar is stopped.

## INSTALL REQUEST (WRV)
None: no file changed.


## Round 2 (coordinator): retired workers execute
- Design written: `design-retired-exec.md` (third `onRetired` mode `execute-only`, closed retirement value none/record/sync-off, readiness and eligibility count a retired executing worker as ready, vectors plus Python oracle, both twins), plus the leaf module for snapshot backing with its closure law (m02), the `isFile()` guard for the `chmod 0o666` sites (m10), and the `{holders}` variable for the memory refusal (m11).
- Implemented: nothing yet. The freeze holds (no `FLIGHT 84b VIEW READY` line). Implementation starts on the first line matching `^- FLY[0-9A-Z]+ [0-9][0-9]:[0-9][0-9]: FLIGHT 84b VIEW READY`; this section is then updated with Done and Verified by.
- INSTALL REQUEST (WRV, pending implementation): a Rust cargo flight for the sidecar supervisor and the memory notice, then `restart-replica` on every retired reachable worker (m03 m06 m08 m13 m15 m17), so their build-agent starts by itself. Until then nothing changes on the fleet.


## Round 3 (after FLIGHT 84c, 14 Dec 20:3x): implementation

### Done
- **Retired workers execute (`execute-only`).** Schema first: sidecars schema `Retirement` (none|record|held) with the `starts` table and en/de texts; topology `onRetired` enum gained `execute-only` (build-agent only; scheduler, cache, compile-health stay `stop`, fleet-mesh stays `run`). TS supervisor `sidecarStartsWhileV1` and daemon caller (sync off => `held`, retired.json => `record`, else `none`). Rust twin: `Retirement`, `starts_while`, supervise `tick(..., retirement, ...)`, daemon caller. 9 new vectors, independent Python oracle branch, topology oracle expectation updated, README.
- **m10 chmod guard.** New `🔏️file-mode/` (`chmodFileOnlyV1`: lstat, regular file only; directory, link, missing path never touched) with vectors, Python oracle, TS tests. Replaced every `chmod(x,0o666)` in `🛬️materialise` (3), `🧱️consolidate` (1), `📒️journal` (1). A test greps those files for a bare `chmod(...0o666)`.
- **m11 holders text.** `memoryUnreachableNamed` (en/de) and schema constant `RefusalHolders` (maximum 3, 40 characters); TS `formatHostWardenHoldersV1` (warden) and gate wiring (falls back to the plain text when no holder is known); Rust `notice::holders` plus `unreachable_refusal(..., holders)` wired in the selection; shared vectors `🧪️tests/🫙️holders/🧬️vectors.json`, Python oracle, Rust test reading the same vectors.

### Verified by
- `repo test-file` sidecars tests: 27 pass, 0 fail.
- `repo test-file` file-mode tests: 3 pass, 0 fail (vectors, oracle, no-bare-chmod law).
- `repo test-file` holders tests: 3 pass, 0 fail (vectors, oracle, en/de).
- `repo test-file` consolidate tests 158 pass, journal tests 12 pass, 0 fail (after the chmod edit).

### Not done
- **Rust is written, not compiled.** FLY83 line 647: cargo is FLY83's until FLY83 reports. Unverified: sidecars crate, daemon crate (supervise), host-capacity selection `notice.rs` and its test, journal blob `chmod` (Rust twin of the file-only guard is NOT yet written; the TS side is done).
- **m02 leaf module not written.** `snapshotBaseV1` needs `landOverlayBaseV1` (which imports typecheck) and `snapshotPruneBackingV1` needs the whole prune family; a real cut means moving about 400 lines and changing ~17 `RealDiskContextV1` callers, which is a separate ticket. The layering smell stays. The closure-law run of the authorizers did NOT reproduce "Concrete captured workspace path required"; it failed on an unrelated finding: computed import sites in `⚡️caching/🌐️vite/🟦️.ts` (3) and `🌐️vite/🕸️wasm/🟦️.ts` (1) are not in the declared table.
- Board marking "ready (retired, execute-only)" and `facts.dirModes` audit: not written.
- Topology Python oracle and topology TS tests: not run.

### INSTALL REQUEST (WRV, final)
After FLY83 reports cargo free: `repo cargo check -p` for the sidecars crate, the daemon crate (with supervise tests) and the host-capacity selection crate, run their tests; then restart-replica on m03 m06 m08 m13 m15 m17 so build-agent starts by itself under `record`. No lift needed.


## Round 4 (14 Dec 21:1x): the deferrals done in this ticket

### Done
- **m02 leaf module.** `📸️snapshot/🪨️lane-store/🟦️.ts` now holds `snapshotBaseV1`, `snapshotLaneNameV1`, `snapshotTakeLaneV1`, the whole prune family, `snapshotMountsV1`, `snapshotBackingKindV1`, `snapshotPruneBackingV1`, `snapshotOverlayRootV1`, `SnapshotPolicyV1` and the backup suffix. `landOverlayBaseV1` moved to `🚉️land/🏠️overlay-base/🟦️.ts`, so disk recovery no longer reaches typecheck through `land`. About 38 importers updated, no re-export, no port needed. The owner-pool reaper reads its policy constant from the schema instead of importing the whole owner-pool (the second route into the snapshot, typecheck and test-file code). Closure law: `🌡️host-capacity/🧪️tests/🪨️lane-store-closure/🟦️.ts` (the import closure of `🧹️disk-recovery/🔌️real` holds no library snapshot capture, test-file, typecheck or vitest). It failed before the cut (listing 20 files) and passes now.
- **Computed import sites.** `⚡️caching/🌐️vite/🟦️.ts` (3) and `🌐️vite/🕸️wasm/🟦️.ts` (1) added to `ComputedImportSites`; the authorizers closure-law test passes 11/0.
- **m10 Rust chmod twin.** `chmod_file_only` in `📒️journal/🛢️blob/🦀️.rs` (the blob `chmod` goes through it), tested against the shared vectors of `🔏️file-mode`.
- **Board marking.** `workers.state.readyRetired` (en/de): a ready worker whose tree verdict is `retired` prints "ready (retired, runs offloaded jobs only)"; TS `workerStateKeyV1` and the Rust renderers (`🖨️render`, `📝️worker-report/🖨️text`).
- **`facts.dirModes` audit.** New `🔁️replica/🔏️dir-modes/` (policy schema with en/de, vectors, Python oracle, TS audit); optional `dirModes` in `ReplicaStatusRecord`; TS status publisher and Rust `report::dir_modes` (refreshed at most every 5 min) write it; it shows in `repo replica status --json` under `record`.
- **Topology.** Python oracle `check` rc 0.

### Verified by
- `repo test-file`: file-mode 3/0, holders 3/0, dir-modes 4/0, retired-state 2/0, sidecars 27/0, closure law lane-store 1/0, authorizers closure law 11/0, disk-recovery/orphans/stages/host-pressure/short-base tests pass, consolidate 158/0, journal 12/0.
- `repo cargo test`: `semio-framework-replica-sidecars` 13/0, `semio-framework-replica-daemon` 46/0 (incl. dir-modes vectors and the retired-daemon test), `semio-framework-replica-journal` 21/0 (incl. file-mode vectors). `cargo check -p semio-framework-capacity-run-admission --lib` rc 0 (my `notice.rs`).
- `repo typecheck` found one real path error in the new leaf (fixed) and one type error in my `workerStateKeyV1` (fixed, test green).

### Not done / not mine
- `semio-framework-capacity-run-admission` tests do not compile: `🎫️gate/🚪️selection/🧪️tests/🦀️.rs:107` uses an unimported `decision` (file modified by another lane). My `notice::holders` Rust test cannot run until that is fixed; the lib compiles.
- `semio-framework-repo-fleet-status` test `every_view_is_byte_identical_to_the_typescript_twin` fails on a line-order difference of "Ausgehend ausgelagerte Aufgaben" versus "Vom Wächter abgebrochene Prozesse" (not a worker-state line); the readyRetired change is not covered by that fixture. Needs the owner of those summary lines.
- Topology TS tests: 67 pass, 12 fail, all in group-server and provisioning parts (other lanes' edits: `🥾️provision`, `🛠️service`), none on `onRetired`.
- Disk-recovery tests: 2 fail on the `cargo-unit-hashes` writer (another lane's registry edit). Snapshot test "a required fresh snapshot that never settles" times out at 120 s (not investigated).
- `restart-replica` round on m03 m06 m08 m13 m15 m17: not run, FLIGHT 85 has not landed yet; it must follow the install.

### INSTALL REQUEST (WRV, final)
FLIGHT 85 must carry: replica-sidecars, replica-daemon (supervise retirement, `dir_modes`), replica-journal (`chmod_file_only`), capacity selection `notice.rs`, repo-fleet-status render/worker-report. After it lands and the workers run the new code: `restart-replica` on m03 m06 m08 m13 m15 m17 (build-agent then starts under `record`), no lift needed.

## Round 5 (WRV, 21:00-21:57)

### Done
- Red tests taken over: selection tests `decision` alias; disk-recovery tests native `cargo-unit-hashes` area (32/0); fleet-status schema/runtime metric ids deduped and `views.json` regenerated from the TS twin (+ `ready-retired-worker-en/de`); topology TS tests 79/0 (the 12 failures were other lanes mid-edit, nothing of mine to fix).
- Mesh gate verb `rebaseline` (none | `cancel`): schema (Verb, Policy.verbs `cancel-word`, Policy.rebaseline, Fixture.rebaseline), `🟨️.mjs` (`meshRebaselineMarkerV1`, `meshRebaselineV1`, verdict, dispatch), `🟨️.d.mts`, Rust twin (`cancel-word`, `rebaseline_marker`), fixture (4 gate + 2 marker cases), TS behaviour test, Rust test, Python oracle. Applied by `wrv-drafts/apply-rebaseline.py` at 21:41.
- Snapshot "never settles": `snapshotRunV1` forwards `now`/`sleep` to `settleModuleCutV1`; the test uses a virtual clock and now expects the typed bilingual refusal `BUILD_SNAPSHOT_MODULE_UNSETTLED` (the settle refusal that a torn cut produces after the bound; the older expectation `consistent-fresh-...` could not be reached since settle throws first).

### Verified by
- bun mesh tests 32 pass / 0 fail; Python mesh oracle 76 checks / 0 mismatches (dry run copy).
- bun snapshot tests 50 pass / 0 fail (was 49/1 with a 120 s timeout; now sub-second).
- `cargo test -p semio-framework-replica-sidecars` 14 pass / 0 fail (includes the mesh fixture test with the rebaseline markers).
- topology TS 79/0, disk-recovery TS 32/0.

### Not done
- `cargo test -p semio-framework-repo-fleet-status`: 3 pass, 1 FAIL `every_view_is_byte_identical_to_the_typescript_twin` (run 21:56, output not kept; re-freeze began 21:56 so not diagnosed or rerun). To do after LANDED: rerun with full output, diff the failing case against `views.json`.
- `cargo test -p semio-framework-capacity-run-admission` not rerun (two other-lane lane-loan failures expected, holders test passed earlier).
- One `repo typecheck` of my files not run.
- `restart-replica` on m03, m06, m08, m13, m15, m17 (before/after) waits for FLIGHT 85 LANDED.
- Rebaseline of m17 needs flight 86 (or 85 if it captured the verb).

### INSTALL REQUEST
Closure files changed in the lift window: mesh `🧬️schema/🔣️.json`, `🟨️.mjs`, `🟨️.d.mts`, `🦀️.rs`, its fixture/tests/oracle; `📸️snapshot/🟦️.ts` and its test. Flight 85 should capture them if it can; otherwise flight 86 (verb `rebaseline` on every worker).

### Round 5 addendum (22:0x, re-freeze was retracted)
- Fleet-status parity fixed: the 2 new `ready-retired-worker-*` cases lacked the `origin` view (first known origin, narrowed text and json) that every case with origins carries; `wrv-scripts/regenerate-views.ts` now generates it (all other cases reproduce unchanged) and `views.json` is regenerated. `cargo test -p semio-framework-repo-fleet-status`: 4 pass / 0 fail (was 3/1).
- `cargo test -p semio-framework-capacity-run-admission`: all pass except 2 of the lane-loan lane (`exact_lane_loan_is_stamped_and_excludes_a_light_waiter`, `small_fixed_requests_the_light_lane_admits_are_never_left_waiting_for_the_exact_reservation`), in-progress selection policy of another lane, not mine; my holders test passes.
- Typecheck of mesh tests, snapshot tests and fleet-status: NOT done (stopped at the 22:01 re-freeze; rerun after VIEW READY).
- Still after LANDED: restart-replica round, and rebaseline of m17 if 85 carried the verb.

## Round 5 landing round (after FLIGHT 85b LANDED 22:32)

### Done
- Installed gate carries the verb: `rebaseline x` on m17 answers `argument-invalid` (not `verb-unknown`).
- `restart-replica` (replica pid before -> after): m06 51538 -> 31129; m08 16241 -> 67858; m13 13762 -> 56508; m15 25323 -> 25842 (changed from 65563 before my call: restarted by FLY83 in between). m03 (daemon age 9 s) and m17 (218 s) were already restarted by FLY83 after the landing; not restarted again (coordination line).
- Status before -> after (mesh `status`, `wrv-scripts/mesh-snap.py`): all six: boot 42 (m08 39 before), daemon alive, beat run, phase running after restart (m03 was `starting`, now `running`). Fleet view after: m03 working stage tools 4/5; m06 working stage native 1/5 attempt 191 (21 failed in 12 h in this stage); m08 stale readiness beat, stage workspace 5/5, record 55.6 h old, replica stalled (marker rebaseline=true, resynced=false, boot version 39 before; needs its own attention); m13 working stage repo-mcp 2/5, rebaseline marker present, not resynced; m15 working workspace 5/5; m17 working stage repo-mcp 2/5.
- m17 `rebaseline`: answer `{marked:true,already:false,restarted:{before:95595,after:96194}}` at ~22:40; marker lifted by the replica after about 3.5 min (`resync.rebaseline` true -> false, `resynced` true); daemon alive, beat run.

### Not done / limits
- Audit of `.cache/f/lost/` content of m17: the gate has no verb that lists it (`log` shows only the closed list of state files, no lost/ line); the replica keeps differing files there by design. A verb or `log` entry listing `lost/` (names, count) is a follow-up; FLY83 can read it on the machine.
- m08 and m13 already carried a rebaseline marker (set by someone else) and are not caught up: `rebaseline` not repeated.
- Warning in the fleet view: m17's remote cache credential refused 6 times (origin retired or registration missing); not mine.
- Typecheck: see the coordination line.

### INSTALL REQUEST
None new (the verb is installed with 85b). A `lost/` listing in the gate `log` verb would need a later flight.

## Round 5 follow-up (22:50-23:10): m06, m08, m13, lost/ listing, old-boot peers

### Done
- m06 (stage native, attempt 191, 21 failed/12 h): root cause = missing registration (`repo fleet run doctor --on=g1-m06`: "scheduler has no registration for g1-m06"; cache refused its credential 271x/15 min); sidecars healthy (boot 42, digest 587f.., 44 GB free). No gate verb renews it; RCU owns the registrations of m06, m13, m17 (coordinator), so not duplicated.
- m13: rebaseline marker still present at 22:47, replica applying (checkpoint every minute, 351697 total rows in the beat); not cleared yet, nothing to do but wait.
- m08: gate and entry were old (bootVersion 39; `log`, `rebaseline` answer verb-unknown), replica stalled with 693471 queued events. Adopted the healer-pinned snapshot `b6cf88053ffd` (bootVersion 42, 3758 files) with the old gate's `adopt` (`wrv-scripts/adopt.mjs g1-m08 go`): install `installed v42, gate refreshed`, replica restart 67858 -> 78385. Its new gate reports `sync: {enabled:false, ageMs 94887752}` (about 26 h): the cause of the stall is a PAUSED SYNC (a person ran `repo replica sync off`), plus a rebaseline marker someone else left; resync still `rebaseline true, resynced false`.
- Product for flight 86 (applied, `wrv-drafts/apply-sync-lost.py`): gate verb `sync-on` (removes `.cache/f/sync.json`, answers `{was:"on"|"off"}`; schema Verb, Policy.verbs, Policy.sync; JS `meshSyncOnV1`; gate dispatch; d.mts; fixture gate cases `sync-on`, `sync-on now`; the Rust twin needs no code, `none` arguments) and `status` facts `lost` (`meshLostFactsV1`: rounds, files, bytes, up to 20 sample paths with size, `truncated` above 5000 entries; schema `DaemonFacts.facts.lost` required, null without the directory); TS behaviour test; Python oracle 78/0.
- Old-boot check of every peer (mesh `status`, 23:0x):
  - m03 42 running; m06 42 running; m12 42 and m14 42 (no boot state, lifted workers); m13 42 running (rebaseline marker); m15 42 running; m17 42 running (lifted by FLY83 22:49); m20 42 running.
  - m08 was the only reachable worker on an old boot (39), now 42.
  - Unreachable: m01 (ssh connection reset on 192.168.178.77:22977, mesh sshd not answering), m05 (ssh timeout on 192.168.178.65:22977); m02, m04, m07, m09, m10, m11, m16, m18, m19 are not in the mesh roster (need the operator's Step A, `T/operator-actions-1212.md`). None of these can be adopted from here.

### Verified by
- JS syntax; Python mesh oracle 78 checks 0 mismatches; mesh bun tests 33 pass 0 fail (with the new `lost` and `sync-on` test); sidecars cargo test with the new fixture cases: see below.

### Not done
- m08 `sync-on`: the verb exists in the product but only flies with 86; until then the operator runs `repo replica sync on` on m08. After 86 is installed (and adopted on m08) `node mesh.mjs call g1-m08 sync-on`, then wait until `resync.rebaseline` clears.
- Typecheck of my files: the repo-wide `typecheck:local` run was still going after 7 min and printed no result.
- m01, m05 (sshd down), nine peers not in the roster.

### INSTALL REQUEST
Flight 86: the mesh files (`🧬️schema/🔣️.json`, `🟨️.mjs`, `🟨️.d.mts`, fixture, tests): verbs `sync-on` and `rebaseline` already installed, `status` facts `lost`.

### Addendum (23:1x): sidecars cargo and typecheck
- `cargo test -p semio-framework-replica-sidecars`: 15 pass / 0 fail, with the mesh fixture (sync-on cases) and the sidecars fixture. The earlier red `every_case_of_the_fixture_gets_its_verdict` ("outlives is not a flag") was another lane's new `outlives` child flag (Rust and TS code 21:56-21:58, test-first) without the shared fixture: I added `"outlives": false` to the 160 children of `sidecars/🧪️tests/🧫️fixtures/🔣️.json` (topology JSON already had it).
- Typecheck (`typecheck:local`, 1102 s): 3 errors; one was mine (`fleet-status/🧪️tests/🏷️retired-state/🟦️.ts` indexed a missing `Texts` definition) and is fixed (test 2/0); the other 2 are `🗓️scheduler/🧪️tests/🟦️.ts` (576, 585) on `SEMIO_HOST_CAPACITY_GRANT`, another lane's test, not mine. A rerun of the typecheck is still due once the lanes settle.

## Round 6 (WRV, 23:1x): m01, m05, m13

### m01 (mesh sshd resets connections)
- Evidence: the host is up (ping 1-15 ms, port 22 refuses, the arp entry is the same Mac mini 01) and port 22977 has a LISTENER that accepts the TCP handshake (`nc` succeeds 5 of 6 times) but resets the connection before sending the SSH banner (`kex_exchange_identification: read: Connection reset by peer`; one attempt later returned status 255 with an empty error). That is a wedged or starved mesh sshd (or one throttled by MaxStartups), not a port conflict, not a host-key problem (it dies before the key exchange), not a firewall (the handshake completes).
- Store: `origins/g1-m01/mesh.json` and `attest.json` are 7 h old (19:03: service running, 12 keys accepted, sshd log clean: publickey logins from m08/m83 worked, last line "BSM audit: bsm_audit_session_setup: setaudit_addr failed"), `boot-fault.json` exit 75 x3 (12-13 21:34); at 22:38 heal-g1-m14 ordered a directed restart of its boot stage through the store (`supervisor-restart.json`), no outcome file, so nothing on m01 consumed it: its replica is not running (no publish since 19:03).
- No remote fix path: every gate verb needs the sshd; the store-carried restart needs a running boot stage. Operator action (already in `operator-actions-1212.md`): at m01 `launchctl kickstart -k gui/$(id -u)/tech.semio.fleet.mesh` (and check that the replica agent is loaded), log in if the login window is shown.

### m05 (Windows, no sshd)
- The mesh has no sshd on Windows by design (`mesh.json`: `"service":"unsupported"`); it is reached only through the store. Existing store-carried channels: heal's `supervisor-restart.json` (directed boot-stage restart; heal-g1-m08 ordered one at 20:23 and the boot stage restarted: `supervisor-outcome.json` state restarted, pid 41120; heal-g1-m15 ordered another at 23:00 without outcome) and `repo fleet collect` requests (m05 answered collect requests until 12-10).
- Why it does not recover: the fleet status says m05 is offline with no sign of life for 21.2 h, its last published errors (01:59) are `blocked:disk-short` x5820 and `blocked-long:publish-lag` x15098 (Windows disk full, manifest untrusted), 25114 events behind. A restart directive cannot help a machine that is off, asleep or logged out, and a full disk needs the collect channel, which the stalled replica does not answer (last collection refused 115.8 h ago).
- Coordination: the 9 old-boot workers and m05 must share one channel (OLD: store-carried update/command). The existing directed-restart and collect requests are the only store verbs today; an update channel should reuse the signed `supervisor-restart.json` request shape with a `code` digest (adopt over the store) instead of a second design. Posted to OLD in `coordination.md`; m05 needs the operator first (power/login, free disk).

### m13 (rebaseline marker)
- Not clearing, and the cause is a restart loop, not a missing marker rule: m13 runs its daemon from the worktree source (`boot.state.source: worktree`) and reloads it ("graceful reload") whenever the worktree code changes; the attested daemon digest changed 409eae48 -> b5591828 -> a5eeaa6e within 3 minutes and the daemon pid changed 56591 -> 86920 -> 87715 -> 89326. After each reload `incoming` stays near 67000 (67330, 67205, 66653, 67309) and `files` moves by 18, so the apply never gets ahead; the rebaseline marker holds until the replica caught up with every origin.
- FLY83's 23:02 line has the same picture (sync false, 69194 incoming). bootVersion on m13 is now 43 (a newer entry arrived). To make it converge it must run pinned code (a `code` source, `source: code` with a sealed digest) instead of the moving worktree; with the worktree source it only converges when the tree stops changing. No gate verb pins it; `adopt` of a snapshot would install a pinned code (the same mechanism used for m08).

### INSTALL REQUEST
None new. For flight 86 the `lost` facts and `sync-on` stay as requested before.

## Round 7 (daemon churn, takeover hold)

Done
- Root cause of the daemon digest/pid churn: a running native daemon hands over (graceful reload) to every newer record of v1/native/<target>; the store held 8 darwin-aarch64 records, 5 published within 13 min; fleet digest uniformly a5eeaa6ecd94 at sample time. adopt does NOT pin the daemon (installs boot program and gate, restarts replica; boot loop is worktree-first, sealed code is fallback only).
- Fix drafted and applied (wrv-drafts/apply-takeover-hold.py, idempotent): hold rule nativeUpgradeHoldV1 / upgrade_hold (rebaseline, then dwell 30 min, then quiet 10 min), schema Hold/HoldCase + policy takeoverDwell/QuietMilliseconds, 8 shared fixture rows, Python oracle, TS and Rust tests, wired into takeoverV1 and the supervisor upgrade_from_store.
- restart-replica m06 31129->3653 and m13 56508->8865 (FLY83 request); both attest digest 5b35febb88432a95, sync false.
Verified by
- node --check of the entry; native Python oracle: all vectors agree.
Not done
- bun entry tests and native cargo: not run yet (bun run waits on the live promotion lock held by pid 88846); full pin-to-sealed-snapshot design (promotion-only adoption) needs FLY83's promotion marker.
- Per-worker churn per 10 min: sampler kept only one sample per worker.
INSTALL REQUEST: flight 86 carries the entry, native publication and supervise changes above (boot 43).

### Round 7 addendum (final)
Done: takeover hold (dwell 30 min, quiet 10 min, rebaseline) in entry/native/supervise with shared vectors (9 rows incl. a future-dated record) and Python oracle; limits from the schema only; gate companions (installed gate carries its relative imports; refresh/seal/restore); retired_view (a store blip keeps the retirement view); stopTurns=16 and join_within_turns in the daemon test helper; retirement test fixture daemonDigest made a valid sha256.
Verified by: entry bun 66/0; native cargo 18/0; daemon cargo stop-turns 1/0, retired filter 4/0, retirement 7/0; native Python oracle agrees.
Findings: sync:false has four causes (pause file, retired, rebaseline, lagging); retirement never writes sync.json and a retired worker keeps pulling (no deadlock). m08 is the only real pause (sync.json, 27 h). adopt does not pin the daemon to sealed code.
Not done: full pin-to-sealed-snapshot / promotion-only adoption (needs FLY83's promotion marker); m08 sync-on after flight 86; m06/m13 lift (FLY83) while they drain.
INSTALL REQUEST: flight 86 carries 🥾️entry/🟨️.mjs, 🔄️native (schema, fixture, publication rs, oracle), 🏃️daemon (supervise rs, selfcheck, tests), 🧬️schema of the daemon (stopTurns).

### Round 8 (promotion marker)
Done: schema-first promotion marker (Promotion, Publication.promotion, fixtures proof/promotion and 4 promoted-or-not upgrade rows), TS (nativePromotionProofV1, nativePromotionHoldsV1, promoteNativeV1, entry command `promote`, readers carry `promoted`, nativeUpgradeV1 ignores unpromoted records) and Rust twin (promotion_proof, promotion_holds, promote, Record.promoted, upgrade filter; supervise adopts through it), independent Python oracle; T/flight-retry.sh runs the verb from the source entry after a successful install and exits 76 on failure; older tests now promote after publishing.
Verified by: entry bun 68/0; native cargo 19/0; full daemon crate cargo --tests 48/0; native Python oracle agrees.
Not done: authenticity beyond tamper evidence (the proof is a hash of the fields; the authority is that only a landed flight runs the verb); the first real flight 86 landing is the live proof.
INSTALL REQUEST: flight 86 carries 🔄️native, 🥾️entry, 🏃️daemon supervise tests and T/flight-retry.sh.

## Round 9 (pre-landing check of the revived workers, 02:5x)
Done (read-only):
- m02, m10, m16, m18, m11 each hold a store `retired.json` (retired:true, by g1-server, Dec 11-12); their last segment was written on Dec 11-13 and has not grown since, so they publish nothing and only pull. No retirement needed.
- m07 (retired.json says retired:false, lifted Dec 13) publishes now (segment 22 written 02:50): 111 events since 1797200000000, base chain checked against the global previous sha of each path: 2 mismatches, both on one file (chain-probe.test.ts, a concurrent edit), the rest are consistent edits of a ticket markdown file. Not the stale-bytes pattern (that one is thousands of old puts). m20 publishes too (segment 0 written 02:50): 2947 events, 10 mismatches (0.3 %), all null-base recreates after a delete or one lane file: normal. Nothing retired by me.
- m11 sync false = cause 2 (retired.json by g1-server, parked: pulls only, 857k incoming). m20 sync false: no sync.json, no rebaseline marker, no retired.json, not retired, so by elimination cause 4 (lagging with 333k incoming; the attest does not carry the verdict).
- m13 is DRAINED (incoming 6, apply idle, lag 1.1 s) but sync false because its rebaseline marker is still in force (resync.rebaseline true, resynced false, 29 lost files): lift candidate for FLY83 once the marker clears.
Not done: landing steps (watch armed), m08 sync-on, m06/m13/m17 drain report after landing.

## Round 9 addendum (03:5x): m16 torn-snapshot check, lift checklists, catch-up rate

### m16 self-check failure (read-only)
- Sealed snapshot `a00bffd51cb7...` is NOT torn: its `module-hold/🟦️.ts` (mtime Dec 11 04:45) exports `syntaxEligibleV1` (line 206) and its importer `module-hold/🔗️replica/🟦️.ts` imports it. Exporter and importer inside the snapshot agree.
- The error names the module path `/Users/ueli/Documents/semio/...module-hold/🟦️.ts`, which is m16's own WORKTREE, not the snapshot. The dry run mixed the sealed (newer) importer with m16's local (older, undrained) exporter: a torn mix between snapshot and a stale worktree. atMs 1796963079671 is just before the export landed (04:45). m16 has 810k incoming undrained, so its worktree never received the export.
- LIV's missing-export proof guards promotion of such snapshots; it does not heal m16's stale worktree.
- Recovery counter: no manual reset. `🆕️newer-code/🟦️.ts:62` starts at attempt 0 when the previous state is `exhausted`; only a new daemon boot retries (docstring line 8). So the promoted daemon boot is the reset.

### Lift checklists (FLY83 owns lifts; all five are retired, silent, not in the mesh roster, incoming frozen 0/min over 5 min)
Order for m02, m10, m11, m16, m18:
1. Flight 86 landed, PROMOTE rc 0, marker per target.
2. Deliver boot 43 + promoted daemon through the store-carried directed restart (supervisor-restart.json, mode rebaseline) from a peer healer; they cannot be reached by the mesh.
3. Fresh sealed snapshot published by a healthy origin after the promotion (verified exporter present), then the restart.
4. Rebaseline marker (receive-only) until caught up; incoming drains to near 0 (m02 509k, m10 853k, m11 857k, m16 810k, m18 880k).
5. Lift by FLY83 once drained and attest shows the promoted digest.
Per-worker extras: m11 is on the oldest daemon (`9f45a6f9e1b0`) and guards show modeMismatch 2, trackedIgnored 2, caseIgnore 5, so fix those first. m16 needs a fresh sealed snapshot (above); newer-code counter resets itself at boot. m02/m10/m18 are mid-recovery (attempts 1-4) and will finish on their own with the promoted daemon.

### m20 catch-up (5 min sample)
- incoming 325684 -> 324372 (262/min net), files +266/min; ETA about 1240 min (about 20 h) if nothing new arrives. Daemon digest `ba8ec521db50`, same as healthy workers, lag 1.1 s, disk 91 GB free. Limit is apply throughput (not disk, not old daemon). No fix found without a code change; it is converging but slowly.
- m06 29/min (ETA about 39 h); m13 drained (0); m08 flat at 20320 (paused, needs sync-on).

## Round 10 (04:2x): catch-up throughput drafts (closure: draft only, nothing applied)
- Profile of m20 (daemon activity.json stages, slow-turn log, beat): turns last 1-15 s; follow gets ONE 500 ms slice per turn (measured 0.5-2.7 s incl. preamble) and applies 1-13 rows in it; publish up to 10 s, fleet attest 1-2 s, git up to 1.2 s, watch up to 1.7 s share the same turn; 915 loop turns/s on the beat is the idle counter, not the cost. absorb examined 386k, settled 0, left 322k: it resweeps every 5 s and reads the pack stems and local packs before its gate. Result: 228-262 rows/min.
- Draft 1 `T/wrv-drafts/apply-follow-share.py`: pace `catchUpQueue` 2000 and `catchUpFollowSliceMilliseconds` 4000; `follow_slice_milliseconds(queued)` picks the slice; unit test pins the table. Expected: follow share per turn rises about 4-8x while the queue is large.
- Draft 2 `T/wrv-drafts/apply-absorb-mark.py` (agree with ATM): a finished pass is sealed with the generation (events folded); no resweep while nothing arrived (safety 5 min); the gate runs before the pack-stem listing and local pack read.
- Bench draft `T/wrv-drafts/engine-follow-bench.rs.txt` (6000 files, 500 ms slices, per-step times via `marker`); scratch overlay `/private/tmp/claude-501/s/wrv-bench` (run with `repo tools exec --cwd` from the live root). Baseline and after run back to back in wave B, same load; queued cargo run cancelled.
- TS twin: none; `followSliceMilliseconds` exists only in the native daemon schema.
- Self-check (TS) fixed and tested (`sealedSelfCheckV1`); the Rust self-check needs none (embedded data).

## Round 10 addendum: the flip-back of native-build/🎟️admission/…/Cargo.toml (read-only, 04:5x)
Journal (store segments, path events, newest last; sha prefixes): c0d4 -> 5515 (m07, Dec 12 17:38, protocol 8530...) -> e9f8 (m14, today 03:45:34, base 5515, protocol 5a20...) -> 5515 (g1-server 04:37:25, base e9f8) -> e9f8 REASSERT (m14 04:37:26, base 5515) -> 5515 (g1-server 04:43:55, base e9f8) -> e9f8 REASSERT (m03 04:43:57, m12 :58, m15 :58, each base 5515, `reassert:true`).
- Writer of the new value: g1-server (this machine, the replica applying the local rewrite). The flip-backs are published by m14, m03, m12, m15, all on the CURRENT native daemon `ba8ec521db50`. Not m11, not an old daemon, no live agent there: each one is a reassert event written by the daemon itself 1-3 s after the put arrived.
- Mechanism (⚙️engine/🦀️.rs `hold_stale_puts` -> `ring_holds` in 🎣️tiers, then `reassert_head`): the content 5515 is an OLDER content of the path in the ring of every peer (it was the head on Dec 12), the put's base equals the head e9f8, and the origin g1-server is not vouched for this head. `ring_holds` returns true when `base == head` unless `saw_head || reassert`, so every peer holds the put and `reassert_head` republishes its own head over it (marker `reassert`). A deliberate edit back to an older content is indistinguishable from a stale tree for this rule; nothing in the put proves that the writer saw the head, and after the reassert the next write by the same origin is held again. The fleet therefore flips back every deliberate revert, each time, on every peer.
- Cause of the content flip itself: the new value is the content the file had on Dec 12 (the schema lost `growthNeeded`), and m14 had published the intermediate 5a20 value at 03:45.
- Fix draft (wave B, closure): `T/wrv-drafts/apply-ring-defiance.py` (--dry ok). A held put is remembered per origin and content (`defied`, with the hlc of the held put); when the same origin writes the same content again with an hlc newer than the reasserting head (so its clock merged the reassert, it has seen the head), the ring rule no longer holds it (`saw` is true). A deliberate revert then sticks on its second write instead of being undone forever. Test to add in ⚙️engine/🧪️tests/🦀️.rs with the patch: replicas a (v1 then v2), b, c; c writes v1 back (base v2) -> b holds and reasserts v2; c applies v2 and writes v1 again -> b applies v1. The TS twin (`🛬️materialise` ring hold and `reassertHead`) needs the same rule; shared vector in the tiers `RingCase` schema (add `defiance`). Residual: one lost write per revert; a stale tree that replays the same content twice after seeing the reassert is also released (it did see the head).
- Until then: whoever edits back to an older content must write it twice (or change one byte), do not rewrite the file by hand during the freeze.

## Round 10 addendum 2: the ring hold on `base == head` (revert-keeps-coming-back), drafts for wave B right after absorb-mark
- The real case the check was written for (result-sw.md "Ring hole FV 6.17", vector "g1-m14 re-puts a content g1-m08 pushed and g1-m03 replaced, on g1-m03's head, without ever having seen that head", result-hel m13 shape, the 10,700 regressing puts of 11.12): a tree whose REGISTER row carries the head hash although its file still holds an older content (adopted from a snapshot, a seed or a kept put, never matched against the disk) publishes the old file as an "edit" with base = head. The receiver cannot tell that from a deliberate revert, and the vouching it used (`sawHead`: authored/built on the head) is evidence only after the first accepted put, so every first revert of a new origin is held and every peer reasserts over it (all "my revert comes back" reports: RCU's revert to HEAD, lanes' undo edits).
- Clean rule (coordinator's): the receiver holds only when the base is NOT the head (absent or an older ring content); a base that is the head is causal proof the writer applied it. The stale tree is vouched for explicitly where the evidence is, on the PUBLISHER: a register row with an unknown stamp (mtime 0, never seen) publishes no base for an edit (then the existing rule "no base + older content = held" catches it); a verified row and the holder's explicit reassert publish their base as before.
- Drafts (dry runs clean; nothing applied; closure + TS):
  - `T/wrv-drafts/apply-ring-base-head.py`: tiers Rust `ring_holds(ring, head, sha256, base)` and TS `ringVerdictV1(ring, head, sha256, base)` (sawHead/reassert removed), schema `RingCase` without `sawHead`/`reassert`, fixture `ringVerdicts` (18 rows, exactly 2 flip hold -> apply: the m14 base-on-head row and the adversarial base-on-head row, 2 renamed), Python oracle, Rust/TS/recovered tests, engine `hold_stale_puts` and `learn`-call sites, TS `holdStalePuts` call (sawHeadV1 deleted), TS stale-ring.ts (3 tests rewritten), Rust a/b/c scenario `a_deliberate_revert_to_an_older_content_sticks_on_every_peer_at_once` (a: one then two, c reverts to one on base two: all three trees end at one with no reassert).
  - `T/wrv-drafts/apply-publisher-vouch.py`: Rust `unverified` in publish (`known.mtime_ms == 0.0 && seen_ms.is_none()` and not reasserting -> base none) and the TS twin in the publish loop.
  - Part 2 after green: delete the unwritten evidence state (Rust `RingState.vouched`, `learn_heads` vouching, 4th ring-memo column; TS `rings` vouched) and the superseded `T/wrv-drafts/apply-ring-defiance.py` (deleted already).
- Open risk to settle with the whole engine suite in wave B: the publisher rule changes `base` for unverified rows (adopted/kept/seeded), which `lineage::stale` and the held/reassert flows read; any existing scenario that edits over an unverified row and expects its base will show it. If the suite shows more than a few, narrow the rule to rows adopted by snapshot/seed/jump only (a flag on `Known` instead of the stamp).

## Round 10 addendum 3: explicit register-row flag (replaces the stamp proxy), part 2 (all drafts, dry runs clean, UNCOMPILED)
- `T/wrv-drafts/apply-register-flag.py` (replaces apply-publisher-vouch.py, deleted): `unverified` on the register row, schema-first. Rust `Known.unverified` (no default: all 45 literals and `learn(.., unverified)` state it; adoption sites true = the 17 engine/stage/sets/follow sites that used the stamp (0.0, None); verified updates false); persisted: WAL/state flag bit 8 (`💾️state` schema `unverified`, Rust wal Entry + TS `WalEntryV1`/codec), `to_state`/`from_state`. Verification: the existing stage scan (⚙️engine `known.unverified` instead of the stamp) and every publish/apply that writes a fresh row. Publisher: `unverified = !reasserting && known.unverified` -> `base = None`; TS twin in the publish loop (`current.unverified`), 12 adoption sites flagged (materialise 6, operations 1, adopt 2, replica 3), `plain(known)` in the materialise verification (59) so the flag cannot leak through a spread. Tests (engine): `a_verified_row_publishes_its_base_and_an_unverified_row_publishes_none` (reads the origin segments: bases [none, sha(one)], injected unverified row publishes none and is verified after the publish) and `every_adoption_path_leaves_an_unverified_row_until_the_disk_matched_it` (adopt_worktree, keep_local/install_merged; weak: the sets gate, stage emit/settle, jump and seed paths still need a scenario each in wave B; compile forces every site to state the flag).
- `T/wrv-drafts/apply-ring-vouching-delete.py` (part 2, right after green): removes `RingState.vouched`, the vouching in `learn_heads`, the ring-memo 4th column, TS `PathRingV1.vouched`, `vouchHead` and its call.
- Wave B order for my turn: absorb-mark; ring-base-head; register-flag; engine + tiers + state suites (Rust and TS, Python oracle); vouching-delete; follow-share last.
- Known gap: rows that existed before the flag (old checkpoints) read as verified; they publish their base as before (greenfield, no migration).

## Round 10 addendum 4 (WRV): old rows read unverified, exact per-path flag tests (drafts only, UNCOMPILED)

Done (draft `wrv-drafts/apply-register-flag.py`, dry run clean; nothing applied to the live tree):
- Polarity inverted: the persisted bit means VERIFIED. WAL flag bit 8 and table flag bit 32 (local table only). A row without the bit, written by an older writer or loaded from an older checkpoint, reads `unverified`. The state schema text (en/de) and the flags doc say so. In memory `unverified: true` / `unverified?: true` stays, so the publisher and the twins are unchanged.
- The checkpoint carries the flag: Rust and TS book table (`write`, `entry_at`/`entryAt`, `copy_row`/`copyRow`, shared adopt mask 48). Python oracle emits `unverified` for rows without the bit. The state fixture is patched so its old-format bytes are the old-row vector (70 rows marked).
- TS adoption sites are now flagged by one rule: every row literal with `mtimeMs:0` gets `unverified:true` (26 sites, incl. the own-tail replay, stage rows and the reassert row).
- Scenarios written, each asserting the exact flag (true after adoption, false after the scan or the publish matched):
  - Rust engine: base vs unverified publish; adopt_worktree (same bytes false, own-absent true, scan false); keep_local and install_merged (true, publish carries base None, false); sets gate (puts false, deletes true); stage emit and settle (true); jump (register unchanged) and cold seed (all false); save/restart keeps each flag and the scan verifies.
  - Codec tests for an old row without the bit: Rust and TS WAL, Rust and TS book table.
  - TS `🧪️tests/🔖️register-flag.ts` (draft `register-flag.test.ts.txt`): base, keep, change set puts/deletes, join adoption.
- Not done: no TS stage emit test (`indexHost` is not exported; I did not add an export for a test), no TS jump test (the TS jump only moves the stale-base window and writes no row). Nothing compiled or run.

Verified by: `python3 -I apply-register-flag.py --dry` only.

## Round 9 follow-up at flight 86 LANDED (05:11)

- `post-landing.py sync-on` ran: 1 promote line, 1 marker (darwin-aarch64 promoted flight86), expected daemonDigest 02afd3d6e072.
- Adoption at the first look (seconds after landing): none yet. Daemons still on ba8ec521db50 (m03 m06 m08 m12 m13 m14 m15 m17 m20 server) or 5b809c526004 (m02 m07 m10 m16 m18); m01 36498 s, m05 97924 s, m19 548346 s, m04 empty digest are silent or old. Expected: adoption follows the restart-replica FLY83 posts.
- m08 `sync-on`: gate answered ok, was off. The notice names peer g1-server, so the target label of the reply needs a check on the next round.
- Draining: m02 508k, m07 726k, m10 853k, m11 857k, m16 810k, m18 880k incoming (not applying); m06 58.8k, m08 20.3k, m20 282k; m13 0.
- Next: re-run step 2 after FLY83 posts the restarts and list non-adopters with reasons.

## Flight 86 adoption census (05:20)

Expected daemonDigest 02afd3d6e072. ADOPTED (10): m03 m12 m14 m15 m17 (sync True, incoming 0), m06 (incoming 58.5k, sync False), m08 (16.5k, sync False), m20 (280k, sync False), server (sync True).
NOT ADOPTED (10), reasons:
- m13 ba8ec521db50: not restarted by FLY83 (drained, sync False); needs restart-replica.
- m02 m07 m10 m16 m18 on 5b809c526004: old daemon, not applying (508k to 880k incoming); m16 newer-code is exhausted and resets on the next daemon boot; others need the operator/restart path (not in FLY83's list).
- m11 9f45a6f9e1b0: no live agent, 857k incoming.
- m01 (37k s), m05 (98k s), m19 (549k s): silent, operator (kickstart/power/roster).
- m04: no digest, 10 incoming, not in roster.
m08 sync-on: reached m08. The call is `mesh call g1-m08 sync-on`; the notice peer name g1-server is the gate relay label. Proof: `status` of g1-m08 returns its own replica pid 17514, load 5.1, uptime 2.59M s, while g1-server returns pid 853, load 50.9; m08 incoming fell 20320 to 16522 after the call. m08 sync is still False (draining).

## Gate companion folder on m13, m17, m07 (05:3x)

Findings:
- The folder's rows are NOT held, unapplied or missing: the four puts of `🕸️mesh/🛡️detach/🟨️.mjs` are plain journal puts of g1-server (last 5e6145b954e0 at hlc 1797305053), no ring hold, no set, no reassert; m13 and m17 attest `files == expected` with cursors past them. The missing piece is the INSTALLED copy: `<mesh dir>/🛡️detach/🟨️.mjs`, which only the boot entry's gate install writes (`refreshGateV1`/`putCompanionsV1`, my round 9 code). A boot entry or provisioner that predates the companion list wrote the new `mesh.mjs` and not the folder; ATM's note (one unmarked publish window, importer applied before its target) explains the window, not the missing install. The local mesh dir of the server machine has no such folder either; its `mesh.mjs` is the older gate.
- m17: its gate answers again (ping ok 05:29 and 05:30) after FLY83's restart; I ran `restart-replica` through the gate (pid 43989 -> 66662, verified by its own `status`: pid 66662, uptime 297804 s, digest 02afd3d6e072, attest age 33 s). Note: the gate notice says peer g1-server for every call; the pids prove the target.
- m13: still refuses (`Cannot find module './🛡️detach/🟨️.mjs'`). Its `activity.json` stopped at 05:12 with stage `pause`; its attestation is 23 min old; the dry-run `repo fleet collect g1-m13 --what=implementation` request (e14f572dc719) got no answer in 60 s, so its sidecar role does not answer either. I wrote the product's directed restart order (`healDirectV1`, mode restart, `supervisor-restart.json`, by heal-wrv, sequence 1797308929) for m13 and m07. After 6 minutes neither moved (m13 attest 1398 s, m07 1015 s).
- m07: not in the gate roster (no-roster-entry); same directed restart written; its attestation (daemon 5b809c526004) is stale too.

What the operator must do on m13 and m07 (the only remaining path; I do not touch remote machines beyond the gate, fleet run and collect):
1. `node "<fleet dir>/entry/boot.mjs" install` (the boot entry's `install` verb refreshes the gate with its companion folder), or, if the entry is older, copy `🧰️framework/.../🔁️replica/🧷️sidecars/🕸️mesh/🛡️detach/🟨️.mjs` from the worktree to `<fleet dir>/mesh/🛡️detach/🟨️.mjs`.
2. m13: the replica is paused (`resume` through the gate once it answers), then `restart-replica`.
3. m07: enrol in the gate roster (operator Step A), then the restart.

## Wave B step 1: absorb-mark applied (05:4x)
Done: `apply-absorb-mark.py` applied (only `⚙️engine/🌿️stage/🦀️.rs`). Verified by: `repo cargo --store=shared --configuration=prototype -- check -p semio-framework-replica-engine --tests` rc 0 (1m34s; 13 warnings in the existing scenarios test file, none from this change). Not done: no test run yet; ATM's drafts (apply-progress, apply-grouping) and the full engine suite follow on ATM's turn.

## WRV 09:28 ring-base-head, register-flag, vouching-delete
Done: ring hold only when put base is not the head; register row 'unverified' flag (persisted inverted as verified bit 8 WAL / 32 table); publisher claims no base only for unverified rows; RingState.vouched, sawHead, reassert and vouchHead removed (both twins).
Verified by: engine 166/0/11 whole suite, daemon 48/0 whole crate, tiers, state, book, persist, follow, TS suites (94, 8, 4, 430, 1, state 13, book 5).
Not done: follow-share plus bench (after MEM); operator steps for m13, m07, m01, m05, m19 unchanged.

## WRV 09:49 echo guard stamp rule
Done: EchoRecord.stampMs and the write stamp in echo_revert_verdict / echoRevertVerdictV1 (Rust + TS + schema + fixture + Python oracle); cross-machine revert tests in both twins.
Verified by: engine 167/0/11 (whole suite), tiers 29/0, tiers TS 432/0, oracle 0 mismatches, TS echo-revert 3/0.
Not done: daemon crate re-check (compile running), follow-share and bench.

## WRV 11:40 frozen old-boot machines (m02 m10 m16 m18 m07): cause and plan (read-only, from the store)
Evidence (store attest, retired.json, sealed daemon binary, compaction state, two reads 2 minutes apart):
1. Not disk, not sync off, not a poisoned event or parser reject: m02 m10 m16 m18 have no disk-short failure (only kind health), attest sync is true, replica-errors is empty, and m02/m16/m18 hold cursors at the head of 14 to 17 of 19 origins, so their ingest reads the same lines every other machine reads. Disk is the cause only for m07 (disk-short 174,963 times, 726k incoming, apply held by the room check).
2. All five run the SAME old native daemon: attest code 5b809c52 (sealed 2026-12-11 09:28 UTC, publish level 2), m03 runs 6d6d2c71 (level 3). I read the sealed binary (bootstrap/code/5b809c52.../files/bin/repo-darwin-aarch64, strings only, not run): it has NO daemon.retired / daemon.unretired / retired-unpublished / journal-gap / walk strings, so that daemon has no retired mode and no journal-gap jump. Git history agrees: the read path of that period treats a missing segment as a plain read-failed and continues (git show 0aa7575 engine 🦀️.rs line 391), the NotFound-to-jump rule (jump_wanted, note_journal_gap) exists only in the Dec 14 tree.
3. Retirement: m02 m10 m16 m18 m11 are retired by g1-server (lane SW, stale-base-write, 'paused until it runs the stale-base guard (publish level 2)'); they already report publishCode 2. m07 is not retired. Peers drop the retired origin's puts; the old daemon itself ignores retirement.
4. Journal gaps (computed against the store): the cursors of m10 (7 origins, server at segment 642 while the server keeps only 1465 to 1467), m02 and m18 (6 each), m07 (3) and m16 (2) sit in segments that were compacted away, with a later segment present. The old daemon can never move those cursors; m10 can never read 800 segments of server events by journal.
5. No apply progress at all: attest of two reads show identical incoming (m02 508664, m07 726113, m10 853450, m16 810467, m18 880286), identical files and cursors; latency.samples.apply is 0 and every tier passes is 0 since the process start (m07 included, so it is not the retirement). The last phase.json of the old TS daemon is from the handover to the native binary (2026-12-11 10:47) and the native daemon writes none.
NOT proven: the exact line where the old native apply loop stops (its findings are not in the attest). Candidates in order: apply-failed on every put (blob layout or missing blobs) with no progress; the read-failed loop of the gap origins starving the follow turn; the disk guard (m07 only). Needs the machine's own status, so I do not claim it.
Plan (smallest product side, apply after LANDED, nothing applied now):
A. Code, not data, is the blocker: every one of the five has to run the current sealed daemon (gap jump, follow share, level 3). The store already carries a directed restart for the daemon (restart.json with nonce, by g1-server; m10 got one on Dec 8 and moved to the next sealed digest afterwards) and heal-g1-m20 writes supervisor-restart.json which these machines obey (m10 pid 16270 at 11:23 CET, m02 at 11:02): the boot stage restarted but the daemon digest did not change, because supervisor-restart restarts the readiness stages, not the replica daemon. Fix: the heal path for a machine whose attest code differs from the sealed current digest and shows no progress writes restart.json (daemon directive) next to supervisor-restart.json, naming the sealed digest. One machine first (m16: 2 gaps), observe attest code, incoming and cursors for 10 minutes, then the other four.
B. After the restart the new daemon meets the gaps and jumps by snapshot (jump_wanted, seed 'jump'), then follow-share (flight 88) drains 500k to 880k paths with a 4 s slice instead of 0.5 s.
C. Retention rule against the repeat (product side, publisher): compaction must not remove a segment at or after the lowest cursor of any attested origin younger than 7 days; the five are already past it, so B is needed regardless.
D. FLY83 (not me): lift the retirement of m02 m10 m16 m18 m11 (the condition in their own record, publish level 2, is met by the attest); it also lets the new daemon publish again. Retirement does not block the old daemon's apply, so it is not the unblock.
E. m07 separately: disk (free space on that machine), then the same restart.
Verified by: store attest of 6 origins read twice, retired.json x7, segments inventory vs cursors script (inline, no file), sealed binary string counts, git history of the engine and daemon files (read only).
Not done: no change applied to any machine, tree or script.

## WRV 11:57 m16 restart test: NO MOVEMENT, and why
Done: wrote the daemon directive restart.json for g1-m16 at 11:46 CET in exactly the RestartDirective schema (version, originId, by wrv, nonce, wallMs, reason; the product writer writeRestartV1 of 🩺️attest is the same shape, my script wrv-scripts/restart-daemon.ts could not run because repo exec failed while the graph service started, so I wrote the file atomically by hand). Watched 11 minutes every 30 s (wrv-scripts/watch-origin.py): code 5b809c52, level 2, incoming 810467, files 207416, server cursor 1465, apply samples 0: unchanged at 11:57. m02, m10, m18 NOT touched (the test failed). m07 free-disk: not reachable (not in the gate roster), operator item.
Why (read from the sealed old binary and the current tree, nothing run):
1. restart.json is not read by the native daemon: read_restart in 🩺️attest/📮️record/🦀️.rs has no caller anywhere in the Rust tree; only the TypeScript replica polls it (readRestartV1). The native daemon restarts only when its attester ticks Restart (🩺️attester/🦀️.rs:218: it must see a newer digest in the fleet, admit it, pass the self-check, and wait out jitter and uptime). That adoption has produced no event on these machines since Dec 11 (refused.json ends Dec 11, no restart since).
2. The heal's supervisor-restart.json DOES stop and respawn the daemon (SIGTERM, drainMs), but the boot stage respawns it from the CODE OF THE WORKTREE (🛟️supervisor/🟦️.ts line 98). The worktrees of the frozen machines hold the old code, so they come back as 5b809c52. Only when the worktree code fails its self-check does the stage fall back to a green pinned store generation (codeSourcePlanV1, pinned first). That is why every directed restart so far (m02, m10, m13, m17) ended on the same digest.
3. The self-check of a new generation runs against the machine's own worktree (refused.json: Export named X not found in module under /Users/ueli/Documents/semio/...), so a frozen tree can never pass it for new code: apply is needed to get new code, new code is needed to apply.
Smallest product change (after LANDED, with FLY83): a directed restart with mode adopt-store: SupervisorDirective gets mode 'adopt-store'; the boot stage then skips the worktree code and takes codeSourcePlanV1 (pinned green store generation) for that respawn; healDirectV1 gains the same mode argument and the heal planner uses it for a machine whose attest code is not the pinned digest and which made no progress for 60 minutes. Then my gap jump, follow-share and the stale-base guard are on the machine and the worktree drains.
Interim, without a code change: none from the store. The mesh gate (restart-replica, free-disk) needs a roster entry that these machines do not have, so the operator step stays: node entry/boot.mjs install on each machine, or the lift to a boot with the mesh.

## WRV 12:00 old boots 16-25: levers, segment restore, never-again (read-only)
Method: boot sources read with git show (0aa7575 = bootVersion 20, 2dab52f = 12, HEAD 934560b = 40; the frozen machines left the fleet on Dec 11 around 10:47 CET, so their boot is between 16 and 20), the sealed native binary strings, the compaction crate, the store.
(a) What boots 16-25 honor (boot 20 source, entry 🟨️.mjs and supervisor):
 1. supervisor-restart.json (healDirectV1): SIGTERM the daemon, respawn it from the worktree code; refuses (dry-import) when the worktree code does not import. No mode field (rebaseline arrives later), no adopt-store.
 2. Fallback to store code: when the worktree code does not start, the entry takes the store generation with the most attesters (storeOffers over v1/bootstrap/code, refused list honored) or its own last-good; the native binary is fetched from the store only when native/repo is MISSING locally (gateNativeV1), never replaced while present.
 3. Not in boot 20: boot channel (event-pins), codeSourcePlanV1, mode rebaseline, gate companions refresh. restart.json (daemon directive) is read only by the TS daemon, not by native.
 4. The native daemon adopts new code only by its attester: it watches the code ON DISK (the worktree), sees a new digest, admits it, runs the self-check of that binary, waits jitter and uptime, then exits Restart. A frozen worktree never shows new code on disk, so the adoption never starts (correction to my earlier line 3: the native self-check runs the binary, not the worktree; the deadlock is the code on disk, not the self-check).
 Existing store lever that changes the code: none. Every directive ends at the old binary in native/repo plus the old worktree. The only lever that forces the store fallback is a worktree whose code does not start, which the store cannot cause.
(b) Restoring the compacted segments: not feasible. Compaction deletes them with fs::remove_file (🗜️compaction/🦀️.rs:219); the trash folder holds blobs only; no copy in the store (snapshots hold state, not events), no peer copy reachable (/Volumes/semio-peers holds groups g2 to g5, Spotlight finds no segment 642), and a restore would have to be the same bytes of events that were never copied. A placeholder file of the right length would only unblock cursors that sit exactly at the end of a removed segment (m02, m18, m07: server 1464 to 1465 and the like); it is not the original content, it does nothing for m10 (823 server segments), and it cannot explain the apply stall: m16 reads at the head of the server and still applies nothing. So the gaps explain why they cannot converge by journal, not why the queue of 500k to 880k paths does not drain.
(c) The minimum is one local command per machine: node <fleet dir>/entry/boot.mjs install (or the lift to a boot with the mesh). It installs boot 44, whose store boot channel (event-pins) and adopt-store restart then keep the machine steerable from the store; nothing after that needs a person.
Flight-88 design check, so it never repeats:
 1. Retention already exists (compaction plan_retirement) but its holders EXCLUDE: retired origins, origins silent longer than staleHours, sync off, and any origin that is far behind (catchUpEvents) and declares snapshot-resume. The five were dropped as retired and as behind-with-snapshot-resume: the old native daemon declares the capability and cannot do the jump. New rule: (i) a retired origin with a fresh attest holds (a retired checkout follows the fleet); (ii) the behind exemption needs a proven capability: a new capability name (journal-gap-jump) declared only by code that handles a missing cursor segment; old code with plain snapshot-resume keeps blocking until it is stale; (iii) staleHours of replica.compaction at 168 (7 days) as the only release; (iv) the holder that blocks is named in the compaction record so a person sees who pins how many segments.
 2. adopt-store mode in SupervisorDirective plus healDirectV1 mode, usable only by boots that know it (41+); older boots get the one local command.
 3. The follower side (my part): the gap handling (NotFound to jump, present in the tree) and follow-share.
Open and unproven: why the old native apply loop applies nothing on m16 (needs the machine's own findings); the attest of the old binary does not carry them. A status field with the top faults in the attest would answer this for every future machine (design item for flight 88).
Not done: nothing applied anywhere.

## WRV flight 88 drafts (nothing applied; apply only after FLIGHT 87 LANDED, follow-share first)

### Done
- `wrv-drafts/apply-flight88-retention.py` (anchors proven with `--dry`, 0 missing): a retired origin with a fresh attest holds the journal (`read_holders`/`readHoldersV1` no longer skip it; retired stays only for retired AND never attested); the far-behind exemption needs the declared capability `journal-gap-jump` (plain `snapshot-resume` keeps blocking); the new native attester declares both, the TS daemon keeps declaring only `snapshot-resume` (it does not jump a gap); `staleHours` 12 to 168 in the TS default, topology json, topology fixture and topology python oracle; `compaction.json` gets an optional `held` map `{origin: {holder, segment}}` (schema `Record`, TS type and writer in operations, Rust `held_of` plus closed-record check). Tests changed in both twins and the python oracle (`retire()` no longer skips retired origins): retired with fresh attest holds, retired and stale is ignored as stale, snapshot-resume alone holds, journal-gap-jump releases.
- `wrv-drafts/apply-flight88-adopt-store.py` (anchors proven): `mode: "adopt-store"` in the directive (schema enum plus en/de text, TS supervisor, Rust supervisor, entry `.mjs` verdict twin, fixture row), marker `.cache/f/boot/adopt-store.json` written with the receive-only marker, consumed by the next boot cycle which starts no worktree code (newer native binary adopted first, then the green store code); `bootVersionV1` 44 to 45 (the mode is honoured from the boot that carries this change; older boots refuse it as `shape` and keep running, so the heal planner must only use it for peers whose attested boot is new enough, otherwise the one local command below stays the lever). Healer: `healDirectModeV1(age, policy, behind)` returns `adopt-store` when the peer's attested digest differs from the pinned one and it made no progress for `adoptStoreAfterMilliseconds` (3600000); en/de notice `heal.direct-adopt-store`; test added.
- `wrv-drafts/apply-flight88-attest-faults.py` (anchors proven): attestation `faults` (at most 5 of kind, count, sinceMs, lastMs, en, de), Rust `Ports::faults`, daemon fleet `faults()` fed from `replica.faults.findings(5)` on the attest tick, TS option and writer, schema, Rust and TS tests.

### Verified by
- Only `--dry` anchor runs of the three scripts against the live tree (all anchors found exactly once). No cargo or bun run, because nothing is applied.

### Not done
- Not applied, not compiled. A TS/Rust test that writes a `compaction.json` with `held` end to end is not drafted yet; the plan-level holder asserts exist. The healer Rust crate has no direct-restart planner, so no Rust twin exists there. The TS daemon does not declare `journal-gap-jump` and cannot until it handles a missing cursor segment.

### Operator commands (machine, OS, exact command) for the final report
Fleet directory on macOS: `$HOME/Library/Application Support/semio/fleet`. Run in a local terminal of the machine, as the user that runs the fleet.

| Machine | OS | Command |
|---|---|---|
| g1-m02 | macOS | `node "$HOME/Library/Application Support/semio/fleet/entry/boot.mjs" install` |
| g1-m10 | macOS | `node "$HOME/Library/Application Support/semio/fleet/entry/boot.mjs" install` |
| g1-m16 | macOS | `node "$HOME/Library/Application Support/semio/fleet/entry/boot.mjs" install` |
| g1-m18 | macOS | same command; the machine is not on the network, power it on or bring it back first |
| g1-m07 | macOS | first free disk (it has 174,963 failed writes), then `node "$HOME/Library/Application Support/semio/fleet/entry/boot.mjs" install` |
| g1-m11 | macOS | `node "$HOME/Library/Application Support/semio/fleet/entry/boot.mjs" install` (sync is off and it runs 9f45a6f9, then switch sync on) |
| g1-m13 | macOS | `node "$HOME/Library/Application Support/semio/fleet/entry/boot.mjs" install` (sync off, gate install, resume, restart the replica) |
| g1-m01 | macOS | `launchctl kickstart -k gui/$(id -u)/tech.semio.fleet.mesh` |
| g1-m19 | macOS | power on, then the install command above |
| g1-m05 | Windows | `node "%LOCALAPPDATA%\semio\fleet\entry\boot.mjs" install` in a terminal of the user (check the fleet folder next to `mesh`; physical access) |

## WRV post-landing read-only findings (13:1x)
- Census command: `python3 wrv-scripts/census.py` (in this ticket folder, reads every `v1/origins/*/attest.json` and groups origins by daemon digest with publish level, attest age, files vs expected and incoming). The older all-origins table is `fleet-overview.py`.
- m14 (stale readiness beat): `ready.json` of m14 is fresh again (updatedMs 13:14). The lift interrupted the readiness supervisor (lastFailure stage workspace, exit 143 `interrupted`); a new supervisor started 13:10:56, adopted the running stage `workspace` ("already running; not restarted") and that stage still runs its repository command (peak 6 GB). The beat was stale only for the gap between the interrupt and the new supervisor. The only older wedge record (`ready-wedge.json`) is from 6 Dec. Nothing in product reach beyond the already shipped wedge guard.
- m17 (findings stall, journal): attest is on 9c215599, files 897002 = expected, incoming 0, converged 12:50. Its readiness supervisor waits at stage repo-mcp for free memory (`[capacity] waiting 66s for run: not enough free memory`; swap 10 GB used, compressed growth 1.9 GB/min). The stall finding is the memory wait, not the replica. `boot-fault.json` still says 4 x `exit 101` (source worktree, 08:11) and is never cleared after a later start, and it carries no output of the failed child, so it cannot say why. Product fix proposed: clear the record when a start passes its ready gate and add the last 20 lines of the child to the record (entry `recordBootFaultV1`); not applied yet.
- m08 (old code): attest is now on 9c215599 like m03 m12 m14 m15 m17 server, files 906228 = expected, incoming 0. Its stale pieces are `newer-code.json` (6 Dec, a self-check failure on a missing export, long fixed) and the readiness stage repo-mcp at 10 GB peak waiting on `door.capacity`. The lift verdict "code 58932700" of 13:10 was read before the restart took effect (the restart-replica returned before the new daemon attested).

## WRV memory wait of the readiness stage on m17 and m08 (13:2x, read-only, from `memory.json`, `ready.json` and `ready-log-repo-mcp.txt` in the store)
- Which threshold, which policy: the stage runs `repo run` and waits at the admission door for `need 2048 MB` (the `run` class, sized at 11% of its default from 15 earlier runs, the policy minimum). Spare is `available - 1024..1728 MB light lane (policy.json lightLane 2048 MB, unused part kept for small requests) - 1036..1228 MB charged for compressed and swapped memory - 3276 MB floor (policy.json memory floorBasisPoints 2000 = 20% of 16384 MB, min 1536, max 4096) - 374..388 MB reserved not resident`. File: `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔣️policy.json` lines 238-243.
- How much is free: m17 available 7154 MB (13:15), dropping to 3605 MB while its own work runs; spare -2859 MB at the worst line, +835 MB at the best, always short of 2048. m08 available 6890 MB, spare 493 MB, short by 1555 MB.
- What holds the memory: not stale grants. m17 has 4 grants (6580 MB) against 15 live subjects (7253 MB: 8 bun-eval 4042, a headless browser of `claude-layout-acceptance` 1679, vite 585, a stage 272); m08 has 3 grants (4207 MB) against 10 subjects (2893 MB). Counts and sizes agree, no grant without a live process. Outside the ledger: m17 `foreign` 9550 MB over 406 processes with `fseventsd` at 7492 MB (the warden's restart is refused, it is a system daemon) and swap 10.2 GB used; m08 `foreign` 6664 MB. Orphans (ppid 1): one `unit-cache fleet-upload` loop per machine, 52-66 MB, 16 h and 17 h old with 6500 s and 4600 s of cpu; small, but they have run since before the lift (an old loop that `end-orphans` does not count because its parent is init and its args differ from the consent child). Old daemon beside the new: not found (one boot.sh run per machine, 2.0-2.9 GB, the readiness stage itself). The image backing is not a holder here (disk: 27-38 GB free).
- Verdict: the waits are policy-correct and short (supervisor 4 min old, wait lines 62-124 s, they resume as running jobs end); the ledger is not stale, so no reclaim is due. For MEM: on a 16 GB host the policy holds back floor 3.3 GB plus lane 2 GB plus compressed charge 1.2 GB, i.e. about 6.5 GB of 16 GB before a 2 GB `run` is admitted, and the readiness stage queues behind `graph-service` (1.5 GB, a permanent service) and the agents' own bun-evals. Proposal for MEM: let the readiness stage's `run` use the `serving` class (it only plans a graph and starts stages) or lower the lane to 1024 MB on hosts of 16 GB, and let the warden ask the user's fseventsd problem to the operator (reboot or `sudo killall fseventsd`), the largest single holder on m17.

## WRV boot-fault fix (approved by COORD 13:2x)
- Done: `recordBootFaultV1` keeps the last 20 output lines (300 chars each) of the failed child as `tail` in `boot-fault.json`; the launcher collects the stderr tail of every child and attaches it (non-enumerable `tail`) to the outcome and the attempt record; new `clearBootFaultV1` removes the record when a start reaches its ready state (first beat in phase `run`). Files: `🔁️replica/🥾️entry/🟨️.mjs`, test `🥾️entry/🧪️tests/🐕️liveness.ts` (new test written first, red on the missing export, then green).
- Verified by: `repo test-file` liveness.ts: 14 pass, 0 fail.
- Not done: the boot fault has only one implementation (the entry program; the healer and command readers ignore unknown keys), so there is no second twin to change; the command and healer readers do not print `tail` yet.
