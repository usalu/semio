# Lane SV: supervisor-level graceful restart channel (prepared, NOT applied: edit freeze)

## Status (updated 12/10 after INSTALL LANDED 80beca077db0)
APPLIED to the tree with `🧰️scripts/sv/apply-sv.py` (second `--check` gives `check ok: []`) and verified in the real tree:
- supervisor rules suite + new end-to-end `🛰️directed.ts` + full resilience suite (incl. the new leak-latch guard test): 38 pass, 0 fail (`repo tools exec bun -- test`).
- daemon store-stuck suite `🔁️replica/🧪️tests/🛡️resilience.ts`: 26 pass, 0 fail (`repo test-file`).
- Rust supervisor crate `repo cargo ... -- test -p semio-framework-replica-supervisor`: 6 pass, 0 fail, including `an_order_file_gets_the_verdict_of_the_fixture` (the output also prints rustfmt diffs of unrelated crates, not mine).
- A first resilience run failed my own new guard test (it used the file's synchronous `until` with an async condition); fixed in the test and in `apply-more.py`.
Incident: between ~06:04 and ~06:25 my edits to the supervisor (it came back byte-identical to git HEAD), its schema and `.rs`, `🛡️resilience/🟦️.ts` and `🔁️replica/🟦️.ts` were overwritten twice by something I could not identify (no git process found, nothing under `.cache/f/lost`; probably a stale-copy writer or a sync from another origin; fixtures and new test files survived). Re-applied at 06:11 and ~06:31; since ~06:31 stable (a poll log showed all three files keeping the edit; the supervisor file still has it at the last check). Re-run `apply-sv.py --check` before relying on it: any output other than `check ok: []` means it was overwritten again.

Adoption: g1-server's `.cache/f/boot/stage.ts` now contains the channel and its daemon attests code 92074e38 (was 37e993c9). No other worker was on new code at the last look (m05 6b042d69, m08 5e961eb7, m10 b39b1949, m15 f0e53c08; m02/m06/m12/m16/m17 fail self-check on half-applied closures, unrelated to this change). No `supervisor-outcome.json` exists anywhere yet: the channel has not been exercised on a real worker.

g1-m18: NOT restarted by this channel and cannot be: its stage and daemon (ee261ab3, still "Store call refused") are old code in memory and neither reads `supervisor-restart.json`; I also did not pre-write a directive for it, because the first new stage would then run it once on boot (an extra restart). It still needs ONE shell restart of its replica daemon (kill the daemon pid). g1-m10 is no longer latched (attest has no pending). After a worker's stage process has restarted once onto the new stage, restart it remotely by writing `origins/<id>/supervisor-restart.json` = `{"version":1,"originId":"<id>","by":"<who>","sequence":<n above the last>,"wallMs":<now>,"reason":"..."}` and read `supervisor-outcome.json` (`stopping` then `restarted`).

## Facts found that shape the design
- The boot supervisor is `🔁️replica/🛟️supervisor/🟦️.ts` (copied alone to `.cache/f/boot/stage.ts`, Node built-ins only). `supervise` does not loop: when the daemon exits with 0 or 75 it returns that code and the service manager respawns the whole stage process.
- "Watchdog kill" blame lives in `🔁️replica/🟦️.ts` (~line 3172): the new daemon refuses its own code digest only when `.cache/f/boot/loop-blocked-restart.json` (written by `recordBlock`/`recordStall`) says the stage ended it while the code was new. Any directed stop that never writes that file cannot cause a refusal.
- The daemon already ends itself on a stuck store (`store-stuck`, 10 min, `guard.state()!=="ok"`), but the m18 latch is the other one: `createStoreGuardV1` refuses every `turn`/`call` while 4 leaked calls are outstanding (`leakedCount()>=4`) although `state()` reads `ok`. That latch never trips `store-stuck`, so old daemons stay latched forever. New code lets leaked calls expire after 30 deadlines (lane RB), but a daemon that stays latched must still exit.

## Design
1. Directive file (plain, independent of the daemon store guard): `<store>/v1/origins/<origin>/supervisor-restart.json`, closed schema `SupervisorDirective` (`version, originId, by, sequence>=1, wallMs, reason<=500, drainMs? 1000..300000`), idempotent by `originId` + monotonically growing `sequence`. The stage reads only this file with its own bounded async read (`storeMs`), every `directivePollMs` (5 s; env `SEMIO_FLEET_BOOT_DIRECTIVE_MS`), one read in flight.
2. Handling (inside `candidate`, next to the existing watch interval): a due sequence is recorded in `.cache/f/boot/directed-handled.json` BEFORE the daemon is stopped (no restart loop if the stage dies), then SIGTERM, `drainMs` (default `graceMs` 20 s) until SIGKILL. The stage ends with exit code 75 (the existing "restart me" code, `after_exit` of the Rust shim already stops on it) and writes nothing under `loop-blocked-restart.json`, so the classification is `directed-restart`, never a watchdog kill, and the code digest is never refused.
3. Outcome (bilingual, schema `DirectedOutcome`): local `.cache/f/boot/directed-restart.json` and published `<store>/v1/origins/<origin>/supervisor-outcome.json`: `stopping` (exitCode of the daemon, `forced` when it needed the kill), then `restarted` (written by the new stage process at start via `confirmDirected`), or `refused` (other origin / not a closed order, once per distinct file content). Publication is serialized and bounded by `storeMs`; an unreachable store never blocks the restart.
4. Daemon self-exit: `createStoreGuardV1` gets `latchedSince()` (state not ok: `since`; or leaked calls at the maximum: when the 4th leak happened). The daemon loop's existing `store-stuck` check now uses it, so a latched guard longer than `storeStuckRestartMilliseconds` (10 min) ends the daemon through the normal `restarting` path (exit 0, graceful, supervisor respawns it) with event reason `latched`.
5. Twins: pure verdict `directiveVerdictV1` (TS) / `directive_verdict` (Rust, `⚙️` supervisor crate) play the same language-agnostic fixture rows (`directive`, 16 rows) added to `🧪️tests/🧫️fixtures/🔣️.json`; the schema `Fixture` requires them. The long-running channel itself exists only in TS (the Rust crate holds only the pure supervision rules, as before).

## Files (all prepared by `🧰️scripts/sv/apply-sv.py --module <shared-worktree dir>`; `--check` is a dry run)
Touched by the apply script, all under `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/`:
- `🔁️replica/🛟️supervisor/🟦️.ts` (channel), `🧬️schema/🔣️.json` (`SupervisorDirective`, `DirectedOutcome`, `Messages`, `DirectiveCase`, `Policy.directivePollMs`, fixture shape), `🦀️.rs` (`directive_verdict`), `🧪️tests/🧫️fixtures/🔣️.json` (rows), `🧪️tests/🟦️.ts` and `🧪️tests/🦀️.rs` (fixture players), `🧪️tests/🛰️directed.ts` (new end-to-end test).
- `🛡️resilience/🟦️.ts` (`latchedSince`), `🛡️resilience/🧪️tests/🟦️.ts` (leak-latch test), `🔁️replica/🟦️.ts` (the one store-stuck line).
Script inputs (kept): `🧰️scripts/sv/{apply-sv.py,apply-more.py,ts-block.txt,directed-test.ts}`. The script verifies every anchor (exactly once, or already applied), builds all new file contents in memory, writes temporary names and renames only when everything is ready; a second run changes nothing (checked: `check ok: []`).

## Verified-by (scratch phase, before the freeze lifted)
The same end-to-end test (8 pass in a scratch copy) covered: directive stops a simulated latched daemon, exit 75, local outcome equals published and validates, bilingual text, no `loop-blocked-restart.json`, no `history.json` refusal, handled sequence is not run twice, `restarted` outcome by the new stage, sequence 2 stops again; a deaf daemon (blocked event loop, ignores SIGTERM) is killed after `drainMs` with `forced:true`; foreign-origin and malformed files are refused with an outcome. Real-tree results are in Status above.

## Limits (stated plainly)
- (Historic, done) apply steps after the freeze: run `python3 <ticket>/🧰️scripts/sv/apply-sv.py --module <shared-worktree> --check`, then without `--check`, then `repo tools exec bun -- test` on `🛰️directed.ts`, the supervisor `🟦️.ts` suite and the resilience suite. The TS changes reach workers through the usual code publication and `installBootStageV1` (stage.ts refresh); no Rust install is needed for the channel.
- Chicken and egg for m18: the running stage process on m18 is old code in memory and its daemon (ee261ab3) has neither the channel nor `latchedSince`; the stage only loads new code when its own process starts, which needs the daemon to exit first. So m18 needs the one shell restart already requested (kill the daemon pid, or restart its replica service); from then on every worker that runs the new stage can be restarted remotely: write `supervisor-restart.json` into `origins/<id>/` (any machine with store write access; `by` free text, `sequence` above the last one) and read `supervisor-outcome.json`. Checked remote routes for m18 again: all go through the latched daemon or the old stage.
- Not designed: signing beyond origin plus sequence (the store's write access is the authority, as for `restart.json`); a CLI verb to write the directive (a plain JSON file now; a `repo fleet restart` verb would be a follow-up in the repo tools).
- The 5 s directive poll and 10 min latch bound are constants (poll via env for tests); no schema-driven setting beyond `Policy.directivePollMs` was added for the poll.

## Update 10:35 (boot entry, live directive, BS checklist)

Done
- boot.mjs (bootVersionV1 14) carries the directive channel, self-refresh and load-scaled self-test; entry suite load flake fixed.
- Live on g1-server after kickstart: directive sequence 1 -> supervisor-outcome.json `restarted` / `directed-restart`, no new watchdog record (loop-blocked-restart.json unchanged), 3938c38e not refused, daemonDigest 3938c38e != 1247b8d2.
- Fallback publish: `bs-publish-code.ts <.cache/f/code/3938c38e...>` returned `published:true` at 10:31; `v1/bootstrap/code` now has 3938c38e and `event-pins.json` points at it.

BS checklist
- Self-publish did NOT happen on its own: at 10:29 (2.7 min after the 10:26:47 start) newest snapshot was 1247b8d2, 34 min old, pin unchanged.
- Diagnosis: 3938c38e contains `codeSnapshotStaleV1` and the gate at the daemon loop; `codeSnapshotStaleV1` returns true for the 34 min snapshot (verified by script against the live store; 30 min bound). Gate inputs (guard ok, attester running, not parked, wall>=boot+120 s) held. No `code-snapshot` error was logged since the start. `shareCode` swallows the outcomes busy/stalled/aborted silently and retries later, so the cause (most likely a stalled/aborted upload under load ~50) is invisible. Not proven; no code bug found, no edit made (an edit to the daemon files would restart the fleet again).
- Recommended follow-up (BS): log silent share outcomes once in `shareCode`, then re-observe.
- Workers' newer-code.json are 19-23 min old (pre-publish); sealed-run consumption and changed attested code not yet observed; queue.incoming on g1-server reads 0.

Not done
- g1-m18 still needs one human restart of its daemon (old stage cannot read the directive).
