# Why workers fall thousands of changes behind

Read-only research, 27 December 2026, about 11:40 to 12:00 local. Log times are UTC (`Z`), journal hours are local (UTC+1).

## Conclusion
- **The slow workers spend 82 to 94 % of each loop turn in `publish`** (turns of 4 to 14 minutes), so they reach the apply step (`follow`) only a few times an hour. Measured.
- **Their list of paths to publish never empties** ("published … after N ms" keeps growing, up to 13 h). Measured.
- **Measured on m18 (27 December, 14:30):** about 430 new, never-published files go through every publish turn, about 0.8 s each, and none leaves. One pass 534 s. Details: `publish-step-cause.md` in the ticket EVERY-WORKER-READY-AND-SELF-HEALING.
- **Likely, not proven:** the list holds new files that fail the git history check (10 s limit) and are retried every pass, and every pass also reads store and journals again. (Later: the time goes into the work per file; reading the journals is not the main cost.) The logs have no timing below `publish`.
- **Without a new binary there is no setting for pace, batch size or set time limits.** They are compiled in.

## Installed code is not the live source
The workers run `fb1d489b` (source digest `e13d499a`, published 21 December 06:32). Its embedded `Pace` schema has no `publishTurnPaths` or `publishSliceMilliseconds`, and it has no `publish-burst` or `held-puts.json`. Code quoted below as "installed" is commit `d9a463a0f42` (21 December 00:17), the nearest one; that it equals the binary is an assumption. `R` = `…/🤝️shared-worktree/🔁️replica`.

## 1. What `publish` does
Installed `R/🏃️daemon/🦀️.rs`:
```rust
let list: Vec<_> = std::mem::take(&mut touched).into_iter().collect();
let done = replica.publish_paths(&list)?;        // every waiting path, one call, no time slice
touched = done.retry.into_iter().collect();
```
The lap also covers `reassert_authority`; it is excluded, because it logs `daemon.authority.progress` and no such line appears.

Per changed path in that one call (installed `🔄️engine-refresh/📮️publish/🦀️.rs`):

| Step | Cost | Bound |
|---|---|---|
| hash the file, `store_blob` (look up and check the blob in the store) | store round trips per file, again on every retry | none |
| `stored_shas`: read every journal segment of every origin | 310 MB in 235 files | once per call |
| `path_journal`: the same segments again, parsed into an index | 310 MB | once per call |
| `committed_paths`: `git log` over the **whole** history | runs into its limit | 10 s per call; on error the path goes to `retry` |
| pack check of `pack-7f7b76c2….pack` (m07, m22 only) | 128 MiB of 8.5 GB per call | 128 MiB |
| append events | once, at the end of the call | none |

| Statement | Status |
|---|---|
| `publish` is the time: m22 `publish=600197` of 717588 ms, `hot=101533`, `follow=3420` | proven |
| A pass publishes 0 to 48 files; m18 published nothing in 13 turns and still shows `publish` median 382 s | proven |
| The list never empties (m22 "after 37631696 ms") | proven |
| The installed git check fails and retries for ever (`new-daemon-binary.md`, blocker of 23 December) | documented earlier, not re-measured |
| The retried paths plus the repeated journal reads make up the minutes | likely |
| The 10 s git limit, the pack check or `health` alone make up the minutes | ruled out (bounded; m11, m15, m18 log no pack check) |
| How many paths are retried, and the split between the steps | **unknown** |

`findings[0].de: string violates maxLength` (30,728 `health` failures on m22, 3,382 on m18) is the health record not being written. It is a separate defect: monitoring is blind, `publish` is not slowed.

## 2. Per machine
Medians over the turns in each log tail. Queue = `queue.incoming` in `attest.json`.

| Machine | Turns | Turn s | `publish` s | `follow` s | Share of `publish` | Applied (window) | Queue | Note |
|---|---|---|---|---|---|---|---|---|
| m07 | 17 | 416 | 313 | 54 | 82 % | 749 (99 min) | 3146-3150, flat | pack check 1.7 of 8.5 GB |
| m18 | 13 | 399 | 382 | 2.5 | 94 % | 190 (77 min) | 1438 → 1615, rising | publishes nothing |
| m15 | 17 | 261 | 235 | 5 | 86 % | 739 (77 min) | 2060 → 2486 → 2181 | load 7.2, tree walk running |
| m11 | 11 | 832 | 727 | 5 | 91 % | 1664 (139 min) | 2514 → 2158, falling | longest turns |
| m22 | 11 | 512 | 449 | 30 | 90 % | 2216 (89 min) | 1473 → 1023, falling | peak 25,028, 24,005 done (`activity.json`); pack check 2.7 of 8.5 GB |
| m16 | 58 | 12 | 4 | 4 | 59 % | 176 (21 min) | 16 | other binary (`48ceffa6`) |
| m20 | 34 | 1.1 | 0.02 | 0.6 | 1 % | 17 (2 min) | 0 | same binary as the slow ones |

