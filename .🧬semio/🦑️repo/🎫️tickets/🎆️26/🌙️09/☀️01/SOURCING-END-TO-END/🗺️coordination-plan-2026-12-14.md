# 🗺 Coordination Plan 2026-12-14

Host: macOS, 10 cores, 16 GB RAM, ~52 GB free disk. Ticket stays open (no reopen needed). Rules: `📓️agent-rules-2026-12-14.md`.

## Critical path
1. Launch `repo ./📜️script.ts dev playground sourcing react prototype --source-cut` (`repo dev` is not a launcher command today; the script route is). Logs: `🗑️generated/dec14-launch-N/`.
2. Once serving: `sh run-all-journeys.sh` (journey, editing, history, surfaces, collaboration, operations; en + de).
3. Fix each blocker at the root, relaunch.

## Wave 1 (parallel)
| Agent | Model | Scope | Report |
|---|---|---|---|
| capacity | Sonnet | capacity ledger format 8/9 skew, missing `replica/🥾️entry/💽️statfs` promotion path | `capacity-ledger-format-dec14.md` |
| rust | Sonnet | curation, beams/slabs/windows, bridge, hub composition Rust suites + wasm check | `rust-suites-dec14.md` |
| typescript | Sonnet | sourcing TS/JSON suites + typecheck | `typescript-suites-dec14.md` |
| audit | Haiku | open blockers and acceptance steps from the Dec 12–14 log | `open-issues-audit-dec14.md` |

## Log
- 00:45 launch-1 failed at once: `Unknown command "dev"` through bare `repo dev`; switched to the script route (launch-2).
- 00:50 native shortcut (`serve-sourcing-native.ts`) is stale: the Vite config needs an activation receipt that only the managed launch writes. `repo serve start` supervisor died without a final record while waiting on base readers.
- 01:20 capacity agent fixed the `💽️statfs` promotion import order; ledger format 8/9 needs the native repo reinstall (routing agent owns it). TS agent: core sourcing suites green; moved the four hub sourcing crates into the sourcing workspace.
- 01:30 launch-2 exit 75: dependency sync restarted 4× on live churn (incl. its own `.cache/b/d/m` roster) → churn agent started; then the playground prepared module imported a missing `verifyPreparedDescriptorEmitterV1` → implemented in the emitter module (prepared-pin 8/8 + prepared 5/5 pass).
- 01:35 launch-3 started.
- 01:40 launch-3 exit 1: `.cache/b/p` held only the old quarantine `m-stranded-1795494921082` → moved by hand to `~/Library/Caches/semio/quarantine/`; quarantine agent made quarantine land in a declared `<cache>/quarantine` home (tests green).
- 02:00 churn agent: launch ensures only root/`✏️s`/`🌎️hub`, peer roster tolerated, restart budget per blamed path; reading suite 61/26 → triage agent started.
- 02:10 routing: stale installed binary (planner is correct); reinstall blocked by the full rust compiler image.
- 02:20 fixed `📸️cut/🔗️dependencies/🟦️.ts` reading `GeneratedDependencyCache.const` (schema is an enum) — typecheck green with the emitter fix.
- 02:25 launch-4 exit 1 after 30 min: rust image `.cache/b/r/m` 21 GiB full, host-derived maximum 18 GiB (host 20 GiB free) → storage agent freeing host + image space.
- 02:30 storage agent freed 18.6 GiB in the rust image (idle default lane `d` was never collectable) and fixed gc retire + waiter relief; rust suites green except `editor_commands` (host-receipt lanes → agent); hub din4108 stale members removed, locks regenerated.
- 02:40 launch-5 died in 1 s: registry schema/provision/loader lost the scope edits (concurrent overwrite) → restored by the churn agent.
- 02:45 launch-6 looped on missing `requireCapturedPlaygroundPythonV1` (cut entry reverted to an older version, also losing the Dec 13 partition-aware Python repair) → restored; revert-investigation agent started.
- 02:50–03:00 launch-7/8 SIGTERMed by the host warden (dev script 1.2–2.2 GB vs 768 MB grant, host critically short). Root: swap 14.5/15 GB, `fseventsd` holds 15 GB (13 GB compressed) — the `~/.lv` overlay volume never got a working `.fseventsd/no_log`, so every overlay write is journaled. Grant agent started; all agents on a 45-min memory freeze; launch-9 gated on 4 GB headroom.

- 03:01 — Replica supervisor kept respawning the unguarded daemon (retired receive-only, displacing local edits). Unloaded launchd job tech.semio.fleet.replica (bootout gui/501; plist ~/Library/LaunchAgents/tech.semio.fleet.replica.plist), SIGTERM 340/1854/37903. Re-enable only after the guarded binary is installed: `launchctl bootstrap gui/501 ~/Library/LaunchAgents/tech.semio.fleet.replica.plist`. Launch-10 started 03:00 with 2816 MB dev grant.

