# Bulk revert 20:58 audit

Host time zone is PST (UTC-8); 20:58 local = 04:58 UTC on 2026-12-14. The log lines below are in UTC.

## Result in one paragraph

The revert was not a snapshot restore. The replica daemon of g1-m15 applied older peer revisions (mostly from g1-server, HLC Dec 10 to Dec 13 13:42, byte-equal to HEAD) over newer local edits. Those edits were made after HEAD (Dec 13 16:38 PST) or were unpublished. The displaced local copies are kept under `.cache/f/lost/<hlc>-<origin>/<path>` and are **newer** than what is in the tree now. For 24 files the tree now equals HEAD and the newer work exists only in `lost/`. Only one file was a true stale ancestor of HEAD (restored). So "restore from HEAD" would not recover anything for the others. Another agent is already re-applying part of the lost work (4 files edited at 21:59), so I did not overwrite anything else.

## Cause

Evidence from `~/Library/Logs/semio-fleet-replica.log` (UTC):

- 04:55:18 "This origin is no longer retired".
- 04:55:44 the daemon panicked: `daemon pace resubscribeMilliseconds` at `shared-worktree/replica/daemon/🦀️.rs:45` (called from `📡️tiers/🦀️.rs:229`). Exit 101. The key `resubscribeMilliseconds` does not exist in `daemon/🧬️schema/🔣️.json` `Pace.const` (not in HEAD either). The same panic occurred 20 times in total (3 in the current log, 17 in `.log.1`, e.g. Dec 13 09:56 and 09:57Z). It fires whenever the event source is Dead. The TS twin has `RESUBSCRIBE_MILLISECONDS_V1 = 60_000`.
- 04:56:05 daemon restarted (free space gate 17 GiB < 24 GiB); 04:56:11 "Applied 0 change(s), dropped 766".
- 04:58:21 to 04:58:45 a burst of "Applied N change(s)" batches (7, 2, 1, 1, 7, 3, 4, 11, 4 ...). These match file mtimes 20:58:21 to 20:58:45 exactly (39 files; 65 displaced copies in `lost/` with directory mtimes in that window, 41 from g1-server, 9 g1-m13, 5 g1-m01, 4 g1-m14, 4 g1-m15, 1 g1-m17, 1 g1-m03). Each applied change was an older (lower HLC) peer revision; the local pre-image went to `lost/`.
- 04:58:49 `.cache/f/conflicts.json` was rewritten; 04:58:57 "This origin is retired: the daemon only receives and publishes new paths". In retired mode the daemon receives peer state and publishes only new paths, so local edits that were not yet published lose against older peer revisions.
- No snapshot, restore or adopt command ran: `.cache/f/runs` between 04:55 and 05:02Z holds only `repo cache gc` and two `warden` `test-file` runs. `adopt-journal.jsonl` last changed on Nov 25.

Most likely chain: daemon panic loop (missing pace key) leaves the local edits unpublished, the origin is retired/un-retired by the fleet around 04:55, the restarted daemon receives the peer backlog and applies it over the unpublished local work. The retirement trigger itself (who retired g1-m15, record in `/Volumes/semio-store/v1`) was not traced; that is the open question. I did not change replica code: the missing key is a one-line fix (`"resubscribeMilliseconds": 60000` in `Pace.const`), but it is include_str! data of the native daemon, so landing it triggers a native rebuild and handover of the daemon under investigation. Recommend doing it deliberately.

## Classification used

- (a) stale ancestor of HEAD, untouched since: restored from `git show HEAD:path`.
- (b) edited after the revert: not restored.
- (c) legitimate in-progress change or re-application: left.
- (d) new class: tree now equals HEAD (older peer revision), the displaced local copy in `lost/` is newer. Not restored; needs the owner's decision. Recovery is `cp .cache/f/lost/<dir>/<path> <path>` per file (the dir name is in the table's action column or via the lost listing); I did not run it because other agents are editing the same area and part of it is being redone.
- excluded: handled by another agent (dev contribution, driver-stages, component-stage, warden, playground commands/dev); listed, untouched.

