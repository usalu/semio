# 🛰️ Fleet `no-cut` and the stuck replica on g1-m10 (2026-12-22)

Times are local (CET). The replica log prints UTC.

## ❌️ Failures and open points

- **Still broken on this Mac.** The one fleet call at 18:10 (`…/🧮️geometry/🌟️generators/🧪️tests/🔬️unit/🟦️.ts`, worker `any`) ended with `no-cut`; the cut was about 890 s old. Run `20261222T171001073Z-36190-o6pous`.
- **None of the Rust changes is compiled or run.** The seven edited `.rs` files only parse (`rustc -Zparse-crate-root-only`). The TypeScript edit was not run.
- They reach this Mac only as a newly built and sealed replica binary. Nothing was restarted.
- **Check these draw and renderer files.** The replica judged newer local edits stale and put the head back; the local bytes are under `.cache/f/lost/`, rows in `.cache/f/lost/stale-writes.jsonl` with head origin g1-m10:
  - 17:44 `✏️s/…/🖍️drawing/…/🧬️schema/🎬️scene/🔤️text/🧪️tests/🦀️.rs`
  - 17:44 `🧰️framework/…/🧱️elements/📐️Canvas2dHost/🟦️.tsx`
  - 17:55 `✏️s/…/🖍️drawing/…/🧬️schema/🎬️scene/🧵️mounted/🦀️.rs`
- Each slice appends its own events and its own change set, so a large batch now reaches peers in parts. Before, one pass was one set.
- The TypeScript replica daemon has no twin of the slicing. No language-neutral fixture was added for it.

## ❌️ Update 22:45: fleet runs refused with code 14

- **Still not usable from here.** The call at 22:43 ended `no-cut` again (run `20261222T214319724Z-1373-u48u46`).
- The fix below is not tested and reaches the CLI only after the sealed implementation is promoted.

**Run `…94349-6qbts7` (22:40), proven:**

- Code 14 is not a transport failure. The scheduler answers it itself (`🗓️scheduler/🟦️.ts`, `FAILED_BACK("No other machine can take the action")`).
- The scheduler answers (`remote-execution status`: reachable, 18 workers, started 22:05). Most workers advertise `semio-serving=recovery`; `placementServesV1` then gives them only `tools` and `doctor`.
- A worker does that while its new implementation is not promoted. `v1/origins/*/serving.json` at 22:42: 4 of 17 serving (g1-m07, m10, m14, m20); the rest "promoting", mostly for 0 s. g1-m10 is the requester and excluded.
- The client chose its pinned workers without reading that verdict, so each pin could be one that only takes repairs.

**Suspected:** promotion keeps restarting because build sources under `🦑️repo/🔨️modules` change continuously (113 source files changed between 22:10 and 22:43). g1-m20 also reports that the live tree could not be promoted there.

**"The fleet store could not be read":** single workers answer (`fleet why-not-ready g1-m10`), only the query over all workers fails. The mount is present and readable. Suspected: its time budget on the slow store; not proven.

**Change:** the requester skips workers whose fresh verdict says they do not serve, except for recovery jobs (`checkoutPeerTakesV1`, `🧭️replica/🪪️eligibility`, fixture `🧪️serving.json`, test `serving.test.ts`). Written and parsed, not run. It helps only while some other worker serves.

## ❌️ Update 19:05: own edits reverted, and the merge

- **The running binary still reverts newer own edits.** The fix below is in the source only.
- install-8 (another agent) is building with the merged `publish.rs`. Its result is not known here.
- Everything added after 18:00 is syntax-parsed only (`rustc -Zparse-crate-root-only`); no TypeScript was checked.

### Own edits judged stale (proven)

`.cache/f/health.json` gives the reason: "content X predates its base Y". The test compares the file's mtime with the `hlc` of the own put, which is minted when the blob reaches the store, not when the content was read. After a long turn the continuity proof is reset, so the newer edit is replaced by the older head. 22 rows with head and loser from g1-m10 in three hours.

Rule now in the code (`own_successor`): if the head is this origin's put and no journal ever held the content, it is never stale; it becomes the next put on that head, whatever its mtime or recorded base. Content that is an earlier version stays subject to every stale rule. Each set-aside file is announced at once (`daemon.replaced`). With the sliced pass, puts are minted within seconds of the read, and a file that changes after the batch was judged waits for the next round. A journal compacted past a version would no longer call that version earlier.

### Merge

