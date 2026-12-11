# Post-crash convergence of g1-m05, 2026-12-11

Crash 2026-12-10 23:49, back 2026-12-11 03:11. Checked 03:20 to 04:30 local. Scripts of this check sit beside this file: `post-crash-compare.mjs`, `post-crash-path-history.mjs`, `state-probe.ts`, `verify-kinds.ts`.

## State of the replica

- The daemon follows (phase run, source worktree). It restarted several times after the reboot (pids 18140, 7276, 25184, 8000, 25552). The watchdog counters `loop-blocked-*` stand at 372, so these restarts are the known load problem, not a crash.
- The checkpoint `state.ckp` (23:38) loaded as source `checkpoint`. State holds about 241k applied files against a folded manifest of 1.05M entries; the apply queue holds about 854k ids. The state is far behind the store.
- The follow cursor is not caught up on one origin. g1-server: cursor segment 904 of head 1370 (about 466 segments, roughly 1.9M events, 13 h of the server journal; it was already behind before the crash). The cursor advances about 1.6 segments per minute against about 0.5 produced, so the catch-up needs about 7 more hours. The other origins are at most 20k events behind (g1-m14 is the largest).
- `converge.json` says `converged` with no items on every beat since 03:19 (the file only judges the fleet fields: code, exclude rules, pending code verdict). It does not judge this backlog.
- g1-m17 had a torn append in its segment 42 (`"base":nul{...` at byte 398706) that blocked all of its later events. The replica quarantined the line by itself at 03:37 (`.cache/f/quarantine/g1-m17.corrupt.jsonl`); the cursor of g1-m17 is past it. The quarantine timer is in memory and restarts with every daemon restart, so under the restart loop it can take long.

## Local work from before the crash

- 97 files changed after 21:00 local. None is all-NUL. 32 files from before 23:50 were copied to `C:\t\precrash-backup-2026-12-11` (outside the repo, not replicated).
- Most were published after the reboot. The rest were still going out (a later comparison shows 322 local files, mostly `.cache` and new ticket files, not yet in the store while the apply backlog holds publishing back behind the fence).
- Files a peer rewrote later with identical old content (`checks-core.mjs`, `command-cost` test, `fem` hub `Cargo.toml`, `inline-interaction...rs`) are safe: the content equals what the state knows, so the local edit is kept and published.
- `reserved/🦀️.rs` (retained-command): both sides edited one doc comment. The peer (g1-server, 02:45Z) was newer, so its content was installed locally; the local variant is in the backup.

## Conflicts and faults since 23:00 (ledger of g1-m05)

- 65 records, 57 of them g1-m14 and 1 g1-m11 content lost to g1-m05. Cause: another agent on this machine removed the `CARGO_BUILD_RUSTC` pins from about 400 ticket scripts at 03:55:49 (see `machine-wide-rustc-admission-2026-12-11.md`). That edit is newer than the m14 and m11 content, so the local side is right. g1-server later re-put the old pinned content for some of these files (for example `COMPLETE-THE-WELL-KNOWN-XLSX-ARTIFACT-AND-EDITOR/claude-*.sh` at 03:28Z); that is a stale re-publish by the server and needs its own look.
- 7 records, g1-m03 and g1-m08 lost to g1-m05 (`COMPLETE-COMPLIANCE-ASSESSMENTS`: `vdi3805-part23-correction-cases.tsv`, three `verify-*.py`, three `.md`). Cause: real bug, see below. The peers' work of 2026-12-10/11 was overwritten at 03:18Z by files from 2026-11-21. Repaired: the peer content (the `base` blob of the stale event) was written back into the seven local files; the stale copies are in `C:\t\precrash-backup-2026-12-11\stale-compliance`. The files publish as ordinary edits once the replica has caught up.
- `faults/`: nothing new since 2026-12-10 06:37. `edit-health.json`: ok (23:29). `lost/`: no new entries from the crash window except the 58 m14 copies of the pin removal.

## Bug fixed at the root (lost work)

Without a state row for a path, `differs()` in `🛬️materialise` always said "local edit". After the crash the state knew a fraction of the manifest, so an old local copy met a newer inbound event, was held back and was published over the peer. Fix: an unknown path is an edit only when its mtime is newer than the wall time of the inbound event (`inboundMs`); otherwise the inbound content wins and the local bytes go to `lost/`. Tests (`🧪️tests/🟦️.ts`): stale copy loses and is kept in lost, newer unknown copy stays. The first fails without the fix. Suite: 78 pass, 4 fail; the 4 are the failures already listed in `crash-durable-applies.md` (relay EPERM twice, `:` filename, `lostFiles` separators). The Rust twin (`⚙️engine/🛬️follow`) was not changed or run.

Second bug: `verify --json` refused every report that held a drift entry without an expected side (`.git/index`): `drift/6/expected must be string`, so `--json` never printed. `driftEntryV1` now leaves unknown sides out; test added and passing.

## Verify

Text mode (03:44): drift on 549,748 of 389,032 shared paths. Almost all are `state differs` (state older than the manifest, the backlog above). In the first 1,000 sorted entries: 6 state, 33 content, 961 missing-local (`.git/objects/*`, still queued; the bulk class applies a limited number per round). Torn: none. The independent oracle (`🧪️tests/🐍️.py compare S:/ C:/semio`) was started at 04:17 and had not finished.