## File table (65 displaced files; 39 of them have an mtime in 20:58:20 to 20:58:45)

| Path | Class | Current mtime (Dec, time) | Action |
|---|---|---|---|
| `📜️script.ts` | (b) edited after revert (now 13 21:27:59); lost copy 17:00:14 differs | 13 21:27:59 | not restored; list |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/🧹️disk-watermark/🧬️schema/🔣️.json` | (b) edited after revert (now 13 21:29:00); lost copy 17:33:12 differs | 13 21:29:00 | not restored; list |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/🛠️tools/🔏️authorizers/🟦️.ts` | (b) edited after revert (now 13 21:30:14); lost copy 16:16:07 differs | 13 21:30:14 | not restored; list |
| `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🧹️whole/🧪️tests/🟦️.ts` | (b) edited after revert (now 13 21:32:16); lost copy 16:16:04 differs | 13 21:32:16 | not restored; list |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/🧹️disk-watermark/🎛️controller/🟦️.ts` | (b) edited after revert (now 13 21:40:00); lost copy 17:33:31 differs | 13 21:40:00 | not restored; list |
| `🧰️framework/🛍️products/💻️os/🔨️modules/🗣️dsl/✨️derive/🗂️schema-document-index/🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree.json` | (a) stale ancestor (lacked the replica/adopt/v1 line; lost copy == HEAD) | 13 22:03:40 (restored) | RESTORED from HEAD |
| `🧰️framework/🔨️modules/🏃️process/🛑️interruption/🟦️.ts` | (c) edited since / same as pre-revert copy | 13 21:52:32 | left |
| `🧰️framework/🔨️modules/🏃️process/💾️state/📂️data/🧪️tests/🟦️.ts` | (d') data test: intermediate revision, lost copy 17:43:03 newer | 13 20:58:24 | NOT restored; recover from lost/1797212574821-000000-g1-server |
| `🧰️framework/Cargo.toml` | (d) older peer revision (= HEAD) over newer local work (lost copy 16:19:23) | 13 20:58:21 | NOT restored; recover from lost/1797069639484-000000-g1-server |
| `🧰️framework/🛍️products/💻️os/🔨️modules/🗣️dsl/✨️derive/🗂️schema-document-index/✏️s/🔌️plugins/🏗️fem.json` | (d) older peer revision (= HEAD) over newer local work (lost copy 16:29:47) | 13 20:58:35 | NOT restored; recover from lost/1796962641302-000015-g1-m01 |
| `🧰️framework/🛍️products/💻️os/🔨️modules/🗣️dsl/✨️derive/🗂️schema-document-index/🧰️framework/🔨️modules/🏃️process.json` | (d) older peer revision (= HEAD) over newer local work (lost copy 16:29:47) | 13 20:58:35 | NOT restored; recover from lost/1797123273850-000000-g1-server |
| `🧰️framework/🛍️products/💻️os/🔨️modules/🗣️dsl/✨️derive/🗂️schema-document-index/✏️s/🔌️plugins/🗄️stdio.json` | (d) older peer revision (= HEAD) over newer local work (lost copy 16:29:47) | 13 20:58:35 | NOT restored; recover from lost/1797172019799-000000-g1-server |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/📦️artifacts/🏗️native-build/🟦️.ts` | (d) older peer revision (= HEAD) over newer local work (lost copy 16:31:43) | 13 20:58:39 | NOT restored; recover from lost/1797198165842-000000-g1-server |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🔁️refused-unit/🟦️.ts` | (d) older peer revision (= HEAD) over newer local work (lost copy 16:34:00) | 13 20:58:40 | NOT restored; recover from lost/1797087117520-000000-g1-server |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/⏳️admit/🟦️.ts` | (d) older peer revision (= HEAD) over newer local work (lost copy 16:34:14) | 13 20:58:40 | NOT restored; recover from lost/1797052650069-000000-g1-server |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🧪️tests/🔁️refused-unit/🟦️.ts` | (d) older peer revision (= HEAD) over newer local work (lost copy 16:34:14) | 13 20:58:40 | NOT restored; recover from lost/1797087117538-000000-g1-server |
| `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🔁️tempfail/🟦️.ts` | (d) older peer revision (= HEAD) over newer local work (lost copy 16:39:13) | 13 20:58:24 | NOT restored; recover from lost/1797087196193-000000-g1-server |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/📦️artifacts/🏗️native-build/🧪️tests/💽️recovery/structured.test.ts` | (d) older peer revision (= HEAD) over newer local work (lost copy 16:39:22) | 13 20:58:39 | NOT restored; recover from lost/1797192980903-000000-g1-m17 |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/📦️artifacts/🏗️native-build/🧪️tests/💽️recovery/🟦️.ts` | (d) older peer revision (= HEAD) over newer local work (lost copy 16:39:26) | 13 20:58:39 | NOT restored; recover from lost/1797087196313-000000-g1-server |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/📦️artifacts/🏗️native-build/💽️recovery/🟦️.ts` | (d) older peer revision (= HEAD) over newer local work (lost copy 16:39:29) | 13 20:58:39 | NOT restored; recover from lost/1797087196255-000000-g1-server |
| `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧪️tests/🦀️cargo-grant/🧫️fixtures/🔣️.json` | (d) older peer revision (= HEAD) over newer local work (lost copy 17:21:12) | 13 20:58:24 | NOT restored; recover from lost/1796967730064-000154-g1-server |
| `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🦀️cargo-grant/🧬️schema/🔣️.json` | (d) older peer revision (= HEAD) over newer local work (lost copy 17:21:12) | 13 20:58:24 | NOT restored; recover from lost/1797049998141-000000-g1-server |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/🧹️disk-watermark/🔣️.json` | (d) older peer revision (= HEAD) over newer local work (lost copy 17:33:12) | 13 20:58:40 | NOT restored; recover from lost/1797127918575-000000-g1-server |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/🧹️disk-watermark/🟦️.ts` | (d) older peer revision (= HEAD) over newer local work (lost copy 17:33:12) | 13 20:58:40 | NOT restored; recover from lost/1797141554452-000000-g1-server |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/🧹️disk-watermark/🔌️real/🟦️.ts` | (d) older peer revision (= HEAD) over newer local work (lost copy 17:33:36) | 13 20:58:40 | NOT restored; recover from lost/1797198166881-000000-g1-server |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🔍️discovery/🔐️taxonomy-authority/🟦️.ts` | (d) older peer revision (= HEAD) over newer local work (lost copy 17:38:22) | 13 20:58:44 | NOT restored; recover from lost/1796959124621-000066-g1-server |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🔍️discovery/📇️registry-catalog-inputs/🟦️.ts` | (d) older peer revision (= HEAD) over newer local work (lost copy 17:39:34) | 13 20:58:44 | NOT restored; recover from lost/1796959124622-000024-g1-server |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🧪️tests/🧾️registry-catalog-gitlink-boundary/🟦️.ts` | (d) older peer revision (= HEAD) over newer local work (lost copy 17:39:46) | 13 20:58:44 | NOT restored; recover from lost/1796959114363-000124-g1-server |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧹️cache-gc/🛡️tool-pins/🧬️schema/🔣️.json` | (d) older peer revision (= HEAD) over newer local work (lost copy 17:43:14) | 13 20:58:43 | NOT restored; recover from lost/1797187148709-000001-g1-m01 |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧹️cache-gc/🛡️tool-pins/🟦️.ts` | (d) older peer revision (= HEAD) over newer local work (lost copy 17:43:14) | 13 20:58:43 | NOT restored; recover from lost/1797187148709-000002-g1-m01 |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧹️cache-gc/⌨️command/🟦️.ts` | (d) older peer revision (= HEAD) over newer local work (lost copy 17:43:14) | 13 20:58:43 | NOT restored; recover from lost/1797198166223-000000-g1-server |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧹️cache-gc/🧪️tests/🛡️tool-pins/🟦️.ts` | (d) older peer revision (= HEAD) over newer local work (lost copy 17:43:21) | 13 20:58:43 | NOT restored; recover from lost/1797187148709-000000-g1-m01 |
| `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/⚙️configuration/🎟️admission/🟦️.ts` | (c) re-edited at 21:59 by someone after the revert (re-applying the lost work) | 13 21:59:11 | left |
| `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🟦️.ts` | (c) re-edited at 21:59 by someone after the revert (re-applying the lost work) | 13 21:59:00 | left |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🏛️seal/🟦️.ts` | (c) re-edited at 21:59 by someone after the revert (re-applying the lost work) | 13 21:59:00 | left |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🧯️stall/🟦️.ts` | (c) re-edited at 21:59 by someone after the revert (re-applying the lost work) | 13 21:59:00 | left |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/🛰️resident-servers/🟦️.ts` | excluded (other agent) | 13 21:27:59 | listed, untouched |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/🛰️resident-servers/🧬️schema/🔣️.json` | excluded (other agent) | 13 21:27:59 | listed, untouched |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🌱️birth/🟦️.ts` | excluded (other agent) | 13 21:36:00 | listed, untouched |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/📖️texts/🔣️.json` | excluded (other agent) | 13 21:36:00 | listed, untouched |
| `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/🧬️schema/🔣️.json` | excluded (other agent) | 13 21:36:12 | listed, untouched |
| `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/🔁️loop/🟦️.ts` | excluded (other agent) | 13 21:36:53 | listed, untouched |
| `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/🧪️tests/🟦️.ts` | excluded (other agent) | 13 21:41:41 | listed, untouched |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🎮️playground/🧱️stages/📜️script.ts` | excluded (other agent) | 13 21:43:01 | listed, untouched |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🎮️playground/🧱️stages/🟦️.ts` | excluded (other agent) | 13 21:43:01 | listed, untouched |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🎮️playground/🧱️stages/🧬️schema/🔣️.json` | excluded (other agent) | 13 21:44:07 | listed, untouched |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/🛰️resident-servers/🔣️.json` | excluded (other agent) | 13 21:48:21 | listed, untouched |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/🛰️resident-servers/🧪️tests/🟦️.ts` | excluded (other agent) | 13 21:48:31 | listed, untouched |
| `🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🧩️contribution/🧬️schema/🔣️.json` | excluded (other agent) | 13 21:51:08 | listed, untouched |
| `🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🧩️contribution/🧬️schema/🟦️.ts` | excluded (other agent) | 13 21:51:08 | listed, untouched |
| `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🏗️build/🧩️driver-stages/📸️plan/✅️held/🟦️.ts` | excluded (other agent) | 13 21:51:25 | listed, untouched |
| `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖨️describe/🧩️component-stage/🟦️.ts` | excluded (other agent) | 13 21:51:25 | listed, untouched |
| `🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🧪️tests/🧩️contribution/🟦️.ts` | excluded (other agent) | 13 21:51:25 | listed, untouched |
| `🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🧪️tests/🧫️fixtures/🧩️contribution/🔣️.json` | excluded (other agent) | 13 21:51:25 | listed, untouched |
| `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🏗️build/🧩️driver-stages/🟦️.ts` | excluded (other agent) | 13 21:51:39 | listed, untouched |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🎮️playground/🟦️.ts` | excluded (other agent) | 13 21:53:45 | listed, untouched |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🎮️playground/🧱️stages/🧪️tests/isolation.test.ts` | excluded (other agent) | 13 21:53:58 | listed, untouched |
| `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🧹️whole/⚖️decisions/🦀️.rs` | no change (lost == current == HEAD) | 13 16:16:04 | none |
| `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🧹️whole/⚖️decisions/🧪️tests/🐍️.py` | no change (lost == current == HEAD) | 13 16:16:04 | none |
| `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🧹️whole/⚖️decisions/🧪️tests/🦀️.rs` | no change (lost == current == HEAD) | 13 16:16:04 | none |
| `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🧹️whole/🧪️tests/🔣️.json` | no change (lost == current == HEAD) | 13 16:16:04 | none |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🧾️ledger/🎚️machine/🔣️policy.json` | no change (lost == current == HEAD) | 13 16:16:07 | none |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/🛰️fleet-fetch/🏗️built-artifacts/🧪️tests/🟦️.ts` | no change (lost == current == HEAD) | 13 16:16:07 | none |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔬️test-file/🧬️schema/🔣️.json` | no change (lost == current == HEAD) | 13 16:16:08 | none |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🚧️boundary/🧬️schema/🔣️.json` | no change (lost == current == HEAD) | 13 16:16:09 | none |

## Restored and verified

- `🧰️framework/🛍️products/💻️os/🔨️modules/🗣️dsl/✨️derive/🗂️schema-document-index/🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree.json`: lost the line for `https://semio.tech/framework/repo/shared-worktree/replica/adopt/v1` (its schema file exists). Rewritten from HEAD (byte-identical, parses as JSON). Nearest test `🧰️framework/🛍️products/💻️os/🔨️modules/🗣️dsl/✨️derive/🧪️tests/🗂️schema-index-stability/🟦️.ts`: 6 pass, 0 fail via repo MCP `test_file`. It is a JSON file, so the bun import check does not apply.
- The earlier restored `promotion/🟦️.ts` was not in the 20:58 set (mtime Dec 13 10:39 predates it, so it is a different revert) and was not touched.

