# ✅ Install A: landing and promotion checklist (2026-12-22)

## Before the landing
- [ ] Combined check green on `~/.ff` (repo-cli check --locked, touched crates, bun suites, precapture-full).
- [ ] start-watch and launcher-first rerun at low load.
- [ ] No freeze in the repo-mcp wave (m07, m13, m15) started 11:22.
- [ ] Saves (sha-checked) of every reachable worker complete; non-answering machines listed.
- [ ] `--help` / `--help.pub` not in the manifest or the snapshot.
- [ ] `SEMIO_REPO_SELF_REINSTALL=off` on the hub for every repo call.
- [ ] Pause the coordinator's fetch script: `touch /private/tmp/claude-501/s/746045925802/scratchpad/HOLD` before the landing, remove it after the capture.
- [ ] After each landing: confirm in origins/g1-server/segments that every landed file has its hub put row before the watch starts (publishing can lag minutes; fleet-memory saw 8 min).
- [ ] Landing: check-ours → land-ours; compile on live green; pause until "Snapshot seal"; build.
- [ ] After the build: native inputs recorded (no "not recorded" line) and release.json written for install A's release (first adoptable release for the sibling's no-compile set); its green receipt records all seven fit contracts (the five, run-many, watch).

## Before the promotion (go/no-go)
- [ ] m18 and m20 adopted install A's CLI release (implementation refresh after a live change) and beat for 10 min afterwards.
- [ ] Every repo-mcp wave install seen so far (11:22 m07, m13, m15 and later ones) ended, with beats checked for 5 min after each; any freeze → decide anew.
- [ ] Trial on m18/m20: own changes with base, holds, turn times, a finding that previously exceeded 1024 characters.
- [ ] Heal hold batch 1 landed (11:21:22) and fresh roles pass `SEMIO_REPO_SELF_REINSTALL=off` + `…_HELD=self-reinstall` (check on m18/m20 after a hold restart).
- [ ] No held stage (fleet-host, worker-status, native) in flight on a healthy worker. Count a worker as clear only if its ready.json is fresh AND its stage log has not moved.
- [ ] publishGround of every reachable machine (origins/<o>/attest.json) recorded; after the promotion every one must say "ok" (unsealed/basis/register = publishes nothing).
- [ ] Every reachable worker adopted install A's CLI release (one own-signed generation each) and kept beating for 5 min afterwards (sibling watches).
- [ ] Per machine: last own put (store journal) is after its last own edit (save/scan); publishGround "ok" alone proves nothing (m08: ok, 2,217 unpublished, last put 12-20). Recorded before the promotion; after it, every machine's backlog drains and the beat stays fresh.
- [ ] No healer sidecar (hub or worker) runs code older than the disk-sweep `older` proof (🚑️healer/🧹️disk-sweep, live 07:05:07): compare each healer's process start with that mtime; an older one would overwrite freshly published manifests with the hub's older ones. Hub healer restarted 14:14:38 (pid 90444) by the coordinator.
- [ ] User notified ~30 min before.
- [ ] Fresh saves of all reachable workers.
- [ ] The stage hold does NOT make the takeover safe (m08 froze at 13:46 with all three stages held). For any freeze during the promotion, record per machine which processes started in the 2 min before it (ready logs, shim/attempts, sidecars, gate log), so a coincidence can be told from a trigger.
- [ ] Reachable set excludes m08 (consent wait since 13:51); its 2,217-file backlog drains when it returns on the promoted native.
- [ ] Switch watch running over all daemons: stop rule = a second machine not back within 3 min → withdraw the record at once; report staged-but-not-switched machines (they still switch, then return within ~30 min).
- [ ] Hub last; b39454b6 backup at ~/.local/share/semio/native-backup-2026-12-20/; no landing or capture running; 3-min watch.
- [ ] Promotion hold (hold-promotion-live.py, parent's hold-trial.py) stopped only at the decision.

- [ ] After the takeover, per machine: each sidecar process started after the takeover, or its entry unchanged AND none of its imported modules changed by install A; an adopted sidecar on old imports is restarted once (sidecar only, not the daemon).

## After the promotion's dwell: release the native stage machine by machine
- Order: m18 → m20 → m14 → m02. fleet-host and worker-status stay held (m15, m11).
- Per machine: release native for that origin only (needs a per-machine stage release from live; sibling); the role starts native itself and proves it, which clears the degraded state (an adopted run's exit is judged `unproven`, 🚦️ready/🟦️.ts:2036, 2340–2355, so it never cleared) and gives back tools/cargo/run.
- Expected duration: since set 1, native runs repo-mcp:install through the release module and ends in fits / adopt (one re-sign, log key `[cli-release.adopted]`) / wait, not a ~2 h compile (this morning m18: 09:20:38 → 11:21:52). Code and tests only; m18's first run is the proof. Watch for "snapshot fallback" in the stage log (old code, could compile).
- Precondition: per-machine stage release in holds.json (sibling), landed only AFTER the promotion's dwell passed cleanly, with three proofs: (1) install A's release still fits with it; (2) after its landing every stage stays held until `released` names it (first release = separate one-line change); (3) old (batch 1) and new readers both say held on a missing, broken or half-written file.
- Stop sign on m18's first native run: "snapshot fallback" in the stage log.
- After each finished run: 10 min of beats; stop at the first freeze and hold again. The user is told before it starts; no waiting for the user.
- degraded-fix.diff stays out of install A; held-fix.diff (install B) removes the path.

## Open after install A lands (coordinator, 14:4x)
- m07, m13, m15 wait on held fleet-host and m02 on native: not ready solely through the hold, while m11, m14, m18, m20 stay "ready, degraded". From code: (1) what decides "waiting" vs "ready, degraded" for a held stage on a machine that was ready with an installed repo; (2) what later stages need from fleet-host; if nothing, pass a held stage over (degraded, clear text) instead of blocking, as a small change in the post-dwell landing (sibling's held-stage code); (3) if not, evidence against fleet-host itself (m17/m22 stood at native, m21 at worker-status); if none, m15 is the first fleet-host release candidate after native on m18.

## Tonight after the capture
- [ ] Message "landing starts" and "capture done" to: the sibling (local_619955e5…), fleet-memory (local_fd425d1f…), fleet-cache-keys (local_1152f9d3…), fleet-freeze (local_d49bf166…), fleet-ready (local_52b02b57…); they stop heavy runs in between.
- [ ] Message the sibling "capture done" with the release record (native inputs recorded, release.json, seven contracts).
- [ ] Adoption wave: per reachable worker, time of adopting install A's CLI release (or "wait"), and beats for 10 min afterwards; exceptions listed (no adoption within 90 min of publication, with the reason).
- [ ] Signal the sibling "land now" for the readiness set (per-machine stage release, stall fix, serving fix) once the wave passed; latest 05:30, otherwise it waits until after the promotion's dwell. 15 min watch after its landing, rollback ready; any freeze stops the next step.
- [ ] 10:00: m18 only, one adopt of install A (trial-mechanism-install-a.md); at the start read m18's upgrade-look cadence from its stage log; decision at minute 20, default withdrawal at minute 22 without the coordinator's explicit go.

## Revised schedule (coordinator, 16:3x): install A lands tomorrow
- Tonight: nothing of install A lands. The sibling's readiness set lands on its own (~21:00, if green); no cargo or m08 run during its landing and 15 min after. Afterwards: 3-way merge into ~/.ff and re-prove "fits" on live before 07:00.
- Overnight: second helper's A, B-min, C in ~/.ffab → taken over into ~/.ff file by file; combined suite (engine, --locked, replica suites, bun, precapture-full); final m08 run (nice, per-file copies only, paused when the hub's beat gap > 10 s).
- 07:00 landing only if: combined suite + --locked green, m08 run green (0 on top of a newer head, all clashes visible, 0 bytes missing, beat gaps < 10 s), hub beat gap under 5 s for 10 min in a row (replaces load < 25), ≥ 25 GB free (df) at 07:15, start no lower than 24 GB (capture peak ≈ 8–12 GB), stop below 12 GB; watch swap, no other heavy run during the capture; record df before, lowest and after in the ticket (measured peak). Decision table per condition with value and proof.
- ~07:35 capture; ~07:40–09:00 CLI adoption wave (times and beats per machine); 10:00 trial on m18, go/no-go at minute 25, promotion ~10:30.
- Rule: no clonefile / cp -c / ditto of a large folder in one call, anywhere.

## Tonight's build order (coordinator, 19:4x; our builds have hub priority until the capture)
1. Compile of live plus faults port and daemon merge → landing in live (HOLD file around it).
2. Install A's combined suite.
3. Final m08 run.
- One build at a time; before each: df ≥ 15 GB to start, stop below 12 GB. The coordinator runs `repo cache gc --reclaim=20GiB` after fleet-ready's landing.

## Decisions 20:0x (coordinator)
- 07:00 target; decision at 05:00 by the table; else next full hour, 10:00 latest; else 12-24, never rushed. If it moves: base and later puts re-checked; capture, adoption, trial move by the same amount.
- Compacted-history holds (m08 49, m13 30, up to all 61/44, plus the 5 without a line of their own) stay in place and visible; ONE finding per machine with count and path list; per-path reasons kept for the one-by-one review after the promotion.
- boot-schema-reads: the coordinator's agent (boot-schema-reads-fix, ~21:30).
- 05:00 table also lists the afternoon live puts in ~/.ff that no suite covered before, with the run that covers them now.
- The machines run the 08:13 native, so the afternoon's rebaseline change isn't active anywhere.

## Decision (iii), 20:1x (supersedes the 07:00 plan)
- Install A: option (1), no on-top for a conflicting edit on an older base (a clean merge stays); compaction-unknown hold; own_successor/(B); R1 + 40-new-files test; 500-ordinary-edits test; daemon step 2; readiness set; rebaseline rules; boot-schema-reads.
- Install B: option (2), batch grouping, import guard (until then: the simulation's grouped list, reviewed by hand).
- Schedule: go/no-go 08:30; landing 10:00; capture ~10:35; adoption by ~12:00; trial 13:00 (decision minute 20, withdraw at 22); promotion ~13:30. Not all green at 08:30 → 12-24, no hour-by-hour shifting. The 06:30 table is an interim status.
- Conditions: every hold visible with the file, both machines and a command for each way out (EN/DE), with a test; on-top cases of the last 24 h counted (> ~20/day → report before 08:30); health record copes with ~550 entries (count + first N + full list in a file) without pushing out other findings.

## Successor rule (coordinator 20:09/20:2x) and status calls
- P = the version the head replaced. merge(P, local, head) clean AND result byte-equal to local AND P→head adds ≥1 line → publish with base = head; clean but result ≠ local with an inferred P → hold; P missing / binary / oversized / new-file collision / partly → hold; same after receive-only.
- Replay over the 107 on-tops and m08/m13 classes: none of the 12 real stale writes may go out (stopper).
- Finding text carries the finished commands with path and sha (`--show … --out …` = mine, `--ack` = theirs), EN/DE; ONE health entry; the 6 secret-pattern hits stay held until reviewed after the landing.
- Old reds named in the manifest with pristine-baseline proof: 🧯️delete-breaker audit-contract; 🛡️resilience "failed write of the last chunk of a blob copy", "preserved overwritten files and oversized logs".
- Interim status to the coordinator at ~01:00 and ~05:00 (done / running / delay). > 2 h behind at 05:00 → 12-24 then.

## 20:3x: option (1) withdrawn (170 holds on an ordinary day); target variant γ
- Principle: install A may be better than today, never worse.
- γ, live machine without base: identical or all-predecessors successor → publish; proven stale → hold; unprovable → on top with row and saved previous version (as fb1d489b). Machine with backlog (state: receive-only, rebaseline, lift, register behind) → unproven held. Existing base, conflicting → hold.
- Counts for 12-21 and 12-22 by ~21:30; scope fixed at 21:45, nothing added afterwards; doesn't fit by 08:30 → 12-24.
- TS restart/rebaseline divergence (4 of 6 hold): known twin gap, install B. Rust counts for the landing.
- 20:4x: successor module (V2) dropped (it recognised 1 of 107 because of compacted gaps; V1 would have lost work in 7 of 43). Conflict rule: identical → publish; proven stale → hold; live machine otherwise → as fb1d489b (on top, row, previous version saved); backlog by state (rebaseline/resync window, before the current run's catch-up, receive-only now) → hold. The 900 s bound and its tests (added in ~/.ff today, no live origin) leave ~/.ff. Phase log and "write the base reliably" = install B items 1–2.
- 20:3x FINAL SCOPE: kept-base fix (mark's base whatever the mtime; narrow guard: ours lacks B's own last change → hold; ledger row for every merge with a mark base; 7 tests; one removable piece; not green by 04:00 → out) IF the recount shows < ~20 holds on 12-21 with no stale write newly on top. Strict hold for machines leaving a rebaseline (m01/m08/m13) stays in any case. No general backlog rule. New findings → install B unless they destroy data.
- 20:4x: data-loss path (second head move: base_of returns the kept-against head1 → clean merge drops head1's change). Prove red on unchanged code (Rust + TS), check fb1d489b's source. A1 MANDATORY (keep the mark's base; never a kept-against head; none → hold); no green A1 → no landing at 10:00. A2 removable until 04:00. Order: A1 → rebaseline-exit hold → A2. Simulation: A1 hold count; afterwards a read-only trace search of past losses (path, versions, change present today).
- 20:5x SCOPE FINAL. A1: following without a base → no merge, head noted unapplied; publishing without a base → proven-stale hold, else on top with row + REPLACED head saved in lost/ + one counting finding per machine. Test "head moves twice" red on unchanged code first. Rebaseline-exit hold for every machine (no names in code). A2 removable until 04:00. Trial: measure on-top-without-base, holds and merges for 25 min (input to the minute-20 decision). 01:00 status includes the healer's receive-only orders since 12-21 and their triggers.
- 21:0x: second-head-move loss proven (TS on unchanged code; fb1d489b's source has the same code). 48 h: 90 cases (9 proven, 81 probable upper bound), 60 code cases not back on live. Stay with 10:00; reconsider a separate A1 release if > 5 losses/hour or a loss isn't retrievable. The coordinator's agent prepares repair merges from sim-a/final/loss-cases.md (cases in 🔁️replica/🤝️shared-worktree come to install A as a list). Hourly loss counts in the 01:00 and 05:00 status. A1 TS green 20:31; Rust A1 first cargo slot after the live recompile.
- Known deviation: the hub's installed mesh gate is install A's version 40 since 10:08 (an entry test, 🔬️real-module.ts, writes to the real gate folder; again at 20:13:15, 42 s gate outage). restoreGateV1 keeps a newer installed gate. Coordinator decides (a) leave until install A or (b) restore 39. Rule for all helpers: never run 🥾️entry/🧪️tests/🔬️real-module.ts until package 3's fix (own gate folder, sidecars off).