## Code

The daemon ran code d606f1f9 from 2026-12-10 10:52Z (it contains `⚓️durable`). Fleet digests differ per machine because each machine seals its own tree, so there is no single expected digest; the fleet verdict (`converge.json`) reports no difference. After the fixes above the daemon was restarted the documented way (killed the pid in `daemon.lock`, the task respawned it) and now runs 7cdf5b3b. Both fixes live in the shared worktree and replicate to the fleet.

## Actions

1. 04:08 sync switched off (`sync --off`) to stop the stale publication, 04:17 on, 04:18 off again, 04:24 on after the fix and the restart. The machine published nothing in the off windows.
2. After sync on: 8 minutes of watching, no new held-back event, no new conflict record, own head moving normally.

## Open

- g1-server stream backlog, about 7 h at the current rate.
- g1-server re-publishes old content over newer local edits (pin removal files).
- The `corruptSince` quarantine timer should survive a restart.
- The Rust twin of the `differs` fix.
- The semio MCP server (ticket tools) timed out, so the ticket was not reopened or closed through it.

## Follow-up after the coordinator message (04:30 to 04:55)

- **Rust twin, parity.** `⚙️engine/🛬️follow/🦀️.rs`: `differs` takes `inbound_ms`; a path with no state row is an edit only when its mtime is newer than the hlc wall time of the inbound event, otherwise the old bytes go to lost and the inbound content is installed (same rule as `differs` in `🛬️materialise`). Remove, link and ancestor calls pass `None` (unchanged). Tests: two language-agnostic scenarios appended to `⚙️engine/🧪️tests/🧫️fixtures/🌐️scenarios.json` ("unknown path older than the inbound event" and "newer than the inbound event"), played by the TypeScript engine test, the Rust test and the Python reference model (`⚙️engine/🧪️tests/🐍️.py` now models the rule). Results on g1-m05: Rust 21 pass, 1 fail where the failure is the existing symbolic-link scenario (Windows) that stops the loop before the new scenarios; with the new env filter `SEMIO_SCENARIO="state does not know"` both new scenarios pass, and the stale one fails when the rule is switched off. TypeScript engine suite: 21 pass, 13 fail before and after (14 before the fix with the stale scenario failing): the 13 are Windows (executable bit, a publish count after a hold-back, symlink); I also fixed its `\` separator in `tree()` and `lostOf()`, which had failed every scenario. Cargo built in lane `C:\t\rp` (-j 3, one cargo), through a synthetic workspace `C:\t\rpw` of junctions, because the root `Cargo.toml` names a member (`mcp/🛡️front`) that this machine does not have yet (apply backlog). The engine also needed `⚙️engine/🚧️faults/🦀️.rs` at the store version (a peer's `resolve_publish_held`, not yet applied here); I installed exactly the store blob, which equals what the replica will apply.
- **The `.git/index` verify fix has no Rust counterpart:** the Rust twin has no `verify` and no `VerifyReport` (`🧮️operations/🦀️.rs` holds fold, snapshot and compact only). The closed schema is shared; the test stays in TypeScript.
- **Pins.** I restored the pinned content (`CARGO_BUILD_RUSTC`, `--config build.rustc`) in 167 files that this machine had published without it (the base blob of its own stale-pin-removal event) and in 190 more touched files (newest store version that holds a pin); 22 of the touched files have no pinned version anywhere in the store and stay as they are. The local files now hold the pinned versions, so they publish as ordinary edits, and the removal is not published again. The g1-server republication of pinned content is left alone.
- **Conflicts since sync on (04:24).** 241 records. Losers g1-server (148) and g1-m11 (38) are the pinned content that lost to the local removal before it was reverted; from 04:40 on the local side holds the pins. Three records, g1-m03 lost to g1-m05 (`GET-FEM-PLUGIN-WORKING-END-TO-END/matrix-v3/lib.mjs`, `checks-core.mjs`, `fem-wasm-pipeline.sh`): both machines edited the same FEM harness files independently (m03 at 02:57Z, local at 21:10Z), the local edit stays by the existing rule and the m03 copies are in `.cache/f/lost/17969578575*-g1-m03/` and retrievable with `conflicts --show`. A three-way merge (`git merge-file`, outside the repo) conflicts (1 hunk in lib.mjs, 12 in checks-core.mjs), so it is left to the FEM owner.
- **Seven restored peer files:** published at 03:28:54Z with the peers' content (m05 events on all seven).
- **Backlog.** Cursor of g1-server: segment 904 at 03:30Z, 994 at 03:52Z, 998 at 03:54Z, head 1376. That is about 3.9 segments per minute against about 0.5 produced, 378 segments behind, so the apply drains in about 110 minutes if the rate holds. Held-back count and new conflicts of the stale kind (local older than the inbound event): none after the fix except the m03 case above, where the local side was a state-known edit. The daemon runs the first version of the `differs` fix; the Rust, the second scenario and the verify fix did not change the TypeScript daemon.

NOT CONVERGED: converge.json says converged and the backlog drains steadily (g1-server cursor 998 of 1376 at 04:55, about 110 min to go); the report needs one more check once it reaches the head.