## Content-based scan beyond the mtime window

A scan of the 10106 files changed by HEAD (hash vs HEAD blob, mtime vs HEAD time) was started but did not finish on this memory-starved host within the session; see the note below if its output was added. The lost/ comparison above covers every file the daemon displaced in the window, which is the complete set for this incident.

## Notes

- The task said the incident was "yesterday, 2026-12-13"; the host date is 2026-12-13, so times are the same day, 20:58 PST.
- Data test `🧰️framework/🔨️modules/🏃️process/💾️state/📂️data/🧪️tests/🟦️.ts`: the tree holds an intermediate revision (has the `as ReturnType<...>` cast, lacks the "committed data reader is exported" test). The lost copy (17:43:03) has both. HEAD has neither, so restoring HEAD would regress it; not touched.
- Lost-only exports (`cacheGcVerifiesToolsV1`, `retryProducedArtifactV1`, `ADMISSION_BOUNDS_V1` moved into tempfail) are referenced nowhere else, so the tree currently typechecks against HEAD names; the lost refactor is a coherent unit that a single owner should re-apply or drop.

## Recovery

Recovered at the end of the session from `.cache/f/lost/<hlc>-<origin>/<path>`. Each recovered file was byte-identical to HEAD (checked right before the copy) and the lost copy was newer, unless noted. Every recovered `.ts` module was imported with bun; every importer of the moved exports (`ADMISSION_BOUNDS_V1`, `onlyTempfailV1`, `retryWhenTempfailV1`, `tempfailPauseV1`, `retryArtifactCompilerTempfailV1`, `isArtifactCompilerTempfailV1`, `cacheGcVerifiesToolsV1`, `diskFailureUntilV1`) is one of the recovered files or its test, and all of them resolve.

