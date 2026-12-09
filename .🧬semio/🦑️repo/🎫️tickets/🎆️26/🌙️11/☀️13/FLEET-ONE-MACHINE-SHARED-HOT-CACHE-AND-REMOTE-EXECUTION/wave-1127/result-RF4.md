requeued CL1b and S2b (12/07 ~21:55), both at queue positions 11 and 12 (after the first 10 ids), precheck OK for both.

## Why B203319 refused them
The land json shares one gate list over the whole batch of 6; the blame names files, not stages.

### CL1b (invocation harness + closures test)
- Blamed: isolation test "isolated escaped concurrent edit publishes its primary before the restart exit" failing under batch load with `ResourceLoanDeadlineExhausted` (the new test used `scope: body`, so its loan was only the 2 s body and the cold child boot under load 35 spent it) plus "(unnamed)" after-hook.
- Reproduced alone (`repo stage test`): isolation file 5 pass 1 fail; the only fail is "prepared isolated observation never widens its authored body timeout", which fails identically on a live control stage (live control: 4 pass 1 fail). So the new test is green; it was a load-timing flake.
- Hardened: the new test now runs before the 5 s test and declares `scope: file, maximumElapsedMilliseconds 20000` like its siblings (loan is the file window, not 2 s).
- Closures test file on the stage: 26 pass 1 fail (reachability oracle, same as live red; the batch already classified it live-red). One earlier full run also failed `hardlink` under load (9 s, "Exact created Native physical identity required"); the rerun passed it, so it was load, not the stage. The live control closures run was SIGKILLed by the host (memory), inconclusive but the reachability fail shows before the kill.
- Neighbours selected by the harness change: literal-deadlines (436-line diff) and capped-files (German text) fail identically on the live control.
- `repo stage typecheck`: 7 errors, all the live-red commit-guard and cargo tests files (as in the batch's live-red list), 0 in staged files.
- Stage: file `isolation/🧪️tests/🟦️.ts` edited in place; bases still equal live.

### S2b (portable build-script run entries)
- Blamed: unit-cache `🧪️tests/🟦️.ts` "not verified" (declared need `cargo-orchestration-headroom`: 1536 MB above a 4096 MB floor of free memory, unmet on this loaded host) and `🧳️portable` "two machines compile one unit under the determinism contract", red on live too (named identically; result-S2 documents it fails with and without the stage).
- Live moved under the stage: `💾️store/🟦️.ts` gained `attempt?` fields (3-way merged clean), and the six new test files (frame-root x3, store roots x3) already landed live with S1c, so they were dropped from the stage (stage now 9 files, store base re-pinned to the live hash).
- Proof: `repo stage typecheck` passed (50 files, 0 caused); `repo stage test` default set: buildscript roots 8 pass, fleet-run 2 pass, 20 pass, portable 42 pass 1 fail (the live-red above); the unit-cache file is not verified on this host (memory); a rerun alone was still "no machine has condition cargo-orchestration-headroom". This is a machine property, not the stage; it will verify on a worker with free memory, and the land gate records it as not verified on a loaded machine (same refusal can recur if the batch runs under memory pressure; then land it solo when free memory is above 5.6 GB).
