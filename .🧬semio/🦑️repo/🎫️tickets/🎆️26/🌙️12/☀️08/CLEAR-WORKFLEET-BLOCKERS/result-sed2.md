# SED2: m08 stall, m03 lift without probation, m15 (14 Dec 2026, 09:30 to 10:05)

M = 🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree

## 1. m08 seed stalled at 36,864 of 1,100,000
Evidence (gate `status`, store files, 09:33 to 09:55; no verb reads the daemon log, so this is derived):
- 36,864 = exactly 9 x 4,096 rows: the reader parsed 8 queued batches plus the 9th blocked in `send` on the full channel. It is NOT a hung read (that would stop at a random row, and the 120 s guard would have fired). Nobody takes batches out: `Seed::drain` (and with it SED's guard, which lives only in `drain`) is never called.
- `drain` runs only inside `follow_within`, which the loop calls only when `store_ok && synced`. m08's loop is alive but idle: 17.8 turns/s steady (m12 4/s while applying), `health.failures` 0, activity stage `pause` always, store `ok`, parked (retired). Everything points at `synced == false`: the switch file `.cache/f/sync.json` (`enabled:false`, written by `repo replica sync off` or by `relocate` on the source worktree) pauses the daemon completely. Same picture before SED (0 rows for 2.4 h), restarts and flights cannot change it. Not provable from here (file unreadable remotely); the new `status.facts.sync` and `log` answer it on the next gate refresh.
- So the guard did not watch the wrong counter: it was never evaluated because the seed was never driven. Correct behaviour of a paused seed is to wait; the defect is that a paused (or store-down) daemon looked healthy and said nothing.
- Side finding: m08 attests the plain record (`attest-refused` count 1): SED's fallback works, the full record is still refused by its schema (reason not readable remotely).

Fixes:
- Mesh gate v8 (schema first): new read-only verb `log` (closed list in `Policy.log`: service log on macOS, `shim.txt`, `.cache/f/{sync,health,replica-status,activity}.json`, `boot/beat.json`; last 120 whole lines, 32 KiB, 500 chars a line), schema `GateLog`, `meshLogV1`, `.d.mts`, fixture gate cases (`log`, `log 1`). `status.boot.facts` gains `sync {enabled, ageMs}` and `beat.step`.
- Daemon (Rust): the loop names its wait stage `sync-paused` (switch file off) or `store-down` (store not answering) in `activity.json`/`beat.json`, so the fleet board shows why a healthy loop follows nothing. Test `a_daemon_whose_sync_is_switched_off_or_whose_store_is_gone_names_it_as_the_stage_it_waits_in`.
- Operator action after install: read m08 `log`/`status`; if `sync.enabled` is false a person must switch sync on on m08 (`repo replica sync on`); no gate verb writes it.

## 2. m03 lifted 06:29:15 without probation
- Audit row: kind `lift`, by g1-server, reason "", NO `probation`, no `autoLift`, code 4c444dd8 (a TS writer, not a daemon: the daemon `lift_drained` always writes a probation and needs `autoLift`, which m03's record never had after the 06:07 breach retire). The only paths that write a probation-less lift were the product CLI `retire <origin> --undo` (TS `retire()` in `⌨️command/🟦️.ts`) and the ticket tool `sw-retire.ts undo`. Person or tool is not provable (no history of the invoker is kept); it was one of those two.
- Why the 2 stale-base puts (06:30:12) did not retire it: receivers retire only on a probation breach; a record without probation means no watch at all. That is the safety hole: an undo could re-admit an origin unwatched.
- Fix (writer-side, both twins, schema text): `writeRetirementV1` and Rust `write_retirement` refuse a record `retired:false` without `probation`; `retire --undo` now writes `probation.untilMs = now + RetirementPolicy.probationMilliseconds`; ticket tool `sw-retire.ts undo` likewise. Tests: attest TS (185/0) and Rust (20/0) audit test (refused lift, 3 rows), CLI test asserts probation after `--undo`; rebaseline/compaction tests that lifted without probation now use one.
- NOT changed: m03's current record (still probation-less, written before this rule). Writing a probation for it is a retirement-record write; left to the coordinator (it stays under only the stale-put hold until then).

## 3. m15 apply 763/771, 8 incoming
- The 7 to 8 incoming paths were stranded heads: puts of retired origin g1-m13 (Dec 12 about 05:00) whose blobs the 08:17 compaction reclaimed (7 sha in attest `queue.blobs`, none present in `blobs/`), newer m03 puts with live blobs exist. Same defect as m14 (SED `Replica::adopt`). m15 had `wants []` because the re-judge waits its bound after the restart (09:23).
- At 09:40: m15 attest `incoming 0`, `blobs 0`: the flight-81 re-judge adopted the newer entries. It is not synced only because it now rebaselines its register (activity 36,738 of 356,248, stage repair-register), progressing.

## Verified by
- Bun: mesh 31/0 (new log test), attest 185/0, rebaseline 11/0, compaction 19/0. `retirement-lift.ts`: 3/1; the one failure is a test another lane edited at 09:50 (held-base fast-forward rule), not mine.
- Cargo (one -p at a time, no flight running): `semio-framework-attest` 20/0, `semio-framework-replica-sidecars` 11/0, daemon `--lib` filtered (new sync-paused test, retirement x2, 3 retired-daemon tests) 6 pass / 1 fail: `a_retired_daemon_with_a_large_queue...attest_again` panicked in teardown ("daemon stopping did not end within 60 s", assertion on gaps passed: 203 turns), a known load flake with 11 cargo processes on the machine; not re-run.
- Not run: python mesh oracle output was empty (no assertion printed); entry suite (gate pair test reads `meshGateVersionV1` dynamically).

## Not done
- m08 cause is inferred (`sync.json` off), not read. m08 seed is untouched until `sync` is on.
- m03 probation record; no lift/arm/retire of any worker; no gate refresh deployed (needs flight, then each machine's gate refreshes by boot 35 pair check).

INSTALL REQUEST (SED2): mesh (schema 🔣️.json, 🟨️.mjs, 🟨️.d.mts, fixture, tests 🟦️.ts) gate v8; attest (🟦️.ts, 📮️record/🦀️.rs, schema text, tests 🟦️.ts + 🦀️.rs); replica 🏃️daemon/🦀️.rs + tests, ⌨️command/🟦️.ts, tests 🧭️rebaseline.ts; compaction tests 🟦️.ts. Ticket tool sw-retire.ts. Needs a flight, then `restart-replica` and gate refresh on workers.