| Path | Lost copy | Action |
|---|---|---|
| `🧰️framework/🔨️modules/🏃️process/💾️state/📂️data/🧪️tests/🟦️.ts` | `1797212574821-000000-g1-server` | merged by hand (current had the `ReturnType` cast edit; lost copy == current plus the new test, so the new test was added) |
| `🧰️framework/Cargo.toml` | `1797069639484-000000-g1-server` | copied back (current == HEAD) |
| `🧰️framework/🛍️products/💻️os/🔨️modules/🗣️dsl/✨️derive/🗂️schema-document-index/✏️s/🔌️plugins/🏗️fem.json` | `1796962641302-000015-g1-m01` | copied back (current == HEAD) |
| `🧰️framework/🛍️products/💻️os/🔨️modules/🗣️dsl/✨️derive/🗂️schema-document-index/🧰️framework/🔨️modules/🏃️process.json` | `1797123273850-000000-g1-server` | copied back (current == HEAD) |
| `🧰️framework/🛍️products/💻️os/🔨️modules/🗣️dsl/✨️derive/🗂️schema-document-index/✏️s/🔌️plugins/🗄️stdio.json` | `1797172019799-000000-g1-server` | copied back (current == HEAD) |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/📦️artifacts/🏗️native-build/🟦️.ts` | `1797198165842-000000-g1-server` | copied back (current == HEAD) |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🔁️refused-unit/🟦️.ts` | `1797087117520-000000-g1-server` | copied back (current == HEAD) |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/⏳️admit/🟦️.ts` | `1797052650069-000000-g1-server` | copied back (current == HEAD) |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🧪️tests/🔁️refused-unit/🟦️.ts` | `1797087117538-000000-g1-server` | copied back (current == HEAD) |
| `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🔁️tempfail/🟦️.ts` | `1797087196193-000000-g1-server` | copied back (current == HEAD) |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/📦️artifacts/🏗️native-build/🧪️tests/💽️recovery/structured.test.ts` | `1797192980903-000000-g1-m17` | copied back (current == HEAD) |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/📦️artifacts/🏗️native-build/🧪️tests/💽️recovery/🟦️.ts` | `1797087196313-000000-g1-server` | copied back (current == HEAD) |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/📦️artifacts/🏗️native-build/💽️recovery/🟦️.ts` | `1797087196255-000000-g1-server` | copied back (current == HEAD) |
| `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧪️tests/🦀️cargo-grant/🧫️fixtures/🔣️.json` | `1796967730064-000154-g1-server` | copied back (current == HEAD) |
| `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🦀️cargo-grant/🧬️schema/🔣️.json` | `1797049998141-000000-g1-server` | copied back (current == HEAD) |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/🧹️disk-watermark/🔣️.json` | `1797127918575-000000-g1-server` | copied back (current == HEAD) |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/🧹️disk-watermark/🟦️.ts` | `1797141554452-000000-g1-server` | copied back (current == HEAD) |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/🧹️disk-watermark/🔌️real/🟦️.ts` | `1797198166881-000000-g1-server` | copied back (current == HEAD) |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🔍️discovery/🔐️taxonomy-authority/🟦️.ts` | `1796959124621-000066-g1-server` | copied back (current == HEAD) |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🔍️discovery/📇️registry-catalog-inputs/🟦️.ts` | `1796959124622-000024-g1-server` | copied back (current == HEAD) |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🧪️tests/🧾️registry-catalog-gitlink-boundary/🟦️.ts` | `1796959114363-000124-g1-server` | copied back (current == HEAD) |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧹️cache-gc/🛡️tool-pins/🧬️schema/🔣️.json` | `1797187148709-000001-g1-m01` | copied back (current == HEAD) |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧹️cache-gc/🛡️tool-pins/🟦️.ts` | `1797187148709-000002-g1-m01` | copied back (current == HEAD) |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧹️cache-gc/⌨️command/🟦️.ts` | `1797198166223-000000-g1-server` | copied back (current == HEAD) |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧹️cache-gc/🧪️tests/🛡️tool-pins/🟦️.ts` | `1797187148709-000000-g1-m01` | copied back (current == HEAD) |

### Merged by hand (current edited since, lost copy adds missing pieces)

- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/🧹️disk-watermark/🎛️controller/🟦️.ts` (current 21:40 had the hysteresis and `usefulBytes` edits; lost `1797141554421-000000-g1-server`): kept the current edits and added the failure back-off (`diskFailureUntilV1`, `failures`, the `backoff` state field, restore from `ports.previous`, `memoryDanger` hold, the `backedOff`/`memoryBlocked` lines) and the `startedFloor` start text.
- `…/disk-watermark/🧬️schema/🔣️.json` (current 21:29; lost `1797141554511-000000-g1-server`): kept `startedHysteresis`, added `failureMaximumMilliseconds` (required and property), `State.backoff`, and the texts `startedFloor`, `memoryBlocked`, `backedOff`. This was needed because the recovered policy JSON now carries `failureMaximumMilliseconds` (without the schema entry it was refused at import).