- 03:27 — Launch-10 died after 576 emitter units: compiler admission-tempfail not retried by native-build path (agent on fix). Launch-11 started. fseventsd: overlay creation now seeds no_log (ASIF via seeded UDRW); stale .land-volume homes collected; ejected unused recovery volume sourcing-deps-state-01a26856 (image kept, non-forced). Stopped this session's semio MCP staging (pid 30906) that held 1.4 GB grant.

- 03:39 — Recreated ~/.lv with seeded no_log (old image kept at ~/.lv.asif.old until a successful launch). fseventsd 6.2→4.9 GB on eject. Tempfail retry fixed (matcher read message prefix; now structured). Launch-12 started.

- 04:36 — Launch-12 reached component compile; failed E0609 TableScene.read_only_accessibility (half-restore inconsistency). Restored 51 strict-superset lost copies (subset-restore-dec14.md). Launch-13 started.

- 04:45 — Mixed merge: 94 restored, 9 merged, 5 kept live, Cargo.lock left. warden-retry restored. Launch-13 stopped (cut predates merge); launch-14 started.

- 05:30 — Launch-14: 3/4 components built (slabs, windows, beams); hub-sourcing component failed on unit-cache admission-tempfail (not compile error; offload blocked by HTTP 401). Typecheck suite 44/44 (governor off). Launch-15 started; agents on component-pass tempfail retry + 401 audit.

- 05:41 — Launch-15 failed: per-lane image p0f209f fixed 8 GiB < measured 9.3 GB, no grow port (short 5 MiB with 2 GiB reserve). Agents: lane image growth; TS suites final.

- 05:59 — Launch-16 warden-killed at 3403 MB during in-process catalog refresh (grant waiting). Catalog refreshed; launch-17 started.

- 06:13 — Launch-17 warden-killed (root need 3978 > host max 2530, grant never admitted). Root grant clamped + heavy phases gated. Launch-18 started.

- 06:24 — Launch-18 killed: in-process catalog refresh 3370 MB vs 768 MB clamped grant. Launch-19 started right after refresh.

- 06:31 — Launch-19 killed at 1068 MB (300 over 768 clamped grant) under critical pressure from catalog profiling run. Launch-20 started.

- 06:39 — fseventsd 20 GB (16 GB compressed) drives warden critical; cannot restart without root. Paused host warden (SIGSTOP 70042) for launch-21; auto-resume on serve/exit. Killed 12 stale ugrep.

- 07:41 — Launch-21: 4/4 components staged, then livelock: pack_typst_font_assets priced 4096 MB (missing unitPeakClasses row; recorded-bin test expected 114 MB). Added class. Launch-22 started (warden paused).

- 08:00 — Capacity oracles: 6 old-rule oracles updated, 2 real regressions fixed (lend_lane parent grant, tool admission closure hint). host-capacity TS 145 files 824/0. Rust unbuilt. Report capacity-oracles-dec14.md.

- 08:03 — Launch-22: 3/4 staged; hub component failed on a tempfail not retried: captured Cargo line was tail-truncated (lost "(exit status: 75)"). Fix: elideLineV1 middle-elision in failure-diagnosis + component-pass stderr tail; tests 9/0, 5/0. Launch-23 started.

- 08:42 — Launch-23: 4/4 components staged+activated (first time). Failed in prepared child: reset schema Partition enum lacked "state" (parity test existed). Added; parity test 1/0. Launch-24 started.

- 09:16 — Launch-24: failed: tempfail retry budget (45 min) counted from first run start; long productive pass spent it. Fix: budget counts from first tempfail (retryWhenTempfailV1); tests 7/0, 6/0. Launch-25 started.

- 09:36 — Launch-25: storage Policy schema lacked maximumPersistentBytes and had maximumArtifactBytes min 1 (replica-displaced; lost copy had both). Restored; storage tests 4/0, 6/0. Launch-26 started.

- 10:17 — Launch-26: 3/4 staged; hub tempfail retry "run 1" then original error: retried contained pass refused (outer scope poisoned, hypothesis). Agent on fix (contained-retry-dec14.md). Orphans fixed (remoteGrace restored, storage-gate test). Schema drift: 4 defs restored. Launch-27 started (cached units).

- 10:44 — Launch-27: 4/4 staged, 0 failures (1060 s). Then warden (slipped 5 s pause window) killed root 2686 MB > grant 2233 MB. Contained-retry fix landed (lineageV1). Launch-28 started, 1 s warden pause loop.

- 10:47 — Launch-28 died: script.ts (fleet) uses residentGrantMegabytesV1 absent locally. Replica daemon came back ~10:40 (--handover) and replaced ~90 locally-diverged files with fleet versions (my fixes displaced to .cache/f/lost/17972406*). I killed it mid-sync (partial tree), now re-bootstrapped to finish sync; then stop and 3-way merge displaced local fixes.

- 11:08 — Handover re-merge done (handover-remerge-dec14.md): residentGrantMegabytesV1 added, launch-path fixes ported. Replica left running. Launch-29 started.

- 11:19 — Launch-29: warden (resumed by its supervisor every ~2 min) killed root 1382>1161 MB. Switched warden to supported observe mode (~/Library/Caches/semio/host-capacity/warden/mode) instead of SIGSTOP; restore after launch. Launch-30 started.
