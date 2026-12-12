# Lane SW2 result (12/11 evening): the 19:09 stale revert, why retirement did not stop it

## Origin and time (journal evidence, times UTC = CET-1)
- The 19:09 CET versions of the three admission files (`schema/🔣️.json` 93c1a321, `tests/🔣️.json` ca052cf4, `tests/🟦️.ts` 70656eca) are `put`s of **g1-m05** at **18:09:50Z** (19:09:50 CET), base = the then-current head, content = older copies (93c1a321 from m08 07:13Z, 70656eca from m16 06:07Z). g1-server republished the restored contents at 18:32:03Z (GV2).
- g1-m05 was retired since 17:34:24Z (record `retired.json`, hlc 1797010464474) and its daemon showed `turn:follow-retired`. Yet it published 485 puts between 17:34 and 18:46Z in bursts about every 2 min (17:43, 18:00, 18:03, 18:05:55, 18:07:58, 18:09:50, 18:11:42, 18:14:05, ... 18:35:54, last 18:45:31Z): 89 older contents of their path, 117+ unique stale intermediate versions, 279 identical. No other origin published anything after its retirement (m02 m03 m08 m10 m11 m14 m15 m16 m17 m18, and m06/m12/m19, are silent; g1-server puts are the coordinator and agents).
- All puts carry a base equal to the head: the tree bytes on m05 are older than its register (374k inbound queue, apply lag, Windows), so the files "differ" from what the register says and look like local edits.

## Why retirement did not stop it (the gap)
The main loop of both daemons gates every publication on "not retired" (Rust `working = store_ok && synced && !retired`, TS `parked`). The **restart flush** was not gated:
- Rust `🏃️daemon/🦀️.rs` end of `turns`: `if supervision.restarting() && store_ok && synced { publish_paths(touched + watched.recent(replica, u64::MAX)) }`. `recent` lists every file of the recently written directories that differs from the register, which on a lagging Windows tree is precisely the stale bytes.
- TS `🔁️replica/🟦️.ts` `flushBeforeRestart` published `touched`, hint paths and the recent directories with no retirement or sync check.
- m05 restarts itself every ~2 min (attest failures `loop-blocked-in-follow` 381x and `loop-blocked-restart` 381x, the watchdog restarting the daemon blocked in a long apply), and every restart published the stale tree. So the retirement parked the loop but the exit path republished. Retirement was read correctly (`phase.json` shows `turn:follow-retired`); no un-listed origin is involved.
- Side finding: the Rust attester reported `sync: true` for a retired daemon (README says false): `fleet.tick(.., synced)`.

## Fix (twins)
- Rust: new `flushes_on_restart(store_ok, synced, retired)` (restart flush only while reachable, synced and not retired); `fleet.tick` now gets `synced && !retired`. Test `a_retired_daemon_flushes_nothing_when_it_restarts` passes (`repo cargo ... test -p semio-framework-replica-daemon`).
- TS: exported `flushesBeforeRestartV1(syncOn, retired)` used first thing in `flushBeforeRestart`; new test `🔁️replica/🧪️tests/🛑️retired-restart-flush.ts` passes (`repo test-file`).
- Until the install lands, m05's old daemon keeps the leak. Operationally: stop m05's daemon/watchdog restart loop (or take the worker off) until the install; its last put was 18:45:31Z.

## Sweep (tracked files modified since 18:30 CET)
1. Files changed between HEAD~1 and HEAD whose tree content equals HEAD~1 (mtime >= 18:30): 88, all last published by m05; restored 87 from HEAD and 1 (`close-maintenance/maintenance-ladder/🦀️.rs`) from the fleet's newer head blob 09afbae4 (kept newer edit).
2. m05 put after 17:34:24Z whose content is still in the tree and differs from the fleet head published before it (no later foreign edit, previous head not by m05): 121 more files restored from the store blob of that previous fleet head (FEM gumball/editor, UI Tree/retained/scene, ShellHost, replica state/protocol/book, retirement, window-view-context, ...). Each file was re-hashed immediately before writing; scripts and plans in `🗑️generated/sw2/` (plan.json, plan3.json, applied3.json) and the scratchpad `sweep2.py`, `sweep3.py`.
3. The 3 admission files were already restored by GV2.

## Not done / limits
- 10 paths whose previous head was an earlier m05 put (plan3.json rows tagged `m05head`) were not touched: no independent evidence of the correct content.
- Files where m05 published a unique stale version and another origin edited later were left as the later edit.
- Not run: no full replica daemon test (only the two pure-guard tests); the claim "restart flush is the publisher" is inferred from cadence (~2 min = restart loop), the daemon code and the base=head/stale-bytes signature, not observed on m05 itself. After the install, check that m05 puts after retirement stay 0.

INSTALL REQUEST (SW2): TS replica daemon restart (`🔁️replica/🟦️.ts`) and the native replica daemon install (`🏃️daemon/🦀️.rs`), high priority; also stop m05's restart loop until then.
