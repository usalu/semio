# Worker faults, round 10 (2026-12-20 01:00 CET, coordinator generation 1ae43ede)

Details: `worker-faults-round10-3-adoption.md` (m20, m21) and `worker-faults-round10-4-m22.md` (m22).

## 1. g1-m16 (and g1-m15-105): the worker status service "did not answer"
- Evidence: the failed attempt (23:20 to 23:31Z) reports `launchd state=running pid=16936 runs=1`, socket `ECONNREFUSED`, agent log empty. The service writes nothing to its log while healthy, so the empty log says nothing; the process table does: `memory.json` of m16 lists the new service (`bun ./script.ts serve --client .../SemioWorkerStatus`, kind `script`) at 3 MB and 0.05 s CPU after 258 s. It had not started: `repo` admits every script against the host memory, and the service sat in the admission queue of the readiness stage that installed it. m20 shows the same queue from the other side (round-10 item 3: `behind bun ./script.ts serve` for `repo-mcp`). The next attempt on m16 passed (stage now `repo-mcp`), so the wait was a long admission, not a broken service. m03/m07/m15 (old logs without diagnostics) are the same family.
- Not a wrong socket, port or stale label: the socket path is the one the service creates after its start, the label is the same on every attempt.
- Root fix: `👷️worker-status/🧬️service.json#/$defs/admission` declares `SEMIO_HOST_CAPACITY=off` (the documented bypass of the capacity gate) for the service. The macOS agent and the Linux unit render it (`🍎️macos/🟦️.ts`, `🐧️linux/🟦️.ts`, `workerStatusAdmissionV1` in `🟨️status.mjs`), the service starts at once; it has its own budget (768 MB, recycles with exit 75) and is a relaunchable service of the warden. A changed definition makes `install` replace the old pair, so every worker takes it at its next worker-status stage.
- Tests: `🧪️lifecycle.test.ts` 9 pass, `🧪️linux-lifecycle.test.ts` 3 pass, `🧪️windows-lifecycle.test.ts` 2 pass (definitions contain the switch).
- Blocker g1-m15-105 resolved. Nothing proven on a worker yet (needs the next promotion).

## 2. g1-m01 and g1-m04: "the readiness loop is not running"
- The healer sidecars run the round-8 code: audit rows `restart-ready` (g1-m10 on m04, 3 attempts, then `restart-ineffective` by g1-m20), `operator` rows (silent peers by m01, m20; `recovery-failed` for m18 by m07), loop memory records for m04, m05, m08, m18, m19, g1-server. No adoption defect.
- m01: loop memory `roles-off` written at 00:41 by g1-m02 (restart started no readiness role, SEMIO_READY, SEMIO_GRAPH_SERVER, SEMIO_OWNER_POOL are off in its service environment, g1-server-1071). Operator only, reported once, repeated after 24 h.
- m04 (Steam Deck, Linux): every `restart-ready` answered `restarted:false, reason:no-agent`, because its build-agent never runs. `sidecars.json` shows role `build-agent` `waiting`, no record; `status` shows `facts.sync.enabled: false` for 10.4 h. The build agent is declared `onRetired: execute-only`, which starts only while the replica follows; a paused synchronisation counts as `held` and starts nothing, and the replica tree is frozen (daemon digest `aac94108`, missing modules). No restart can fix that.
- Fix: new loop states `sync-paused` (live replica, synchronisation off for at least 2 h, `syncPausedMilliseconds`) and `sync-ineffective`; action `sync-on` (gate verb `sync-on`, removes the pause switch) with the same bounds (3 per 6 h, 30 min apart, audited), then an operator row naming `repo fleet mesh call <peer> status` (facts.sync). Schema `🔁️loop/🧬️schema/🔣️.json` (Policy, State, Action, EN/DE messages), `🟨️.mjs`, `🟨️.d.mts`, Rust twin `🦀️.rs`, oracle `🧪️tests/🐍️.py`, 7 new fixture cases (41 total), healer schema Action `sync-on`, round verb map.
- Tests: loop `🧪️tests/🟦️.ts` 12 pass (new full round: switch-on, cool-down, three attempts, operator), `🚑️healer/🧪️tests/🟦️.ts` 30 pass, Python oracle exit 0. The Rust twin is edited like the others but not compiled (cargo lane belongs to others).
- Not done: `why-not-ready` still prints the generic "readiness loop is not running" for m01 and m04 instead of the memory state (roles-off, sync-paused); it does not read `heal/loop/<peer>.json`.
- Note: someone paused m04 on purpose or by a relocation; if that was intended the healer will switch it on again within 2 h of the pause, bounded to 3 times.

## 3. g1-m20 and g1-m21
See `worker-faults-round10-3-adoption.md`. m20 adopts green (1ae43ede); its repo-mcp stage was starved by its 8 h old 3340 MB worker status service: the warden now ends such a service at level calm from 2048 MB (relaunchable-services schema, TS rule, oracle, cases; 12 and 2 tests pass). m21 has no installed repo (no `generation`), the round-8 remount path is still refused; progress line and typed refusal `existing-native-image-remounted-detached` added so the next attempt names the cause (4 pass). g1-m21-6 and g1-m21-60 stay open.

## 4. g1-m22
See `worker-faults-round10-4-m22.md`: host and gate alive (uptime 7.2 h), replica daemon dead since 20:24Z (exit 75), boot start silent 90 s per try, probably a macOS Files and Folders consent prompt on the console; operator only, nothing restarted.

## Open
- Verify items 1 to 3 on the workers after the next promotion (m16 `worker-status`, m20 `repo-mcp`, m21 remount text).
- `why-not-ready` reading the loop memory; Rust twin compile.