- **Same cause on m07, m18, m15, m11, m22:** the same picture. m07 and m22 additionally carry the pack check.
- **m16, m20 keep up:** `publish` is short, so `follow` runs every few seconds. m10 and m17 (not queried) show hot passes of 55 and 68 ms in `attest.json`, against 1.4 s to 254 s on m15, m11, m22; consistent, not proof (m07 277 ms).
- **Why follow cannot catch up:** installed follow slice is 0.5 s, 4 s from 2000 queued, 20 s while draining. The live source also stretches it with the publish time, up to 20 s.
- **m12** (queue 42,324) runs another binary (`b26c691e`) and was not examined.

## 3. Where the changes come from (journal rows since 00:00, `.git/` left out)

| Hour | Hub | Other origins | source | tickets | rest of `.🧬semio` | MB |
|---|---|---|---|---|---|---|
| 00 | 170 | 499 | 485 | 141 | 43 | 173 |
| 01 | 132 | 453 | 421 | 101 | 63 | 207 |
| 02 | 157 | 566 | 484 | 188 | 51 | 215 |
| 03 | 87 | 581 | 521 | 106 | 41 | 136 |
| 04 | 310 | 1863 | 1849 | 279 | 45 | 318 |
| 05 | 484 | 1133 | 957 | 592 | 68 | 232 |
| 06 | 179 | 1317 | 993 | 455 | 48 | 175 |
| 07 | 295 | 1369 | 1253 | 379 | 32 | 148 |
| 08 | 211 | 1136 | 505 | 808 | 34 | 148 |
| 09 | 192 | 570 | 491 | 237 | 34 | 154 |
| 10 | 380 | 644 | 758 | 213 | 53 | 212 |
| 11 (part) | 224 | 378 | 310 | 254 | 38 | 146 |

| Class | Rows | Distinct paths | MB |
|---|---|---|---|
| source | 9020 | 5525 | 550 |
| `.git/` (8701 from the hub) | 8702 | 8702 | 45 |
| tickets | 3748 | 2023 | 90 |
| rest of `.🧬semio`: the blocker ledgers `🚧️blockers/g1-*.jsonl` | 549 | 11 | **1619** |
| generated, `dist` | 0 | 0 | 0 |

- **The backlog comes mainly from other origins** (about 80 % of non-`.git` rows). Today's three landings (200, 1, 31 files) are small against 600 to 2200 rows an hour.
- **Nothing generated travels**, so there is nothing to exclude there.
- **Rows are not queue length:** the queue holds paths, so repeats (5758 rows) do not lengthen it.
- **Bytes:** 11 blocker ledgers are 70 % of today's bytes, because each report republishes the whole file (3 to 5 MB). About 4 % of non-`.git` rows.
- **Excludable without losing work:** by count, little. Tickets (28 %) are work; agents' raw output belongs in `🗑️generated`.
- **8.5 GB pack:** no journal row for `pack-7f7b76c2….pack` exists. **Open risk:** when the check completes, m07 and m22 might upload and publish it, and every machine would fetch it. The pack gate should keep it local; then it should not be checked either. Not clarified.

## 4. Order and sets
Installed `🛬️engine-follow/🦀️.rs`:
```rust
(if path.starts_with(".git/objects/pack/") { 0 } else { 1 + apply_class(path) }, std::cmp::Reverse(stamp), path)
```
- **Order:** packs, then source and manifests, other files, `.git`, loose objects; inside a class **newest manifest time first**. The ranked list (up to 65,536 paths) is worked off before the queue is ranked again, so later arrivals wait.
- **Sets:** `gate_sets` runs first on each follow turn: `if now - hlc_ms > SET_HORIZON_SECONDS { drop_set }`. A released set's files are ordinary queue entries.
- **The m22 pair:** set of 36 from 10:10:01 to 10:19:42, applied at 10:44 when 34 minutes old, so released. Member 34 (`playground-targets`, 10:19:41) sorts before member 30 (`engines`, 10:19:34) because it is newer.
- **Not explained:** why member 30 was still missing later. Only 4 events of any origin lie between the two times, so it should have followed at once. Likely skipped, held, or kept because m22's own file differs (m22 itself published that path at 05:42). No conflict record names it. To close: `repo replica status` on m22, or its log of stuck paths.
- **Time limits:** `SET_WAIT_SECONDS` 60, `SET_ABANDON_SECONDS` 300, `SET_HORIZON_SECONDS` 900 are Rust constants in `🎣️tiers/🦀️.rs`. **Compiled in; a longer limit is not possible without a new binary.** (The risk of a longer one: a set with one blocked member holds all its files that much longer.) `set-engine-stage`, planned for the second binary, removes both.

