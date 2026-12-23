# 🧬️ g1-m14: the pack check that never ends, and sync rounds of minutes (2026-12-23)

Continues `pack-starves-publishing-2026-12-22.md`. Times are CET.

## Measured on g1-m14

- Publishing took 69 to 489 s per loop turn between 13:30 and 15:36 (`slow-turn` events). The check of `pack-f7b79263….pack` (9,189,417,490 bytes) advances 128 MiB per turn, so it needs 69 turns.
- The check went back to the start at about 12:23 and again between 13:15 and 13:23. The pack's modification time is 13:15:16. No daemon restart: the process has run since 10:33.
- The daemon runs native `fb1d489b` (sources of 21 December).
- An 8 s sample at 14:28 shows the main thread in `history_holds` for all of it. That function lists and reads every journal segment, for each path it is asked about.
- One read of the whole journal over NFS takes 20 to 22 s (191 segments, 262 MB).
- The fleet has held this pack since 18 December (put by g1-server, same length).

## Causes

1. **The check starts again.** Git sets the time of a pack whenever it would write an object the pack holds. The check was thrown away on every new time. Which process wrote at 13:15 is not known.
2. **Slow rounds.** `history_holds` reads the journal again per path. The sources replaced it on 22 December, but no newer native has been promoted.

## Changed

- `🧷️packgate/🧾️objectsum`: `pack_turn` keeps the progress and the verdict when only the time changed (same length, same sampled probe). SHA-1 and SHA-256 run over the same bytes; the SHA-256 becomes the name of the blob, so content that changed behind the check is refused by the store. A freshened check that fails is repeated before the pack is condemned.
- `📮️publish`: uses that SHA-256 instead of reading the 9.2 GB a second time in one go, and hands the journal index of the burst guard to the publish pass (one full read less when the guard needed it).
- `🎣️tiers` compiles `objectsum` through `#[path]`, so it declares the hash crate too.
- Cases: `🧷️packgate/🧪️tests/🧬️freshened` (JSON, Rust, and an oracle with hashlib and git); `⚙️engine/🧪️tests`: a pack freshened before every round is published after one reading.

## Found on the way: a bad merge broke the engine for everyone

At 14:32:34 g1-m14 published `⚙️engine/🦀️.rs` as `b96a18c858e7`, an automatic merge with the field `unchecked` declared and initialised twice. Rust refuses that. One copy is removed. The 251 files outside tickets that this daemon had published by 15:32 were compared with their earlier versions; 17 had newly doubled lines, and only this one was a bad merge. The comparison finds doubled lines only, not other merge faults.

The repair was published at 15:42. It keeps the other copy of the field, because a byte-identical older version could have been held back as stale.

## Tests

- `packgate` 10 and `tiers` 38 pass. Engine `scenarios`: 241 pass, 8 fail.
- The 8 also fail, with the same values, on a scratch copy without this change (240 pass). Reported as blocker g1-m14-607; cause not investigated. In one of them, 0 of 150 new files are published, so the next native should not be built before they are understood.
- The new engine test fails on the old code (`[0, 0, 0]` instead of `[0, 0, 1]`) and passes on the new.

## This Mac published nothing from about 18:11 to 19:44

- The daemon made no progress for 1200 s while publishing; its watchdog ended it at 18:10. The new start refused its own binary: "not a sealed one of the store", so it only received.
- The seal is in the store and matches the installed binary. Of the starts in the log, those at 22 Dec 05:58 and 23 Dec 18:11 and 19:34 were refused, those at 23 Dec 02:34, 10:35 and 19:42 accepted, all with the same binary.
- The check reads `v1/bootstrap/code` entry by entry over NFS (about 950 entries, 17 with a seal) and counts every read error as "no seal". Which read fails is not known. A full listing done the same way did see the seal.
- The service was restarted at 19:33 (refused) and 19:41 (accepted). First publish at 19:44:23.
- The current sources repeat the check while the daemon runs; the installed native does not.
- g1-m07, g1-m13 and g1-m20 reported `unsealed` at 19:35 with the same binary. Nothing was changed there.

## Another fault, handled by another session

A loop turn over 120 s counts as waking from sleep and starts the tree walk again. The session "Semio MCP production-ready" changes `🏃️daemon/🦀️.rs` for it.

## Not solved here

- **The running daemon is still the old one.** The `native` stage is held for the whole fleet (`✋️holds/🔣️holds.json`) and the hub promotes natives, so nothing was replaced by hand. Until a new native is promoted, rounds stay slow and the check can start again.
- **About 20 s per round stay** whenever a round needs the journal, because it is read whole each time. Install A has an incremental `JournalIndex`; its owner is away until 27 December.
- A daemon restart still starts the check at byte 0 (progress is in memory only).
- The merge can insert the same line twice when both sides added it in different places. Its cause was not investigated.
