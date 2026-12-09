# Result lane-sp: do fleet workers run a sealed implementation that does not follow the live tree?

## Verdict
Workers run a sealed snapshot that moves only on promotion. Replication lag is NOT the cause.

Evidence against lag:
- The growth file was first written on g1-m18 at 17:31:28Z (segment record, hlc), and its mtime on g1-server is 17:34:02Z.
- m01 `attest.json`: `latency.applyMs` p50 11.7 s, p95 19.4 s, `queue.incoming` 0, cursors at the heads of the origins (g1-server 310/810963 = head.json, g1-m18 within a few hundred bytes of head).
- The newer-code record in m01 `converge.json` (code b55649595036 refused: store call deadline) concerns the replica daemon code, not the repo tooling.
- The failing m01 run started 17:52:50Z (`ready-log-repo-mcp-failed.txt`), 18 min after the edit and long after its apply. It printed the old text from `build:implementation-source` / `semio-source:` paths, i.e. the sealed snapshot.

Cause: `promotion.rule` = `explicit`. A worker promotes only on `repo land` (never on a worker), on an explicit `SEMIO_REPO_SEAL=promote`, or when the snapshot is older than `promotion.agedMilliseconds` (4 h after lane promote-p, 24 h before). So a code fix reaches a worker 0-4 h late (every fix is late by the age of the snapshot), or never if the worker's snapshot keeps being refreshed by... nothing. Readiness stages run `repo ...` through the trampoline `startVerdictV1`, which under `explicit` only announces drift.

## Fix (zero-touch, schema first)
New policy `promotion.settleMilliseconds` = 120000 (schema `🧬️schema/🔣️.json` required + described; `🔣️.json`; `SealedPolicyV1`).
- `sealedExplicitActionV1` (`🏛️sealed/🟦️.ts`): a drifted closure promotes as soon as its newest local change is at least `settleMilliseconds` old (`changedAtMs()`, probed lazily only when drifted and not already urgent), in addition to the aged / restarted rules. A drift that was seen and not yet quiet is re-checked after `settleMilliseconds` instead of `noticeMilliseconds` (5 min), so a busy moment does not delay by another notice window.
- `sealedChangedAtV1` (new, same file): newest `max(mtime, ctime)` of the paths the drift names; a removed path counts by its nearest existing directory. `ctime` is the local arrival time of a replicated file even when the replica preserves origin mtimes, so a half-replicated tree is never judged quiet early.
- Trampoline (`🚦️trampoline/🟦️.ts`) passes `changedAtMs:()=>sealedChangedAtV1(root,changed)`. Every readiness stage and worker run goes through it, so they are covered.
- Consistency kept: the promotion itself is unchanged (capture in consistent rounds, settle/captureAttempts, self-check gate, blocked marker veto, single flight, adopt/supersede). The settle window only decides when to start one. Under constant edits (closure-wide gaps >= 120 s occurred 50 times in the last 6 h in the replicated segments, >= 300 s 16 times) a quiet moment arrives; the 4 h aged rule remains the backstop.
- README (en/de) updated.

## Tests
- `🧪️tests/🗂️store/🟦️.ts`: explicit-action grid test extended (independent SQL model now includes settle window, quiet age, re-check window, lazy probing of changedAt and blocked); new real-filesystem test for `sealedChangedAtV1`. Via `repo test-file`: store suite 21/21 pass.
- `🧪️tests/🚦️trampoline/🟦️.ts`: new integration test (inside window: stays on A, outside: promotes to B, and the re-check is not skipped by the notice window); fixture script takes `FIXTURE_SETTLE`. Trampoline 14/15: the one failure is "a promoter that fails keeps the last good snapshot ...", pre-existing and unrelated: the printed reason is duplicated ("the promoter does not load the promoter does not load"), a peer's change to the error text path (also failed before my edit, seen in the first run).

## Rollout note
Workers on a pre-fix snapshot still need one promotion (the 4 h age, `repo fleet collect <w> --what=implementation` from lane promote-p, or a landing) to pick up this rule; after that fixes arrive within about 2-7 minutes of quiescence.

