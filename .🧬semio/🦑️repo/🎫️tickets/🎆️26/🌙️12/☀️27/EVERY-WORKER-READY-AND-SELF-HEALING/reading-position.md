# Why the reading position in the hub's journal stands still

27 December 2026, read-only, 15:43 to 16:00 local. "Installed" = commit `d9a463a0f42` (assumed equal to binary `e13d499a`). `R` = `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica`.

## Answer
- **The installed daemon folds about one origin per loop turn.** A reading round covers all 23 or 24 origins at once, then is worked off in name order; `g1-server` is near the end. With turns of 2 to 15 minutes, the hub's journal is reached only every one to several hours.
- **No second route brings files.** The "changed files that arrive" were on those machines before the hub published them.
- **Binary 1 (live source) fixes this.** A restart fixes it once.
- **m18's publish list is now new work written there today** (a Raster release ticket), not the 417 files.

## A1. How do changed files arrive? They do not
Of 89 changed hub files published after m18's position, 40 were read on m18, plus 15 new ones (`read`):

| Measured | Result |
|---|---|
| Changed, m18 has the hub content | 32, **all with a modification time before the publication** (26 December 14:27 to 27 December 09:02) |
| Changed, m18 still has the base, or nothing | 8 |
| New (no base) | 15 of 15 absent |

The hub journalled old content late (mostly `Cargo.toml` and `📋️project.json`), so it looks delivered. I found no route that applies hub files without folding the journal. How m18 got that content on 26 December I did not trace.

## A2. What must hold for `follow` to read further
Read in the installed code:

| Step | Where |
|---|---|
| One `follow_within` per loop turn (`while now >= *due`, then `*due = now + 250`) | `R/🏃️daemon/🦀️.rs:293-294` |
| A reader thread reads every origin behind its cursor, at most 100,000/origins events each | `…/📒️journal/🔭️rounds/🦀️.rs:12-33` |
| `refresh_within` folds `pending` first and asks for a new round only when `pending` is empty | `R/⚙️engine/🦀️.rs` `refresh_within` (about 228-245) |
| `fold_round` takes origins in name order and, after the first, stops once the slice (0.5 s under 2,000 queued) is spent; the rest waits in `pending` | same file, `fold_round` (about 259-295) |
| Names are sorted | `…/📒️journal/🗂️store/🦀️.rs` `list_origins` |

The failing condition is the last but one: one origin's fold already takes more than 0.5 s (**inferred**: `follow` laps are 3 to 25 s), so each turn folds one.

**Measured:**
- At 15:44, m15 had `m07` to `m18` read up to 14:50 to 15:01, but `m21`, `m22` and `g1-server` only to about 13:05: two rounds side by side.
- By 15:58 m15 had folded exactly `m21`, `m22`, `server` (428,382 → 608,963), the next in order. m18 had moved `m07` … `server` (882,157 → 933,188).
- m03 and m15 stood at the same byte: their rounds were read at the same time.

**Ruled out:** queue limit and apply slice (they do not gate `pending`); cached segment length or stale NFS listing (cursors do advance, to the head as it was when the round was read); "resumed (gap)" (`mark_resumed` sets time marks only); a full delete quarantine (the positions move).

**Why a restart reads everything:** `open` runs one unbounded `refresh` over all origins (`R/⚙️engine/🦀️.rs:207`).

**Files missing even before the position** wait in the apply queue: newest first, 0.5 s a turn.

**Live source:** `follow_slice` is a loop that calls `follow_within` again until the slice is spent, and `idle_read` needs `pending` empty (`R/🏃️daemon/🦀️.rs:344-357`). The slice grows with the publish time, up to 20 s, so a round is folded in one or a few turns. **Read, not run.**

## A3. Is `heads.json` old?
Hardly. It is written from the live cursors at most every 30 s, once per turn (`R/🏃️daemon/🛡️fleet/🦀️.rs`, `publish_heads`); not during a seed or refold. It equalled `attest.json` for the hub on the slow machines. It can be one turn behind.

"0 waiting" counts only folded rows, as you said.

## A4. Do the earlier copies of b7's 57 files matter?
Read in code: the receive side judges per path (lineage, ring, base, retired and delete checks). The only cross-path lookup I found is on the publish side (`stored_shas`, "did others have this content"), whose verdicts then look at the path's own history. **No cross-path refusal found.** The 15 new files sampled are absent because their rows are unread; b7's 57 were not traced one by one.

## B. What m18 still processes
Blob times cannot tell m18 from other machines for new content, but the store's staging folder can: its files carry the origin (`v1/tmp/g1-m18-<pid>-…`). I polled it for 167 s (15:50 to 15:53).

| Measured | Result |
|---|---|
| Stagings by m18 | 84; 68 distinct contents, of which 43 are not blobs (partial reads of files still being copied, or changing files: not identified) |
| Of the 25 identified blobs | 17 created today 15:05 to 15:15, 7 earlier today, 1 the empty file; each large one staged about twice |
| Named by a journal row | none |
| Mapped to a path (`listing` and `read`) | 9 of 24, **all under `…/🌙️09/☀️05/RASTER-PLUGIN-END-TO-END/`**, written 15:08 to 15:14, none on the hub: `candidate3/4` checksums, patches, a tree archive, `second-build.md`, `site/*.ts` |

| Category asked for | Result |
|---|---|
| The 417 left-out files | blobs last touched 15:09 to 15:10 (the hub's landing) and not since: **not processed per turn**. Whether m18 recorded them by adopting or after applying cannot be seen |
| The other left-out files (18) | last touched before the restart at 14:55 |
| The 55 differing files (and all 1,956 "differing" blobs) | none touched since the restart |
| `.git`, generated | none seen |
| Written on m18 since 14:00 | **yes: this is what it processes** |

**Not explained:** publish took 95 to 140 s a turn (15:32 to 15:48). 25 to 40 files would need 2.5 to 4 s each, more than the 0.8 s measured before; large files, the 10 s git limit and files I could not see may make up the rest.

## Consequences (assumed, not tried)
- Any machine that keeps producing files keeps long turns, and then also reads the hub rarely. Both come from the same long `publish`.
- Without a new binary: restart reads everything once; keeping working files under `🗑️generated` (ignored) shortens the turns.
- Binary 1 addresses both: the round is folded at once and publishing is capped at 256 paths.