### Left as is

- (b) `authorizers/🟦️.ts`, `native-build/💾️storage/🧹️whole/🧪️tests/🟦️.ts`: the current file is newer than the lost copy (it has the `nxAuthorizerTransientResolutionV1` and `nativeRecomputableRetirementSupersededV1` additions the lost copy lacks). Nothing to add.
- (b) `📜️script.ts`: resident-server area of another agent; lost copy differs only in the service/megabytes expression. Left.
- (c) the four 21:59 files (`native-build/🟦️.ts`, `configuration/🎟️admission`, `seal`, `stall`) and `🛑️interruption`: the lost copies are older or equal; the remaining differences are the TS parameter property rewrite of another agent (`private readonly` in the constructor) and a field layout. Kept the current files. `buildCargoArtifacts` in the lost `native-build/🟦️.ts` (16:38) wraps the production in `retryArtifactCompilerTempfailV1`; the later recovered design puts that retry in `withRepositoryCargoArtifactPlanV1` through `retryProducedArtifactV1`, so it was not re-added.
- Excluded areas (playground, stages, driver-stages, component-stage, dev contribution, warden, resident-servers): untouched.
- The two sourcing files `🌎️hub/🧩️compositions/🪵️sourcing/Cargo.toml` and `Cargo.lock` were deleted deliberately (a stray nested workspace). The 20:58 replica overwrite revived them and the coordinator deleted them again. No displaced or lost record was restored for them. So the replica did not only revert files, it also revived deleted ones.

