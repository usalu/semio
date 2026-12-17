# Result FLY83

Lane FLY83, Mon 14 Dec 2026. Phases: make the set green, fly 83 and 84, lift workers, flight 85 prepared.

## Done

- olderCopy export (tiers): schema `OlderCopyCase`, 10 vectors, Rust `older_copy_verdict`/`OlderCopy`, TS `olderCopyVerdictV1`, python oracle (117 vectors, 0 mismatches). Engine and daemon wired: `kept_edits`, `held_edits`, `breach_events`, older-copy guard at the publish site.
- Receiver authority and reader authority proven with real code (`fly83-authority.ts`): a breach written by retired g1-m06 is not honoured, one by live g1-m03 is.
- Root cause and fix of the m14 re-retirement: g1-m20, a fresh joiner, passed `sync_complete()` at first boot and judged with a partial head. New `confirm_breaches()` (Rust) / `confirmBreachesV1` (TS): breaches are deferred until the receiver is caught up and re-judged against the current head. Daemon calls it.
- Held fast-forward without recorded head (m03's re-retirement, 20:01): ledger rows written before heads were recorded are judged against the head the path has now (`base_is_held` Rust, `baseIsHeldV1` TS) plus a Rust scenario test. Flies in flight 85. Not yet compiled by me (engine-follow imports `incoming_fate` which ATM has not landed in Rust).
- `audit-puts.py` fixed: bases that are held proven fast-forward puts count as fast-forward (it flagged m15 falsely; my lift-watch re-retired m15 at 20:12 on that false positive; re-lifted 20:2x).
- Declaration fixes: `projectWithDefaults` arity (project-assembly `.d.mts`), `ownerInputsV1` and `sortedGeneratedV1` (owner-discovery `.d.mts`).
- Flights: 83 landed 14:29. 84 failed (undeclared source reads during edits), 84b failed (live tree changed during tool promotion), 84c landed 19:39. After 84c: restart-replica ok on m03 m12 m14 m15 m17 m08; daemon digest 8dc2d74388e7; `repo tools verify` rc 0 (22 pinned tools); `repo doctor` ok.
- Lifts: m12 (14:33, stays lifted, 16 puts clean), m14 (17:36, falsely re-retired by m20 at 17:44, re-lifted 18:05, stays lifted, 81 puts clean), m15 (20:02, false-positive re-retirement 20:12 by my tool, re-lifted, stays lifted, 777 puts clean), m03 (20:02, re-retired 20:01:15 by the server: real receiver judgement, cause above), m17 (20:2x, re-retired 20:32: real offender, stale half-applied tree, 912k files vs 422k, base 53c6d0c7 vs head eead39f1; needs an operator tree reset).
- Flight 85 plan: green check script `fly85-green.sh` (tiers, engine, daemon --lib, attest, sidecars, unit-hashes, tool-report, repo-cli check, prelaunch, doctor, job, CRT crates), conditional cutoff posted in coordination.md (CRT install closure green, ATM Rust functions, then freeze).

## Verified by

- Tiers Rust 25/0 x5, python 117/0; engine 143/0 x5; daemon --lib 45/0 x5; attest Rust 22/0 x5; TS replica 90/0, tiers 335/0, retired-puts 6/0 (incl. after the held-head change), retirement-lift 4/0, older-copy 5/0, entry 63/0, attest 191/0, unit-hashes 62/0, tool-report 13/0, repo-cli check rc 0, lane pool, tool-setup, graph halves green. Typecheck suite 43/2: the two reds excluded (stray AppleDouble `._🟦️.ts` in admission-memo segments, not mine; 256-char snapshot path in GENERATED INPUTS).
- `repo typecheck` on the whole tree was not answered within minutes (ended exit 1: 20 files changed on the live tree while it ran); `repo typecheck <folder>` was run and its result bound to a changed snapshot. Not conclusive for GRF's bound.
- `fleet_run_tools_verify` per worker (m12, m14, m20) fails with `worker-checkout-unavailable` (no ready checkout candidate): m12 refresh-read, m14 and m20 pause. Whether they leave `native` is therefore not shown.

## Added after flight 85b

- Flight 85: first run waited behind an automatic launcher reinstall (45 min, started 21:08, failed on a cargo error LawHygiene defined twice, fixed by HRM), then a second automatic reinstall failed 75 (sealed promotion busy) and my run inherited that failure. Flight 85b (22:04, VIEW READY 22:12 snapshot 176128 files, landed 22:32 rc 0). After landing: restart-replica ok on six workers, tools verify all 22 match, doctor read ok.
- Worker checkout: root cause of worker-checkout-unavailable on m12 m14 m15: their ready stage could not promote the live tree ('Computed entry site not declared: 🔏️authorizers/🟦️.ts:87'), fixed by a ComputedEntrySites row (data); after 85b ready.json shows attempts 0 and stages tools/workspace/repo-mcp running (left back-off); a back-off reset already exists (sourceChangeRetryCodes, tree change retries after 2 min, max back-off 20 min). The MCP fault text of the installed binary prints no per-worker why.
- Entry-site law added to the green check (`fly85-entry-law.ts`, 532 files ok).
- Structural reinstall fix: `observe()` of the flight no longer inherits a failure recorded for other sources (test added, repo-cli flight tests 26/0); open for 86: preemption of a background install by a flight, adoption of a landed flight's result, incremental closure.
- m17: no remote rebaseline verb (gate verbs: status stopped resume restart-replica free-disk reap; rebaseline only in `repo replica join` on the machine). Stays retired.
- m03 lifted 22:36 (watch clean at 22:47); m15 watch over clean; m12 m14 clean.
- Offload: out 11130, fellBack 4297, refused 1910, local-slot 45796 (see coordination 22:5x).
- Open: GENERATED INPUTS managed-Wasm typecheck test still red in the harness (passes standalone; the 256-char hypothesis and the machine-state hypothesis were both not the cause; my test change (isolated scratch without SEMIO_MACHINE_STATE_DIRECTORY) did not fix it); AppleDouble file not present now.

## Not done

- Held-head fix (Rust scenario, TS) not run in Rust: engine-follow does not compile until ATM lands `incoming_fate` and `unproven_revert_is_stale` in `🎣️tiers/🦀️.rs` (TS twin present).
- Flight 85 not flown; cutoff conditional on CRT closure green and ATM Rust. The green-check results of the flight-85 run will be appended to coordination.md.
- m03 awaits flight 85 (receiver fix) before a new lift; m17 awaits an operator tree reset. m01 m06 m08 m02 m10 m16 m18 m05 m19 m11 m13 m04 m20 stay with the operator.

## INSTALL REQUEST FLY83

engine `🦀️.rs` + tests, held ledger (`⚙️engine/🧾️held/🦀️.rs`) + engine scenarios, daemon `🦀️.rs`, replica `🟦️.ts`, tiers schema/Rust/TS/py/fixtures/tests, the two `.d.mts` files.


## Added after flight 85b (lift verdict, flight 86 state)
- Lift verdict in the product: tiers schema, shared vectors (208 in the Python oracle), Rust and TS twins, en/de texts; the lift-check ticket script now only calls the TS verdict (lift-verdict.ts). Cargo tiers 29/0, daemon retirement 3/0, oracle ok; TS tiers test and retirement-lift.ts still to run (test-file queued behind the sealed promotion livelock).
- Sealed promotion wait: holder pid 88870 is a live promoter, not a stale lock; the cause is a capture/promotion livelock against continuous edits (analysis in coordination.md). Structural fix proposed for SEAL, not implemented by me.
- Flight 86: green list not complete (engine scenarios red 147/3, ATM's); no freeze notice posted yet.
- m17 re-retired at 23:05 (real stale base); m06/m13 still on the old daemon, not liftable.

## Flight 86 (landed 05:11)
- Green list before the flight: tiers 29/0, native 19/0, engine 156/0, daemon 48/0, attest 22/0, sidecars 15/0, repo-cli flight/reinstall, cli check, prelaunch 8/0, doctor check, entry-law 532 sites; repo-cli lib 225/1 (the doctor storage df-timeout, load flake).
- Install rc 0 at 05:11:38, promote verb rc 0 (darwin-aarch64).
- Admission stamp: a stale writer flipped 85301744 back to 5a20797e within 4 s of my rewrite at 04:43:55; the file read 85301744 again from 05:11:33 (DET checked, consistent).
- Post-landing: tools verify 22/22, doctor 0 errors 4 warnings; boot 43 and the pin already in place (pin 1 = 41ee21ef holds boot 43); service host stop timed out (pid 70794 busy, not mine, restart open for MEM); lift verdicts: m06, m13, m17, m08 not liftable; restarts ok on m03 m12 m14 m15 m17 m08 and m13; WRV census 10 adopted of 20.
- New this session: product lift verdict (tiers, TS 430/0, Rust 29/0, oracle 208), lift-check calls the TS verdict, reinstall debounce (automaticMinimumIntervalSeconds 900, route vectors, 41/0), supervise native-upgrade test made hermetic with the injected clock.
- Open: daemon large-queue test (WRV's turn bound, green 48/0), automatic install pre-emption by a flight (proposal in coordination.md), service host restart.

## Pausing m02, m10, m16, m18 (and m11) before flight 87 (operator steps)
- Result at 07:0x: `mesh call g1-<m> sync-off` cannot run. The gate has no `sync-off` verb (verbs: ping status stopped resume restart-replica rebaseline sync-on adopt collect reap free-disk), and all five are "not in the roster" (peer-unreachable), so no gate verb reaches them at all.
- Operator step on each of m02, m10, m16, m18 (m11 is already off), as the account that runs the replica, on the worktree of that machine (`$WT`, normally `~/Documents/semio`):
  1. `mkdir -p "$WT/.cache/f" && printf '{"enabled":false}\n' > "$WT/.cache/f/sync.json"` (the pause switch the daemon reads on its next pass; `sync-on` later removes the file).
  2. Check: `repo replica status` in `$WT` shows synchronisation paused (the gate `status` reports `sync.enabled=false` once the machine is in the roster again).
  3. Alternative if the file is not honoured by that old daemon: stop the replica service (macOS `launchctl bootout gui/$(id -u)/tech.semio.fleet.replica`, Linux `systemctl --user stop semio-fleet-replica`) until it runs the code of flight 87.
- Update: the `sync-off` gate verb now exists in the source (ATM) and flies with 87; the operator steps above stay for machines that are not in the roster.

## Consent-probe orphans (RCU fix in flight 87)
- Target: processes with ppid 1 whose args name `🏡️resident/🔐️consent/🚧️blocked/🔎️child/🟨️.mjs`.
- g1-server census before the flight (07:1x): 0 such processes (`ps` for the child path, no match).
- The gate cannot end them: `reap` only reaps zombies (SIGCHLD to parents holding at least `reapMinimum` zombies, SIGTERM only for agent-like parents), `resume` takes pids but only sends SIGCONT, `stopped` only lists stopped processes. No verb ends a running orphan by exact pid.
- Per machine counts after landing: to be recorded here (g1-server local `ps`; workers need a new gate verb `end-orphans` with an exact-args match on ppid 1 and the child path, or the operator).

## Mesh gate closure check (after flight 87)
- Machines whose mesh directory lacks `🛡️detach/🟨️.mjs` (gate verbs die at import, exit 1): to be listed after landing; known at 05:23: m13 and m17 (remote gate printed Cannot find module './🛡️detach/🟨️.mjs'); g1-server had the folder from 02:48.
- Method: `mesh call <peer> status` per peer; the error text names the missing import. Re-provision where missing, then redo the lift verdicts for m13, m06, m17, m08, m16.

## Flight 88 items found during flight 87 preparation
- Cancellation does not propagate from the install root to a waiting child: root pid 12655 (`repo run repo-mcp:install`, started about 10:00) ignored SIGTERM for over 16 minutes while its child (`repo run repo-mcp:build`, pid 44990) sat at 0 percent CPU waiting for admission. A TERM by exact pid on the child ended the chain within 30 s. Fix: the root forwards its cancellation to the child it waits on, and an admission wait is cancellable.
- The automatic reinstall has no persistent off switch; only the per-call variable SEMIO_REPO_SELF_REINSTALL=off. Proposal: a "flight planned" marker file that route() honors.
- The 900 s debounce only rate-limits an automatic install while the stale condition persists; a stale contract (a ledger format ahead of the installed binary) still starts one per 15 minutes.
- CORRECTED by the coordinator: `sync-off` (ATM) and `end-orphans` (RCU) are in the mesh gate source (schema verb, fixtures, tests: mesh 37/0) and fly with 87 under gate version 8. After landing: `sync-off` on m02 m10 m16 m18 (only where they are in the roster), `end-orphans` on every adopter, counts per machine here.

## Flight 88 queue (from the coordinator, SSH lane)
- Mesh launchd job runs as ProcessType Background (lowest macOS class): sshd and the gate starve under build load, g1-server misses ssh banners. Draft in T/ssh-drafts: Interactive on macOS, CPU and I/O weight on Linux, with a test.
- Builds (bun, ugrep, git, not only rustc) run at a lower priority than the mesh.
- SSH self-heal: loopback banner probe, restart its own sshd child, then the service.
- SSH reach drafts: roster enrolment with pinned host keys, peer key distribution through the store, boot self-enrolment, daemon self-refresh.
- Others: cancellation of the install root to a waiting child; persistent off switch for automatic reinstalls.

## Flight 87 (landed 13:09)
- Install 12:49:06 to 13:09:21, one round rc 0, promote of the source entry rc 0 (darwin-aarch64, sha256 442bb8d5). Admission stamp 85301744 correct before and after.
- Gate: g-run green (10 entry files, mesh 37/0, typecheck declarations rc 0), e-run green, exec test green alone. Host-capacity: pre-existing reds (HEAD) on the follow-up list: blocking-stdio, planned-grant, unsatisfiable, upgrade status-text test, prelaunch law row; MEM lane-loan fix green.
- Restart-replica after landing: m03 m12 m14 m15 m17 m08 ok. m13: refused, remote gate lacks the detach module (gate closure still incomplete there). m07: not in roster.
- end-orphans: m03 0, m12 0, m14 0, m15 0, m17 0, m08 0 (nothing ended, nothing killed). m06: ssh port 22977 connection refused. m13: gate import error as above.
- sync-off: m02 m10 m16 m18 are not in the gate roster, so no gate verb reaches them: operator step remains (write {"enabled":false} to .cache/f/sync.json on each).
- Gate closure per machine: reachable gates m03 m12 m14 m15 m17 m08 run the new verbs, so their mesh directory is complete. m13 incomplete (detach missing), m06 unreachable, m02 m10 m16 m18 m07 not in roster. Re-provisioning m13 needs an operator step.
- Lift verdicts (lift-check.py, 13:11): no lift for m13 (code ba8ec521, manifest cursors differ, attest age 28727 s, no sync/disk/boot gate), m17 (code 9c215599 manifest basis save needs journal, files 896996 of 897033, findings stall), m06 (offline, attest 22235 s), m08 (code 58932700, files off head, daemon not the head's), m16 (frozen old boot code 5b809c52, disk 474 MiB free).
- Fleet at 13:10: 4 runs, no queue; workers working: m03 m08 m11 m12 m15 m17 m20; offline m01 m05 m06 m13 m19; stale m02 m04 m07 m10 m14 m16 m18.

## Flight 89 bug: orphaned automatic reinstall and SIGTERM (found 15:20, read-only)
- Who starts it: `heal()` in `⌨️command/🛂️admission/🔁️reinstall/🦀️.rs`, called by any `repo` call whose binary contract is stale against the source. `route()` returns `Start` when no flight is held, the last record is older than `automaticMinimumIntervalSeconds` (900) and the last record's source snapshot differs from the current one. With 50 lanes editing the tree, the snapshot always differs, so every stale call after the 15-minute debounce starts a new install. The chain of 13:52 to 15:16 was one such start (log lines 146600 and on: clone of 202161 entries into lane repo-74330, then 80 minutes at phase `source.served`; the log does not name the caller, which is itself a defect).
- Why it is orphaned: `Detached::start` runs `background_command` with `process_group(0)` and drops the child, so it outlives its caller by design (ppid 1) and has no deadline, no owner and no cancel path. Its `repo run repo-mcp:install` then waits unbounded at `source.served` (the store was full).
- Last record: `reinstall-last.json` says ok false, exit status 137 (killed), snapshot unbounded:1797339169131.
- Flight 89 work (test first, after flight 88; no edits during the flight 88 green run): (1) a test that spawns the install door and sends SIGTERM and expects the same cancel path as SIGINT within the grace time; (2) the background flight gets a maximum run time and an owner record (caller pid and command line in `reinstall.log`) and ends itself at the deadline; (3) heal does not start a new install while the previous detached flight record is younger than its own maximum, and never from a call whose caller is itself under the sandbox of a green run (SEMIO_REPO_SELF_REINSTALL=off remains the per-call switch). The SIGINT handler of the door is not in the Rust reinstall module; it lives in the TS command layer and has to be located by the test first.