## Files
`🏛️sealed/🔣️.json`, `🧬️schema/🔣️.json`, `🟦️.ts`, `🚦️trampoline/🟦️.ts`, `README.md`, `🧪️tests/🗂️store/🟦️.ts`, `🧪️tests/🚦️trampoline/🟦️.ts`, `🧪️tests/🧫️fixtures/📜️trampoline.ts` (all under `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/`).

## Follow-up 1: duplicated promoter error text (fixed)
Source: `sealedErrorTextV1` (`🏛️sealed/🟦️.ts`) rendered the failure once per selected language and joined the blocks. A plain `Error` has one text for every language, so en and de were identical and the joined text was the message twice ("does not load the promoter does not load"), which then went into each bilingual `promoter` block. Fix: identical renderings are kept once (`[...new Set(...)]`); a catalog refusal that differs per language still shows both. Result: trampoline suite 15/15, store 21/21, fleet-collect implementation 5/5 (one `repo test-file` run, all three green).

## Follow-up 2: g1-m19 "pointer moved ... so it is commit" (reason was wrong, not the commit)
- The text is the informational notice `rebased` (`🏛️sealed/🔣️.json`): the peer's files are already in the candidate, so the candidate is committed behind the peer's snapshot. It is a success line, and `commitStagedSealedV1` then moves the pointer. The exit 1 of m19 came from a later line of the same run. The collector (`🧺️fleet-collect/🚀️implementation/🟦️.ts` `promotionReasonV1`) joined the lines oldest first and the failure is cut at 200 characters (`🧺️fleet-collect/🟦️.ts` line 228), so the first (resolved-move) notice displaced the real refusal; the m19 result file (`collect-result-c84b480762a4.json`) holds only that.
- Fix: `promotionReasonV1` leaves out the notices of a resolved move (committed behind the peer, adopted, superseded; a real `movedRefused` stays) and lists the remaining lines newest first, so the decisive refusal leads and survives the cut. Test added in `🧪️tests/🚀️implementation/🟦️.ts` (resolved notices dropped, refusal first, a real refusal kept).
- Not decided: the actual second failure of m19. Its replica is also loaded (incoming queue 821, apply p50 73 s, pending replica code "store call refused: an earlier store call did not return within its deadline"), so the promotion probably failed on a later entry or partition group for load/lock reasons. A new `repo fleet collect g1-m19 --what=implementation` (after m19 has the new collector, which the ready role restarts for within ~10 min) will now print it.
- The commit logic itself needs no change: adopt/supersede/rebase by capture time already succeeds for "peer's changes already in the candidate".

## Follow-up 3: g1-m06 / g1-m17 "implementation is not a class" (not a sidecar-restart gap)
- Collector code is served by the `ready` role (`createRealFleetCollectPickupV1` in `🚦️ready/🟦️.ts`). Sidecars already restart themselves for a changed closure (`createSidecarRestartV1`: ready quiet 90 s, max deferral 10 min, no serve deferral), exactly like the replica supervisor; `sidecar-code.json` shows m06's roles `current:true` (restarted 19:58). The only role with a long hold is `health` (foreign scope quiet 6 h / 24 h, deliberate), and it is not the collector.
- The real reason is that the new files never reach m06 and m17: their replica daemon is the old one (no `protocol.json`), its checkpoints sit on the first event with the new `kind` field (attest cursors are 6 segments behind g1-server, apply latency null), and the new daemon code is refused at boot by its self-check ("Closed fleet event required"; `refused.json`, `attest.pending`). So the fleet-collect schema (15:24) is not on their disk, the running ready role has the old closure, and it answers `unknown-class`. This is the replica bootstrap case of result-worker-v.md Parts 3/4 and result-lane-mz.md (m17, m06, m13): one physical bootstrap/`join --adopt` per machine. A sidecar restart rule cannot fix it, and no sidecar change was made.

