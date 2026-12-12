# Lane IN2: repo-mcp:install

## Done
- Generation `80beca077db0` installed 05:56 (flight started 05:19, exit 0), signed `identifier "semio.repo"`; includes the TC2, RD serve, RC, CQ and capacity-contract inputs live at 05:19.
- Cache-partition error (`Closed repository cache partition declaration required`): the authored `policy.json` validates against the budget schema today (checked with `validateJsonSchemaSubset`, no errors); the error came from a mid-edit policy during the 01:30 run. It did not recur in four flights. No declaration change needed.
- Restart-on-edit root cause of the lost 20 min: the frozen release source was captured with the strict `observeStableTreeV1` (the whole 19.5 GB capture restarts when any file changes). `captureFrozenRepoReleaseSourceV1` (`💻️client/🔌️mcp/🔨️build/📦️release/checkout.ts`) now captures `churn:"tolerant"` (per-file stability, the cut is the listing) with an injectable capture port; test `📦️release/🧪️tests/churn-tolerant.test.ts` passes. Field result: capture 317-318 s with no restart, flight 05:19 compiled through.
- Failure causes met: (1) peer `-Z share-generics=yes` in `.cargo/config.toml` rejected by the compiler-flag admission ("Unowned Cargo compiler configuration flag"); the coordinator added it to `Protocol.unstable` in the admission schema. (2) restarts by peer edits during capture (above).
- Green receipt: `/Users/Shared/semio-store/v1/fleet/green/darwin-arm64/001796878642104-4cad9024e8661438.json` published 05:57 ("generation 80beca077db0 of darwin-arm64 published"). The install itself printed no publication line; I ran `publishGreenRepoReleaseV1` with the install script's own arguments (`🗑️generated/in2/pub.ts`), which published from the build's `green-contracts.json`. Why the in-install step stayed silent is not found (the installer that ran is the pre-install implementation; `mcp/📜️script.ts` does not pass `releaseName`, which the function's type requires).

## Not done / open
- The in-flight Rust compile of `semio-framework-repo-capacity-command` and `repo-mcp-front` compiled without needing my fixes (no error seen).
- "Internal error ... (reference ...)" carrying the offending flag in a typed en/de message: not done (the admission `Error("Unowned Cargo compiler configuration flag")` still has no flag text).
- A general rule "no restart of a long run after the build phase began" is not implemented beyond the tolerant capture; post-capture observation restarts (`runWithStaleReexecV1`, origin `edit`) remain bounded by the schema.
- Test run: only the new test and `checkout-snapshot/🧪️tests/churn-tolerant.test.ts` (3 pass); the strict-mode tests of `🟦️.ts` have 4 unrelated-to-this-change failures (socket copy / topology) that I saw only when I briefly flipped the default, reverted.


## Follow-up wave (12/10 06:00-08:15)
- Flights: 4 failed at staging ("Admitted artifact source identity or extent changed", signed copy touched during the 10 min source verification; transient, not reproduced), 5 landed 07:33 (generation 12799ea8166b), 6 failed on a reverted `module-hold` file in its cut, 7 landed 08:14 (generation 851ca826a743, cut bc2a9e805eac; GW3, SW quarantine verb, RA older-copy guard, PG syntax hold, SW level 2 as of the cut). Every flight captured in 318-721 s without a restart.
- Item 1 done: `UnownedCargoCompilerFlagErrorV1` (admission `🟦️.ts`): flag, owning schema file and path (`definitions.Protocol.const.codegen|unstable|values`), en+de texts in the admission schema, 3 corpus rows `flagRefusals` + test (3 pass). Re-added `share-generics=yes` to `Protocol.unstable` plus two corpus rows (it had been lost). There is no Rust twin of this admission (nothing to mirror).
- Item 2 done: the installer path (`installNativeRepoV1` -> `InstallScript`) never published; `PublishingInstallScript` only wrapped the `install` script route. `InstallScript.run` now calls `requireGreenPublicationV1` (green module) after activation: publishes or throws the reason (en / de); only `no host class` is exempt. Removed the dead `PublishingInstallScript` and the unused `releaseName` option. Test in `🟢️green/🧪️tests` (11 pass). Field proof: flights 5 and 7 print `[green] generation ... published` themselves.
- Item 3 done (release flight): `🔒️sealed` in the churn module (schema + `🟦️.ts`): `runSealedPhaseV1` wraps the release compile (edits that escape rerun the phase on the same sealed cut up to 8 times, announced en/de, drift reported once at the end), `enterSealedPhaseV1`/`sealedPhaseV1`, and `runWithStaleReexecV1` no longer restarts the command on an edit inside the sealed phase. 3 tests pass. Not covered: pre-capture restarts remain as designed; the 3 real-process tests in `🧷️format-stamps/🧪️tests/🔁️implementation-edit` fail with and without my change (verified by removing it).
- Writer that reverted files 06:08-06:27 and 07:33 (Cargo.toml, module-hold): not an install path. The 07:33 window also rewrote unrelated ticket files; the only live-tree write of the release flight is `publishRepoUiRustInputsV1` (declared UI Rust inputs). My own edits had to be re-applied three times; verify with grep before each flight.
- Graph service: old 69261 gone; a replacement stopping at 07:35, the next `repo` command starts the current one. g1-server's replica attests publish level 2 (code 1bbecce8e5eb, fresh), so no supervisor directive was needed; `repo fleet status` answers and shows workers publishing.
- Risk to decide: `repo fleet status` shows g1-m10 failing its install with `[green] generation not published: the build left no contract record of its source cut` (a worker running older build code with the new installer). Fail-loud is as requested; if workers loop on it, demote that one reason to a printed warning.

## Open risk resolved (12/10 08:20): who publishes a green generation
- Cause on m10: its install ran the new `InstallScript` over a binary it had not compiled (adopted from the fleet or built by older code); only a compile writes `green-contracts.json`, so the install found no record and, under the fail-loud rule, refused.
- Rule now (`🟢️green/🟦️.ts`, schema texts `alreadyPublished` and `unfleeted`, en+de): `publishGreenRepoReleaseV1` returns a typed outcome: `published` (this host built the binary for its class and put its receipt into the store), `adopted` (the store already holds a receipt of this very binary: another host built and published it, this host publishes nothing), `unfleeted` (machine without a fleet), `refused` (the build owes a receipt and cannot give it: no manifest, no contract record, schema refusal, store refusal). `requireGreenPublicationV1` throws only on `refused`; the old exemption by error text is gone. The adoption check runs before the contract record is demanded.
- Test: one test with two hosts on one store (builder publishes, adopter installs the same bytes and gets `adopted`, a different binary without a record is `refused`, German text checked); green suite 12 pass.
- Fleet: `repo fleet status` 08:21 no longer shows the `[green]` first error on g1-m10 (it works in repo-mcp, tree retired); m02, m06, m16, m17, m18 are at stage workspace (5/5), i.e. past repo-mcp. g1-m12 stays in repo-mcp on a peer compile error in `semio-framework-replica-daemon`, unrelated. The TS rule is carried by the next promotion; workers pick it up with the replicated tree.
- Graph service: after the install the host had NO service (status exit 1); `repo service host start` started pid 71391 (code 94e873407903, since 07:19:58, 1 workspace, ~1 GB), `status` answers. Not verified: a full `repo run` through it (all runs this hour were install flights).

## Flights 8-9, graph-service step, replica restart (12/10 09:50)
- Flight 8 (cut 7941fe1b8840) failed at compile: replica-engine imported tiers functions (minimum_publish_code, stale_base_is_stale, publish_gate_verdict, ...) missing from the tiers Rust file as captured; the file was rewritten 09:05:46 (and again 09:10:35). Cause of the rewrites unknown (SW told).
- Flight 9 (cut 78de07634b1a, 09:13-09:18, 257 s capture) landed generation e37b7310646d; green receipt published by the install; FC, RT, adopted/published outcomes, GW3, SW quarantine verb included.
- Graph service: `startGraphServiceAfterInstallV1` (installation/🟦️.ts, test installation/🧪️tests/graph-service.test.ts, 1 pass, written and run) runs `repo service host start` after green publication; failure is non-fatal and printed en+de. Flight 9 printed "The graph service of this host is running" and status answered (pid 22895).
- Replica restart: g1-server is this host. supervisor-restart.json is not honoured by the running boot.mjs (12/09 entry, no directive code); daemon 81882 got SIGTERM and the supervisor respawned pid 32709 from the worktree (run phase 09:44). publish-held rise and a fresh code snapshot not verified by me.
- Promotion at 09:47 for GW4/GW5 (TS-only).
- Flight 10 started 10:10 with SW gate/older-copy Rust, BS share-quiet, LR restores, RT NUL Rust.
- Flight 10 landed ec4c0fb8fa76 (cut 024ab091364a, 617 s capture); promotion for FM at 10:27.
- Flight 11 landed ca3ce1590179 (cut 8cc78459d3be); no-promotion window 11:06-11:51.
- Flight 12 landed 1a7838c568c8 (cut 44f3ffa40e9b, 339 s capture); promotion + 45-min window from 12:14.
- Flight 13 landed c3b49bff9c57 (cut f3f6e46428ff, 222 s capture, ~25 min compile); promotion + 45-min window from 13:28.
- Flight 14/15 landed 4cda01718eb4; replica restart via directive seq 2 restarted; graph service restarted; window from 15:14.
- 16:02 promotion check: sealed door lacks farm/👷️deriver/🟨️.mjs (spawned via new URL, not statically imported); GW11/GW13/GP are in it. Reported in coordination.md.
- 16:48 promotion with CB closure: sealed digest 26ac5932279f lists deriver, walk-farm child, project-farm watchdog.
- 17:09 CB2 check: already in sealed digest 5b371cc76116; graph service left running.
- 12/11 03:32: GP4 promotion check: already sealed (10c00ecb4bad); graph service stopped.
- 12/11 03:38: FV journal change verified in sealed copy; replica daemon restarted via directive seq 4 (restarted, daemon in run phase); compaction past 41 unverified.
- 12/11 03:42: GP5 promoted (row 337), sealed==live by content; graph service stopped.
- 12/11 03:47: SW release verified; daemon restarted via directive seq 5; release queue drained (1337 released rows), no new faults.
- 12/11 05:47: INSTALL LANDED 522d61eba0fd after 5 peer-edit compile fixes; reinstall quiet wait 20/5/30 s; GP6/GP7 promoted; GP8 promotion blocked by import-scan false positives (posted).
- 12/11 06:42: flight 27 landed 581bc17b2728; native quarantine --release not visible in --help.
- 12/11 07:18: flight 28 landed fa8373cfa9ad, --release present; directed restart seq 8 stopped the daemon but the boot loop cannot start it (consent); daemon down, reported.
- 12/11 08:03: flight 29 landed 4e2fcb6e7cdb; directed restart seq 10 restarted, daemon back.
- IN2 flight 30-32 (12/11 09:59): landed c55bb2946818 then f8b89ec0b6f3, restart seq 12 ok (pid 63443).