`publish.rs` = the sliced pass + the own-edit rule + the git question by path (`Touched.complete`) and late blob upload from g1-m20 + `content_order`. The git answer kept in a round remembers what was asked; a path it did not name is asked again (`asked_history`). Also written here: `engine` (`unchecked`), `engine-history` and `tiers` from g1-m20; `daemon` merged with g1-server's 256-path window (the burst guard now judges that window, not the whole pending set, as the fleet head does); the replica and git TypeScript and two fixtures from g1-server.

Tests written, not run: `newer_local_work_over_a_later_minted_own_head_is_published_and_an_old_checkout_is_not`, `a_path_the_kept_git_question_did_not_name_is_asked_again`.

## Cause (proven)

`no-cut` means `.cache/f/replica-cut.json` is older than 30 s. The client is right to refuse.

The native replica daemon (pid 1006) is one loop, and it wrote the cut once per turn. Turns take minutes:

| turn ended | turn | `publish` | `hot` |
|---|---|---|---|
| 17:16:55 | 115 s | 99 s | |
| 17:28:08 | 308 s | 279 s | |
| 17:36:04 | 477 s | 309 s | 140 s |
| 17:44:07 | 483 s | 455 s | |
| 17:55:25 | 678 s | 657 s | |

- `publish` passed the whole pending set to one call. `sample 1006`: 3811 of 3821 samples in `publish_pass` → `store_blob`, waiting on the NFS store.
- Incoming changes are applied only between publish passes, which is why this Mac receives late.
- After every long turn the loop also logged `resumed (gap)`, which resets the continuity proof that the stale-file rules use.

## The publish set and why it never empties

From the own journal segment 30 (copied, read only) and `.cache/f/unpublished-edits.jsonl`:

- Since the daemon start at 16:39: 697 events on 348 paths. All are source files. **No** event repeats unchanged content, and **no** generated, cache or `node_modules` path is published.
- The set never empties because held paths return to it every pass (`touched = done.retry`).
- The ledger names 439 unpublished paths, 433 of them `held-back`. 256 have been held since 12-20, together 81 MB, mostly lock files, `📋️build-owners.json` and blocker journals where another origin's head wins.
- Proven by the sample: much of the pass stages blobs the store already has and then deletes the staged copy.
- Suspected, not proven: the 81 MB of old held paths are among those staged again each pass. The reason each path is held is not recorded in the ledger.

## Store measurement (from g1-m10, 18:05, load 17)

Probe files were created in a new folder under the store's `v1/tmp` and removed again; nothing else was touched.

| operation | median | max |
|---|---|---|
| create 4 KiB + `fchmod` + close | 626 ms | 2473 ms |
| rename | 519 ms | 5269 ms |
| stat (existing) | 375 ms | 2379 ms |
| unlink | 326 ms | 1357 ms |
| set mtime | 262 ms | 1751 ms |
| stat (missing) | 203 ms | 895 ms |
| stat of older blobs | 69 ms | 1347 ms |

- `mkdir`: 1.0 s. Sequential write with `fsync`, 16 MiB: 13 MiB/s.
- Reading many small existing blobs: 0.2 MiB took longer than 20 s.
- Ping to the server: 4.5 ms average, 19 ms maximum. The network is not the delay; the server answers metadata operations slowly. Its volume is 97 % full (31 GB free). Why it is slow was not examined: nothing was run on the server.

## Changes

1. **Cut stays fresh.** `LiveCut::beat` re-stamps the applied cursors (they do not move during a publish pass) on each per-file step mark; a hung store operation stops the marks.
2. **Publish pass bounded to 2 s** (`publishSliceMilliseconds`), then follow and hot run, then it continues. Walk and hot chunks use the same bound.
   - Invariant: the burst guard judges the **whole** batch before its first file. A path is published only while its file (mtime, length) and manifest head are the ones it was judged with; otherwise it waits for the next round.
   - Deletions run only in the slice that ends the batch, so the delete breaker judges all of them together.
   - Burst verdicts are kept in `.cache/f/publish-burst.json`, so a restart between slices cannot drop the batch below the guard's threshold.
3. **Fewer store operations.** A source without a known hash is hashed locally first (before: only from 64 MiB), so content the store holds costs a stat and an mtime update instead of create, write, `fchmod` and unlink. Temp file plus rename stays for new content. Rust and TypeScript.
4. **Tests (written, not run).**
   - `a_publish_pass_longer_than_the_freshness_bound_keeps_the_live_cut_fresh_between_its_files` (daemon).
   - `a_burst_published_in_slices_across_a_restart_and_an_edit_stays_held_as_a_whole` (engine).

