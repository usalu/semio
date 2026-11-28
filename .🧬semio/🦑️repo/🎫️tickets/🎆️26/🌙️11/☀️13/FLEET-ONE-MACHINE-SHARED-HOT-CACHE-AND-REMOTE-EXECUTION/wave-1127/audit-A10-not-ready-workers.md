# 🔎️ Wave 1127 Audit A10: Not-Ready Workers (2026-11-28, 14:25 CET)

Read-only audit. Sources: `repo fleet status --json --section=workers`, the fleet store under `/Users/Shared/semio-store/v1/origins/<origin>/` (`ready.json`, `sidecar-code.json`, `memory.json`, `ready-log-*.txt`). `repo remote-execution status` and `repo remote-cache status` were started but stopped (they launched a build source admission, which this audit must not run); their output is not used. The landings log is `.../FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION/landings.md`; its newest entry is 13:25 local (stage-trap-law).

## Result

- **Ready count: 11 by fleet status (14 provisioned). 10 by the strict H109 rule**, because m13's agent role runs stale code.
- Fixable by a lane: m03 (stale build-script stand-ins), m04 (stale shared lease plus rustup pin drift), m13 (agent role restart), m05 (slow stage, no lane fix found).
- User action: none required right now. m01 has a fresh ready record (started 13:59), so the login has happened. m02, m06, m12, m13, m14, m15 share duplicate host names (a Mac host-name change, then `repo fleet hostname apply`); this is a warning only.

## Table

| Worker | Platform | Fleet state | Stage (index/count), attempts | Last ready record | Code vs disk (agent / others) | Ready? | Cause class |
|---|---|---|---|---|---|---|---|
| g1-m03 | macOS | working, backoff (stage-failed) | workspace 5/5, 53 attempts, exit 1 | 16 s ago | current, matches disk | No | lane fix: stale stand-ins |
| g1-m04 | Linux | working, backoff (stage-failed) | tools 4/5, 10 attempts, exit 1 | 23 s ago | current, matches disk | No | lane fix: stale lease + rustup pin |
| g1-m05 | Windows | working, running | workspace 5/5, 5 attempts, adopted | 2 s ago | current (own digests) | No | slow stage; no fault; user may add Defender exclusion |
| g1-m13 | macOS | fleet says ready | ready (started 28 min ago) | 2 s ago | agent role STALE: running 0ce460b7cc5f, disk 6dfacd294fba, stale since 2026-11-27 14:03 (~24.4 h) | Fleet: yes. Strict H109: **no** | lane fix: restart agent role |
| g1-m09 | macOS | absent | never provisioned | none | n/a | Not provisioned | user (provision) |

Ready (fleet, all current): m01, m02, m06, m07, m08, m10, m11, m12, m14, m15.

## Per-worker evidence

**g1-m03 (macOS).** Stage workspace 5/5, state backoff, refusal `stage-failed`, 53 attempts. Heartbeat 4 s; ready record 16 s; agent role sidecar age 9 s. Last 12 h: 0 ok, 29-30 failed. Fault: cargo build scripts `serde_core v1.0.228` and `zmij v1.0.21` exit 1 with `Module not found ".../.cache/b/r/m/u/sealed/7cb8abd8c9858a0b/.../buildscript/🟦️.ts"`. The build-script stand-ins under `.cache/b/r/m/u/l/q90be4b/prototype/build/` still point at a retired sealed root. Cause: stale stand-ins baked with a retired path. Evidence: `ready-log-workspace-failed.txt` lines 277-284. Fixable: the H87 heal (staged in the land train) should rebuild the stand-ins. Code versions match disk.

**g1-m04 (Linux, `/home/deck`).** Stage tools 4/5, state backoff, 10 attempts, exit 1. Heartbeat 1 s; ready record 23 s. Last 12 h: 0 ok, 6-7 failed. Two faults in the same log:
1. `ResourceLoanDeadlineExhausted`: exclusive request on `native-fixed-image:/home/deck/semio/.cache/b/t` waits behind process 1607791 (shared), queued 97949 s (about 27 h). The lease registry lists it as `not-ours`, started 2026-11-27 10:13. Cause: a stale shared lease from a 27-hour-old holder. Evidence: `ready-log-tools-failed.txt` line 198; `ready-log-tools-containment.txt`.
2. `tools:setup-refusal` for rustup: pin 1.29.0, found 1.29.2 at `/home/deck/.cargo/bin/rustup` (line 201). Pin drift.
Fixable by a lane: release or reap the stale lease holder (1607791, verify it is dead on the Linux host first; do not kill from here), and either pin rustup to 1.29.2 or install 1.29.0 through the tools stage. Memory warden not visible (`absent`): the warden writes no state (fleet warning), which is a separate lane item.

**g1-m05 (Windows).** Stage workspace 5/5, state running, adopted (not restarted), 5 attempts. Ready record 2 s; heartbeat 4 s; `ready.json` started 14:01:33 today. Log: `[repo] still working after 3260 s; last phase started: source.served`. Last 12 h: 0 ok, 1 stalled (pid 36468 vanished without an exit file; `ready-log-workspace-stalled.txt`). Memory calm (40 GB free) in observe mode. C:\ has 91-97 GB free. No fault recorded; it is slow, not failed. The Defender exclusion for `C:\semio` (user action) is the plausible speed-up; no evidence of Defender in the logs itself. Cause: long-running workspace stage on a slow machine.

**g1-m13 (macOS).** Fleet liveness says ready (ready record 2 s; ready role current). But `sidecar-code.json` shows the agent role running `0ce460b7cc5f` against disk `6dfacd294fba`, `current:false`, stale since 2026-11-27 14:03:16 (about 24.4 h). The agent role was started 2026-11-27 (pid 3916) and was never restarted after the code change. Under H109 Ready requires current role code, so m13 is not Ready by that rule. Cause: agent role not restarted after rollout (the status-reader gap the coordination log already flags). Fixable by a lane: restart m13's agent role; the fleet status should count m13 as not ready until then.

**g1-m09.** Not provisioned: no origin directory is ever written beyond the empty record. User action.

## Non-blocking observations

- m07 memory level `danger` (3792 MB free, swap 5.3 GB) while still counted ready; at risk.
- g1-server (coordinator) is at memory `danger` (7 GB available, swap 33 GB), not counted as a worker.
- m02, m06, m12, m13, m14, m15 carry duplicate host names (`uelis-mac-mini-3/4`); user action on the Macs, then `repo fleet hostname apply`.
- m01 (macOS) is fresh: ready since 13:59, so the earlier user login is done. m10 is ready since 14:13 (it had been image-short; the record now shows ready).

## Counters, last 15 min (from fleet status)

- Unit cache: action hits 3822, misses 4706; blob hits 7970, misses 6938; puts 1646 actions / 6140 blobs.
- Units compiled 865, stored 867, restored from local cache 1.
- Offload: tasks offloaded out 2 (60-min: 21); declined local-slot-free 621; too-cheap 249; not-portable 11.

## Needs user action

- m05: Windows Defender exclusion for `C:\semio` (speed only).
- m09: provision.
- Duplicate host names on m02, m06, m12, m13, m14, m15 (rename, then `repo fleet hostname apply`).

## Fixable by a lane

- m03: H87 stand-in heal (in train). Check after it lands.
- m04: reap stale shared lease holder 1607791 on the Linux host after verifying it is dead; align rustup pin.
- m13: restart agent role; make fleet status apply the H109 current-role rule.
- m04 warden absent: warden state write.
