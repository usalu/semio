# 🔁 Why the hub sends received texts again (read only, 1 January 2027)

Scope: the hub (`g1-server`), journals from 31 December 00:00 to 1 January 06:30. No build, no git change, no landing, nothing ended. Read: journals, the hub's rollback folders, the live tree (`stat`, `sha256`), and the sync's publish module (`🔄️engine-refresh/📮️publish/🦀️.rs`) by grep and line ranges.

Files made here: `received-sent-again-detail.py` (every case with second, origin, path, set size, base, seconds after the first send), `match-landings.py` (matches each case against the rollback folders), `path-history.py` (journal history of one path). Outputs: `🗑️generated/detail.txt`, `🗑️generated/match.txt`.

## Read (measured)

| Measure | Value |
|---|---|
| Hub cases since 31 Dec 00:00 (same sha as a text another origin sent first, unchanged base) | 2,346 |
| Other Macs, same window | 13 |
| Hub bursts (same second) | 161; 101 of them with 5 or more cases, holding 2,244 cases (96%) |
| Hub cases of kind "again" (previous entry of the path already had the same sha) | 2,321 (98.9%) |
| Hub "over newer" (a newer text of another origin lost) | 1 in this window: 31 Dec 19:13:18, five paths in one set, one of them `🧰️…/📥️lifted/🔄️sync/📦️packages/🦀️rust/Cargo.toml`, first sent by g1-m16 3,247 s earlier |
| Unique repeated paths (hub) | 726 |
| Hub cases whose path sits in a rollback folder of a landing within 120 s | 22 of 2,346 (about 1%) |
| Rollback folders dated 31 Dec to 1 Jan | 180 |
| Live mtime of 12 repeated files in the 06:11:00 burst (sent then) | 22 to 25 December; ctime equals mtime; nlink 1. No write at 31 December |
| Same path, same sha, same base, sent again and again (`🧩️puzzle/🗿️artifacts/🧊️3d/Cargo.toml`: sha 8ab7b805, base 7dc2f722) | about 25 times from 27 Dec 00:19 to 1 Jan 05:13; live file unchanged since 23 Dec 21:52 |
| Spacing inside a run | 31 Dec 06:11:00, 06:11:01, 06:16:42, 06:22:39, 06:28:13, 06:28:18, 06:37:55, 06:42:22, 06:47:44, 06:53:07: about 5 to 6 minutes apart. The same cadence 13:20 to 14:41 |

The `seconds after` column measures from the earliest journal entry of that sha, which is often 6 to 8 days old. It is not the time from the last send.

## Landings beside the bursts

| Burst (hub, 31 Dec) | Cases | Landing rollback folders close by | Does the landing hold the repeated path? |
|---|---|---|---|
| 02:02:39 to 02:18:42 | 38, 31, 20, 33 | 02:12:47 `a-repair-does-not-wait…`, 02:21:25 `a-call-that-cannot-be-served…` | no |
| 04:31:28 to 04:57:55 | 45, 45, 48, 48, 5, 8 | 04:42:01, 04:43:01 | no |
| 06:11:00 to 06:16:42 | 38, 24, 44 | 06:06:39, 06:13:40, 06:16:35, 06:16:40, 06:16:52 | no (0 of the 62 lines of this second are in a landing) |
| 06:22:39 to 06:53:07 | 28, 29, 14, 34, 16, 28, 33, 38 | 06:27:18, 06:31:42, 06:37:40, 06:58:49 | no |
| 13:20 to 14:41 | about 10 bursts of 8 to 35 | many landings 13:37 to 15:35 | no (sampled) |
| 19:13:18 | 5 (4 again, 1 over newer) | 19:13:12 `a-mesh-call-starts-at-the-door-landing-2` (2 files) | no |

A landing's rollback folder holds every existing file of its stage, also a file whose text is already live (`apply-stage.py` writes every stage file without `--resume`, the `done` set is empty). So a repeated path that was part of a landing would have a rollback copy. Only 22 cases do. Landings coincide in time with the bursts; they do not carry the repeated texts.

## What the publish code does (`🔁️replica/🔄️engine-refresh/📮️publish/🦀️.rs`)

- Line 423: `recorded` is the sha of the path's stored entry (`self.files`, a `Known`).
- Lines 574 to 575: `base = recorded` unless the entry is `unverified`; a `reasserted` row may replace it.
- Lines 457 to 459 and 488 to 535: after a publish the stored entry is set to the new sha (`updates.push(Known { … })`).
- Line 584 onward: `blind_put_verdict` and `manifest_head` decide "adopt" (no send) when the manifest head already has this sha. A send happens when the manifest head is missing or differs.

So a send of a path with an unchanged sha and an old base means: the stored entry of the path still names the old sha, and the manifest head does not have the sha either. The first `updates` for that send were not persisted, or a later pass reloaded an older row.

## Candidates

1. **Likely, explains about 99% of the hub cases by shape (2,321 "again").** The hub's own publish rounds (about every 5 to 6 minutes while running, up to 50 paths a round) re-send paths whose stored entry still names an old sha. The same sha and base come back for days with the live file unchanged. Consistent with: the evidence of live mtimes, the repeated pairs, the round cadence. Not proven: which step on the hub does not keep the updated entry. Why only the hub: open. Other Macs absorb others' heads into their own entry, the hub's entries stay old.
2. **Less likely, explains the few over-newer cases (1 here) and the timing next to landings.** Landings on the hub start within seconds of some bursts (19:13:12 to 19:13:18). But the repeated paths are not the landed files (22 of 2,346), and the sampled files were not written at all. So landings are at most a trigger, not the source of the texts.

Not explained by the evidence: why the rounds run only on the hub; which persistence step loses the entry.

## Can it be stopped today without a new program?

- Not shown. Neither candidate has a verified switch that I can name. The only hub-side stop I found is the hub's sync daemon (`.cache/daemon.lock`). That also stops the hub's relay of others' texts and is a decision for the user.
- Stop-worthy, per the rules: a re-sent text over a newer one (31 Dec 19:13:18, 5 paths, base older than the head). I report it and did not touch it.

## Not checked

- No run of the sync, no test, no cargo (rules).
- Settle and arrival logs: their folders hold no dated log from 31 Dec; I did not find the logs the brief names.
- `.cache/f/groups/events.jsonl` (last written 31 Dec 17:05): not read in detail.
- The `⚙️engine/🦀️.rs` path named in the brief is not where I found the base logic; the publish module was enough.
- The remaining 500 or so rollback folders were not read (their names and times only, 31 Dec and 1 Jan).
