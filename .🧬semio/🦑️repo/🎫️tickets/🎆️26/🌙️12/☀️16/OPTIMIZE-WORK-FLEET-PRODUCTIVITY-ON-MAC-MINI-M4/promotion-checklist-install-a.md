# ✅ Install A: landing and promotion checklist (2026-12-22)

## Before the landing
- [ ] Combined check green on `~/.ff` (repo-cli check --locked, touched crates, bun suites, precapture-full).
- [ ] start-watch and launcher-first rerun at low load.
- [ ] No freeze in the repo-mcp wave (m07, m13, m15) started 11:22.
- [ ] Saves (sha-checked) of every reachable worker complete; non-answering machines listed.
- [ ] `--help` / `--help.pub` not in the manifest or the snapshot.
- [ ] `SEMIO_REPO_SELF_REINSTALL=off` on the hub for every repo call.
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
- [ ] Message the sibling "capture done" with the release record (native inputs recorded, release.json, seven contracts).
- [ ] Adoption wave: per reachable worker, time of adopting install A's CLI release (or "wait"), and beats for 10 min afterwards; exceptions listed (no adoption within 90 min of publication, with the reason).
- [ ] Signal the sibling "land now" for the readiness set (per-machine stage release, stall fix, serving fix) once the wave passed; latest 05:30, otherwise it waits until after the promotion's dwell. 15 min watch after its landing, rollback ready; any freeze stops the next step.
- [ ] 08:00: m18 only, one adopt of install A, 25 min trial; minute 25 go/no-go; unanswered at minute 27 → withdraw.