## 5. Without a new native binary

**Read from the worktree at run time:** root `.gitignore` (reloaded when it arrives), `.cache/f/sync.json` (sync on/off), hints, authority requests, set gate records, rebaseline marker; in the entry directory the file `engine` (`native`/`script`, read by the boot program).
**Compiled in:** pace, follow slices, batch sizes, git and set time limits (`include_str!` or `const`). Editing those JSON files changes nothing on a running binary.

| # | Measure | Effect | Risk | Test |
|---|---|---|---|---|
| A | Carry a slow worker's unsent new files to the hub and land them (collect, existing way) | if the retry theory holds: the worker sees an equal head, adopts it without upload and drops the path; `publish` gets short | a file that changed in between becomes a clash; more inflow once | one worker (m18: publishes nothing, so the effect is clearest). Compare `publish=` in three turns before and after. It also tests the theory |
| B | **Run one worker on the script daemon** (`engine` file = `script`; `🥾️entry/🟨️.mjs`, `nativeEngineV1`) | TypeScript twin of the live source: path-limited git check, no native build | never tried here at 440,000 files; memory and speed unknown; shared state format not checked; a setting on a worker, so the user decides | m18: self-status, turn times, one new and one edited file both ways; back by removing the word |
| C | **Move a worker's scratch and probe files under `🗑️generated`** | fewer retried paths, if the retried ones are scratch | moving a file still in use; move, never delete | with the list from A |
| D | **Make the blocker ledger small** (`repo blocker report`, TypeScript: one file per day or per report) | up to 70 % fewer bytes into the store and to every worker; disk too | readers of the ledger must change with it; does not shorten the queue much | bytes per hour in the journal before and after |
| E | **Land while queues are small**, at most 256 files a set, and check set members on workers afterwards | more sets arrive whole | with 4 to 14 minute turns a set can still pass 900 s | compare two members' arrival times |
| F | `.gitignore` entry | a worker drops queued entries of that path and stops publishing it | the path is then not shared at all; today nothing suitable travels | not recommended |

Not worth it: restarting or rebaselining (nothing shows it shortens the list), excluding tickets (loses work), less frequent rewrites of the same file (no queue gain).

**The larger step is already proposed:** binary 1 (live source) has a 256-path publish window, a path-limited git check and a follow slice that grows with the publish time (`new-daemon-binary.md`). It does **not** cache the journal index and does not time-slice `publish`.

## 6. Needs a new binary
Listed under today's date in `new-daemon-binary.md`; `set-engine-stage` and binary 1 are not repeated there.

## Open questions
1. Which step inside `publish` takes the minutes, and how many paths are retried?
2. What happens when the 8.5 GB pack check completes?
3. Why did m22 not apply member 30?
4. Does `d9a463a0f42` equal the installed binary?

## Measured later, 27 December

- **m18, comparison of 405,182 files by checksum, finished 14:01.** (A first version of this section said m18 had no new files of its own. That was wrong: content the store holds was counted as known although only m18 itself had uploaded it and no journal names it.)
  - 427 files, 1.1 MB, all of 27 December, exist only on m18. Saved on the hub at 14:30.
  - 55 more with unknown content that live has in another version. Saved too.
  - About 1,209 files hold an older published version: changes m18 has not applied yet. 721 more hold an old content from a re-publication on 17 December that the hub refused; m18 will not correct them by itself.
  - Not compared: 1,466 files above 1 MiB with live's size, 21 large ones with another size, 11 with secret-like names, 9 not readable, and small files with the same size but another time.
- **Outdated files do not slow the publish step:** they cost one look at size and time each.
- **Shown for m18 only.** For m07, m11, m15 and m22 the same picture was seen, not the cause.
- **m17 and m20 are no example of a machine that keeps up while publishing:** they publish nothing (`unsealed`).
- **The hub published nothing from 13:51:38 to 13:58:44 (7 min 6 s).** At 13:50:31, 218 paused deletions had been confirmed; all went out in the entry block that ended the pause. In the 90 minutes before, there were ten pauses above two minutes, the longest 4 min 30 s. That fits the picture of one long publish turn but does not prove that the deletions caused it.
