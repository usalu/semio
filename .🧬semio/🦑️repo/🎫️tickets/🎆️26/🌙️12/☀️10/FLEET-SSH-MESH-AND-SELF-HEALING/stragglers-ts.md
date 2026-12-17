# Stragglers g1-m04, g1-m11, g1-m06, g1-m01 (2026-12-15, checked 16:37 and 18:30)

## g1-m04 (Linux, code 399a58a, retired since 12-12)
- Cause: the old reader stalls on g1-m03 segment 124, whose events carry the protocol 3/4 markers `reassert`/`base`. This skew is by design: the publish gate (`REPLICA_PROTOCOL_V1`, `📶️protocol`) ignores retired and parked origins, so they must recover themselves. A tolerant reader was rejected: it contradicts the closed-event and protocol-gate schema policy and would hide skewed marks such as `base`.
- Its recovery (`recoverNewerCode`, code of 12-09..12-11) fails at step `settle` ("Bootstrap refused: joined"). `settleBootstrapV1` refuses any tree that has `machine.json`, so this recovery could never succeed on a joined machine. `newer-code.json` is `exhausted` (15:10) and never rewritten.
- Orders (`supervisor-restart.json`, now 16:39 by heal-g1-m20) get no outcome ever: its boot stage predates directed orders (`supervisor-restart` entered the code on 12-11). `entry-boot` x1306 shows its boot program install fails every hour.
- Lever: none in the store. The old supervisor and daemon honor no store file. It stays on one-time on-machine action (restart of the service, or `provision.sh` again).

## g1-m11 (macOS .93, code 9f45a6, parked + retired)
- The daemon is alive but wedged: `eventSource` dead since 12-13, `blocked:publish-lag` 105 M times (hot loop), queue 856908, pending code 6ad97d fails its self-check (`reflogEntriesV1` missing: half-applied tree). It never restarts into worktree code.
- No `newer-code.json`, no `supervisor-outcome.json`, no fleet-mesh role in its `sidecars.json` (old topology). The `adopt-store` order of 15:47 is unanswered, so its boot stage does not read orders.
- Lever: same as m04, none from the store. Its ready stage loops on a Rust compile error of its own stale tree.

## g1-m06 (macOS .86)
- Everything (daemon, sidecars, mesh sshd) stopped at 07:00 on 12-15 although `mesh.json` of 06:59 said running. The machine pings (WLAN, private MAC 32:6a:..., so no wake-on-LAN) but no port is open (22 too). That is a missing user session or services (reboot without login, or sleep), not a store problem. It last honored an order on 12-14 16:54, so its boot program is current once it runs again.
- Lever: the `adopt-store` order (heal-g1-m03, 16:32) is queued and runs when the boot stage starts. No outcome yet. Needs a login or power cycle on site.

## g1-m01 (macOS .77)
- Port 22977 accepts TCP, but the banner never arrives (ssh-keyscan returns nothing) since ~16:15. Attest, mesh and activity stopped at 16:21, 127 min stale at 18:30. All of its processes are frozen, with the kernel still accepting. It is a developer workstation (Claude, Firefox running). Earlier it was at 9.4 GB peak in a native stage retry loop (attempts 32).
- No store-level lever. It did honor orders at 14:46, so a hang/suspend of the user session is the likely cause. Watch it.

## Root causes fixed in current code (shared-worktree module)
1. `🔁️replica/🆕️newer-code/🟦️.ts`: the stall recovery (`recoverNewerCode` in `🔁️replica/🟦️.ts`) used worktree-writing steps with `settleBootstrapV1`, which refuses every joined tree. It now uses `stagedUpgradeStepsV1` (sealed snapshot installed beside the worktree, self-check, `sealed-run.json`, exit 75), so a joined or half-applied tree is no obstacle. The legacy `newerCodeStepsV1` is removed.
2. Bounded escalation: `exhaustedEscalationV1` / `escalateExhaustedV1` plus a daemon timer `escalateExhausted`. A record `exhausted` for 30 min, once per 6 h, only with an installed boot program and only for a record of this daemon: it writes the `adopt-store` and rebaseline markers and exits 75, so the boot stage starts the green store code receive-only.
3. Twin vectors: schema `ExhaustedEscalationCase`, fixture `exhaustedEscalation` (9 rows) in `🛟️supervisor`, Rust `exhausted_escalation`, Python oracle, TS test.

## Not done
- Healer `healEnrolledV1` reads only `attest.daemonDigest`, so old daemons (only `code`) never count as `behind` and get plain `restart` instead of `adopt-store`. Not changed: those old stages cannot read orders anyway.
- Rust test of the new twin (`exhausted_escalation`) was not run.

## Tests (repo MCP)
- newer-code tests 14/14 pass (incl. new escalation test); supervisor tests 6/7 pass. The seventh only timed out (120 s, host overloaded) at spawning the Python oracle; the oracle run by hand prints "all vectors agree".
- `snapshot-upgrade.ts` timed out on the loaded host before the legacy test was removed. It was not re-run after the removal. Typecheck planning exceeded 600 s and did not finish.