## Needed next

1. `repo test-rust` for the replica engine, engine-refresh, daemon and journal crates, plus the journal TypeScript tests, once the compile gate works.
2. Seal a new replica binary and hand it over.
3. On the store server (`192.168.178.70`): free space and find out why metadata operations take hundreds of milliseconds. This also limits every other machine that uses it.
4. Until the new binary runs, a fleet call can only succeed within 30 s after a loop turn ends. Restarting the current binary helps only until the next long pass.
5. Separate: find why 256 paths have been held for two days.

## Update 23 Dec 03:40: replica test run 1 (11 failures), fixes not yet run

Open / not proven first:
- Nothing below is compiled or tested. All edited files only pass `rustc -Zparse-crate-root-only`.
- `a_burst_published_in_slices…` (my test) is unexplained; only its assertion message was widened to print the slice report.
- git `the_spelling_check…`: code unchanged since 20 Dec; the case-folding probe returned false in the test run. Not touched.
- TypeScript twin still applies the never-published rule (`editedAfterRebaselineV1`, `rebaselineEditVerdictV1`).
- The daemon's time-sliced publish round (LiveCut marker, slices, replaced-file notice) is no longer in `🏃️daemon/🦀️.rs` (file rewritten 22 Dec 22:12:26, writer not identified). Not restored.

Fixed in source:
| failure | cause | fix |
|---|---|---|
| mass delete | `publish_window` (256 per turn, merged from g1-server) let the breaker judge deletes in pieces: up to the limit went out unconfirmed (`d/0.txt` was deleted on b before the pause) | every vanished path goes in one batch (main, walk); hot tier publishes no deletes |
| 5 rebaseline tests | newer rule: never-published content newer than the head is "kept" also under a lift, guard or ordered rebaseline, so stale content was published or not swept | `edited_after_marker` no longer applies it |
| (no test) | my `own_successor` exempted own-head paths from the restore of a rebaseline | removed there |
| 2 blind-put tests | a store with no journal yet counted as unreadable (merged code) | a never-written store is readable for a replica that has read nothing |
| reaping plan | Rust lacked "git cannot say → defer" (older than our changes) | added |

## Update 23 Dec 04:00: hold, patch, answers

Failures and open points first:
- No fix is compiled or run, and none is in the shared tree: all 7 edited files are back to the published content (hold g1-server-1296; nothing had left g1-m10).
- Live daemon source (also on g1-server) still publishes deletes 256 at a time. g1-m16 very likely runs such a binary (own build 22 Dec 20:20). g1-m05, m09, m19: no status.
- Burst-in-slices: cause not proven. Suspicion: my test expects the replacement in the first pass, while the passing one-pass test retries four rounds. Run the patched test (part 5 prints the slice report).
- Mass delete: below 1000 per 60 s passes by design, so repeating "just below" every minute is not caught. Part 8 only makes the count and pause survive a restart (Rust). A longer horizon would be a new rule: decision needed. Spread over hot tier and tree walk is covered by the change in part 1, without an end-to-end test of its own.
- Sweep of local-only files writes no conflict record (only lost/); a second set-aside of the same path under the same head overwrites the first copy. Neither is changed.

Contested rule:
- Pure function: g1-server, 22 Dec 05:45 (tiers, Rust and TypeScript). Engine wiring `event_knows`: g1-m22, 22 Dec 16:40. The five failing engine tests are older (14 to 20 Dec).
- Kept copies: full file, length checked, no size or count limit; no automatic removal found in the modules read. The publish restore ignored a failed copy and then replaced or removed the file (part 6 holds instead).
- TypeScript passes no `published` at `🔁️replica/🟦️.ts:2891`, so there every newer file counts as kept.
- Proposal (part 7): keep in place only what was written at or after the marker or fast-forwards; everything else to lost/, never published. Question posted on g1-server-1296.

Spelling check: cause proven. macOS build volumes (test temporary folder) are case-sensitive; the probe is right, the test assumed the operating system (part 9).

Time-sliced publish round: overwritten by g1-m20's daemon put of 22 Dec 20:36 (7be8d542, no base), applied here at the 22:12 restart. Not brought back: the g1-server landing merges the slices (g1-server-1296).