## Follow-up 4: g1-m03 cancelled after 128 s: legitimate
`collect-result-99f20d043ea6.json`: state `cancelled`, 128 s, no refusal. The pickup publishes a signed cancellation when its role's signal aborts (`ports.signal` in `🧺️fleet-collect/🟦️.ts`, "a departing worker publishes its signed cancellation"). m03's sidecar roles were restarted repeatedly that evening (agent 19:25, graph 20:06, pool 20:08, ready 20:12, spool 20:14; `sidecar-code.json`, all `current:false` because the remote-execution closure keeps changing under constant peer edits), and its readiness log shows the machine busy building ("another machine builds this output, waiting for its upload"). The ready role restarts without deferral by design, so a 2-minute promotion in flight was cut by a restart and reported as cancelled. A re-request (`repo fleet collect g1-m03 --what=implementation`) is the remedy; the 4 h aged promotion and the new settle rule also cover it. Not changed: re-running an interrupted collect automatically would need a resumable owner record (a design change, not a defect).

## Files added in this round
`🏛️sealed/🟦️.ts` (sealedErrorTextV1), `🧺️fleet-collect/🚀️implementation/🟦️.ts`, `🧺️fleet-collect/🧪️tests/🚀️implementation/🟦️.ts`.

## Follow-up 5: the ready role drains a collect request / promotion before it restarts
Finding: the ready role already drained, but only for `work.running` (cleanup steps). A fleet collect request, and the promotion child it runs, was invisible to the restart, so a code change cut it (the m03 cancel).

Changes (`🌐️remote-execution/🛰️sidecar/`):
- Schema (`🧬️schema/🔣️.json`, Restart): the drain bound `drainMaximumMilliseconds` is renamed `drainMilliseconds` everywhere (schema, `🟦️.ts`, tests; no alias). `ready`: `drainMilliseconds` 300000, `quietMilliseconds` 90000 -> 120000, equal to the sealed `promotion.settleMilliseconds` (a test pins the equality), `maximumDeferralMilliseconds` 600000 unchanged. I kept 300 s, not 30 min: the declared law `maximumDeferral + drain <= reloadWithinMilliseconds` (15 min) still holds (tested), and 300 s covers the 128 s promotion that was cut; a longer drain would break the "every role runs new code within 15 min" law of the schema.
- `🧰️shared/🟦️.ts` `SidecarWorkV1.collecting?()`; `🚦️ready/🟦️.ts` wires it to the pickup; `🧺️fleet-collect/🟦️.ts` pickup gains `running()` (true exactly while a request is run). `createSidecarRestartV1` counts `collecting()` as in flight for the ready role: when the restart is due it begins and drains (the pickup takes no new request meanwhile, already `draining`), then waits for the collect to end, polling every `drainPollMilliseconds`, at most `drainMilliseconds`; then it aborts once.
- Coalescing: edits that arrive during the quiet window or the drain change nothing about the single `begin`/`drain`/`abort`; the successor loads the newest code. The quiet window equals the sealed settle window.
- Log (en/de in one line): new text `drainingCollect` ("code changed while a collect request or promotion is in flight; the restart waits for it, at most N min, and takes no new request; further code changes meanwhile are coalesced into this one restart" / German), told once; `drainStepsBounded` is told when the bound ends the wait.

Tests (`repo test-file`, injected clock): `🧪️tests/🔁️restart/🟦️.ts` 26/26 with a new test (in-flight collect, edits every few polls, one begin/drain/abort, one bilingual deferral line, ends 130 s after drain when the collect ends, and exactly at `drainMilliseconds` with the "still run after" line when it never ends); `🧪️tests/🫳️drain/🟦️.ts`, `🤝️ready-drain/🧪️tests/🟦️.ts` and the fleet-collect suite (new `running()` test) passed in the combined run (3 of 4 files; the fourth was the restart file, rerun green above).
Not changed: a collect is still not resumed after a drain bound ends; at the bound it is cancelled as before (re-request).

## Final verification (after the last edit)
`repo test-file` on the three files (run 20261208T201133748Z): drain 4/4, ready-drain 5/5, fleet-collect 38/38 (3 files passed, 0 failed); the restart file was 26/26 in its own run just before. Leftover `drainMaximumMilliseconds`: none in `🧰️framework` or anywhere outside `.🧬semio` (grep and `git grep`, all file types incl. Rust, JSON, docs, fixtures); the only hits are historical ticket notes under `.🧬semio/.../🎫️tickets/` from earlier waves (and the rename mention in this file), which describe the old name and were left as records.
