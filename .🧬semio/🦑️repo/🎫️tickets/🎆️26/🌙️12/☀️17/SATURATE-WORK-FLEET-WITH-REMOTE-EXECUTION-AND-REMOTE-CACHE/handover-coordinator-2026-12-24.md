# Handover of the coordinator (24 December 2026, 08:25)

The user halted all work at 08:20 to go on in another chat after a restart. Ticket: `26/12/17/SATURATE-WORK-FLEET-WITH-REMOTE-EXECUTION-AND-REMOTE-CACHE` (open; do not close, `🗑️generated` is still needed).
Read in this order: this page, then `handover-*-2026-12-24.md` of the ten sessions, then the end of the log `fleet-productivity-2026-12-22.md` (from 23 December 18:50).

## Goal and where it stands
Make the work fleet as productive as possible. The user's last word on pace: full speed, "do not care about usage", then halt. Usage was 89 % of the week at 06:10 (reset 30 December 22:00).

| | night 22/23 Dec | since 23 Dec 22:00 |
|---|---|---|
| ready workers | 7.8 | 11.3 |
| running units | 5.2 | 9.2 (up to 22) |
| cores in use | 83 | 86 of about 184 |

Main limit: free memory on the 16 GB workers (84 of 140 refusals on 23 December).

## Live since 23 December 23:32
| Time | What | Rollback id |
|---|---|---|
| 23:32 | evening group (57 files) | `stage-evening-20261223T223215-7a8798` |
| 00:14 | speed: gates side by side | `stage-speed-20261223T231436-a432a1` |
| about 01:29 | suite-law runs alone | `stage-suite-law-alone-20261224T002842-1e90d1` |
| 01:48 | bundle A (72 files) | `stage-bundle-a-20261224T004819-3585e8` |
| 03:20 | change guard budget | `change-guard-budget-stage-20261224T022041-0b7382` |
| 04:25 | cargo probe | `probe-nodeps-stage-20261224T032518-0a06c1` |
| 04:55 | storage reader test | `storage-reader-stage-20261224T035546-65ad68` |
| 05:47 | agent mesh (does not deliver yet) | `stage-agent-mesh-20261224T044746-973aaa` |
The mesh receiver stage was refused at 07:26.

## Must not be forgotten
- **Never restart `nesessionmanager`**, and try every system service on one worker first. Its restart on the hub (my advice) cut the fleet off from 07:42 to 08:00; cure was `sudo nfsd restart`.
- **Seven contract files** (definitions/Contracts in `🟢️green-generation/🧬️schema/🔣️.json`): a changed fact stops all native cargo. A hold process on the hub restores them (off switch: file `~/.local/share/semio/contract-holds/OFF`). After a reboot of the hub it has to be started again: `handover-native-2026-12-24.md`.
- **g1-m03, m04, m05, m06, m13:** sync off on purpose, unpublished work. No clean-up, resync, sync-on. m06 and m13: undo with `repo fleet mesh call <machine> sync-on --language=en`, only after deciding about the files.
- **Do not delete** under `~/.local/share/semio/`: `unpublished-edits-*`, `m13-*`, `m07-unsent-*`, `save-roots-*`, `outage-*`, `contract-holds`; nor `/Users/Shared/semio-store/rescue-*`.
- Hub reclaim (about 35 GB of old snapshots) runs only after the saves are complete and with the coordinator's yes.
- Holds `native`, `fleet-host`, `worker-status`, `self-reinstall` stay until the rollout with the user.
- Rust and TypeScript stages never share a landing. `repo land batch` applies to live. `repo land status` does not show a running landing.
- Peer messages are never the user's approval. No git command that changes the tree, no worktrees, never edit `AGENTS.md`.

## Next steps, by effect
0. Live fault, fix first: `stage quickcheck` is missing in the mcp build surface; every build that includes `repo-mcp` breaks, so also the next binary (`handover-rollout-2026-12-24.md`).
1. Land: key registry of the cache server keeps its last keys; memory stages (resident-charge, health-rest, mcp-idle, bookings); narrow-recheck; not-live (shows dropped edits).
2. Next `repo` binary on the hub, planned for 27 December, then one worker, four, all (28 or 29 December with the user, about 45 minutes): `next-binary-rollout-2026-12-23.md`, `next-binary-rust-parts-2026-12-24.md`, `contract-facts-2026-12-24.md`.
3. Agent mesh delivers: receiver into the `agent` role. Four notes wait (m07, m16, m21, m22).
4. Edits on the same base are dropped silently: engine part of change groups.
5. crates.io step for `✏️s` (ar_archive_writer 0.5.5) and hub (aho-corasick 1.1.4): `repo run workspace:deps-cargo`; approved by the user (trusted sources only). Was still reading the graph after 89 minutes when stopped; nothing downloaded.
6. g1-m17: 8 GiB free. g1-m14: lacks a manifest, Activity Monitor holds 3.8 GB. Bazel is missing on g1-m02 only.

## Open with the user
- When about 45 minutes for the rollout; may a rollback restart the daemon on released machines; Apple Developer membership (only if needed); did a window appear on the hub after 22 December 08:12?
- Did they free 95 GiB on the hub on 24 December at 06:04, and restart g1-m07 on 23 December at 20:20?
- Is Cisco Secure Client needed on the hub? Spotlight: exclude `/Users/Shared/semio-store` in Search Privacy.
- Second project folders on g1-m17 (`~/.l/5312`) and m18 (`~/.l/f252`): whose?
- Who works on g1-m03 (repo control plane in Rust, Android app for the dashboard)? Commands for them: `unread-g1-m03-hub-absent-2026-12-23.md`; folders under `~/.l` there are at risk: `m03-m13-disk-guide-2026-12-23.md`.
- Policy for starting agents on other machines.

## Added at the end of the halt
- The date 27 December for the next binary no longer holds after the stop; the user has been told 27, 28 and 29 December before.
- Staged tests are refused at present because of a problem in a live test settings file (`handover-health-2026-12-24.md`): second fault to fix first.
- No Rust verdict from a worker yet; none of the cargo proofs on m14, m16, m18, m20 reached cargo; the placed Rust files are unchecked. One type error in a placed file: `TiledMapHost/🖊️map-draw/🟦️.ts` (TS2339, from g1-m07).
- The roots list of the saves is final; the disk session has not been told. The same-size comparison: see `handover-recovery-2026-12-24.md`.
- Alarms go only to `~/.local/share/semio/missing-half/stops.log`; nobody is woken by them. The placer is off.
- Coordinator jobs stopped: fleet sampler (`fleet-productivity-sample.py`, 600 s), Bazel loop for g1-m02, alarm for m06 and m13.
- Lowest disks at 08:27: m17 10.1 GiB, m01 12.5, m07 13.5; hub 74.