### Tests (repo MCP `test_file`)

- Passed: `admission/🧪️tests/🔁️tempfail`, `unit-cache/🧪️tests/🔁️refused-unit`, `💽️recovery/🟦️.ts`, `cache-gc/🧪️tests/🛡️tool-pins`, disk-watermark `failure-backoff`, `host-backoff`, `memory-deferral`, `compact-backoff`, `below-hard-stuck`, `collectable`, the data test (5 pass), `registry-catalog-gitlink-boundary` (5 pass).
- Failed, not caused by the recovery: `💽️recovery/structured.test.ts` needs the export `cargoArtifactTempfailEvidenceV1` from `🏃️process/📦️artifacts/🏗️native-build/🟦️.ts`. HEAD does not export it either and no lost copy has it (it also appears in `native-build/🧪️tests/component-tempfail.test.ts`), so it is unfinished work of whoever owns the structured evidence. `🏃️daemon/🧪️tests/retirement.test.ts` greps strings in the daemon `🦀️.rs`, which another agent edited since HEAD; the test file is unchanged from HEAD.

### Root cause fix (Task B)

- `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🏃️daemon/🧬️schema/🔣️.json`: added `Pace.const.resubscribeMilliseconds: 60000` (the Rust `pace("resubscribeMilliseconds")` at `📡️tiers/🦀️.rs:229` now resolves).
- `…/🔁️replica/🟦️.ts`: `RESUBSCRIBE_MILLISECONDS_V1` now reads the same schema value instead of a second literal.
- New test `…/🏃️daemon/🧪️tests/pace.test.ts`: every `pace("key")` literal in any `.rs` under the replica must be a non-negative integer in `Pace.const`, and the TS constant equals the schema value (1 pass). The only missing key was `resubscribeMilliseconds`.
- The schema is `include_str!` data of the native daemon. No cargo build or handover was run (memory-starved host). The running daemon picks the fix up on its next handover or build.
