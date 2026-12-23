# 📦️ Pack check and unpublished new files (interim, 2026-12-22 17:50 CET = 16:50Z)

Interim: questions 1 to 3 answered, question 4 by code reading. No fix built yet. Times are UTC unless marked CET.
Evidence: `~/.local/share/semio/pack-starve/evidence/` (gate answers, m18's source files).

## Verdict

The pack check is real and wasteful, but it is **not** what blocks the new files. A chunk costs about 1 s per loop turn.
New files without a head wait for a `git log` of the whole history that cannot finish inside its 10 s limit.

## 1. Why a known pack is read again

Proven (code):
- The pack check runs before anything compares the file with the fleet's head. It is skipped only by `probes` (sampled digest) or `damaged_seen` (length + mtime).
  Both live in memory only, and `probes` is filled only after a completed pass over that path (`🔄️engine-refresh/📮️publish/🦀️.rs`, m18 copy lines 272, 281-298, 341).
- A changed mtime resets `PackCheck` to byte 0 (same file, around line 288; `🧷️packgate/🧾️objectsum/🦀️.rs:69-94`).

Proven (m18 log): the daemon restarted on a new binary at 14:50Z. The check stood at 2550136832 bytes at 15:57:14Z and at 134217728 bytes at 16:00:19Z, so it started again from zero.

Who changes the mtime:
- Proven (scratch repository, git 2.54): git "freshens" a pack (sets only its mtime) when it would write an object the pack already holds. `git add` (also with a temporary index), `git hash-object -w`, and `git update-index --index-info` followed by `git write-tree` do it. `status`, `diff`, `log` and `stash create` without changes do not.
- The last pattern is our own git leaf (`🌿️git/🧱️plumbing/🦀️.rs:16-18` and `:73-81`).
- Proven (hub): all older `.pack` files carry mtime 16:02:03 CET, their `.idx` files do not, birth dates and inodes are old. No multi-pack-index, `gc.auto=0`, `maintenance.auto=false`.
- Not proven: which process did it on the hub or on m18 (our leaf, or an application's `git add`). `.git` cannot be listed through the gate.

## 2. Why publishing is blocked

The check itself:
- Chunk 128 MiB (`⚙️engine/🧬️schema/🔣️.json:17`), budget reset at every publish pass, in practice one chunk per turn.
- Measured (hub log 14:57:28-30Z): turns that held only a chunk took 902 ms (`publish=778`) and 1279 ms (`publish=1010`).
- So 70 chunks take 70 turns. The check is slow because turns are slow, not the other way round.

New files (proven, m18's own sources):
- A path without a head and without a base asks `committed_paths`, one `git log --name-only` over the whole line (m18 `🌿️git/📚️committed/🦀️.rs:15`; publish, m18 copy lines 485-490).
- On `Err` (timeout after 10000 ms, `🎣️tiers/🧬️schema/🔣️.json:1700`) the path goes to `retry` silently: no finding, no counter, for ever.
- Measured on the hub: that command took 86 s wall and 13.9 s CPU, 297 MB of output, 795 commits. Assumed, not measured: it also exceeds 10 s on m18.
- "3 puts without a base wait for a later round" is another counter: candidates reached after the pass's 10 s clock (started at the top of the pass, line 222) ran out.
- "Published n change(s) after 6165482 ms" does not measure those changes. `noted` is set only when `touched` was empty (`🏃️daemon/🦀️.rs`, around line 510), so it is the age of the oldest permanent retry.

Not explained: 10 s does not account for `publish=` of 50-155 s. Several passes per turn and per-pass journal reads over NFS are candidates, not measured.

## 3. Which machines

From the gate `log` verb (last 120 lines or 32 KB only, so earlier events today are not visible).

| Machine | Pack check seen | Slow publish phases | "Published after" |
|---|---|---|---|
| g1-m18 | yes, since 14:50Z, 4.16 of 9.19 GB at 16:37Z | 50-155 s | 6165 s |
| g1-m15 | no | median 115 s, max 224 s | 5518 s |
| g1-m21 | no | median 60 s, max 186 s | 3142 s |
| g1-m20 | no | max 397 s | not read |
| g1-m10 | no | max 455 s | not read |
| hub | yes, 14:45-15:12Z, restarted about 13 times before 15:04Z, then finished | 3-6 s with a chunk | |

No pack line: m01-m08, m10-m17, m20-m22. No answer: m09, m19.
The long phases without a pack line show that the same starvation exists without any pack.

## 3b. The long publish phases (read-only, added 18:15 CET)

The slow machines are the ones whose `touched` set never empties: their "Published after" age grows for hours
(m10 up to 2631 s, median publish phase 26 s, max 455 s, hot phase max 140 s; m15 5517 s, median 114 s, max 223 s;
m21 3141 s, median 82 s, max 185 s; m20 5567 s, median 266 s, max 396 s; m18 6322 s, median 49 s, max 155 s).
Machines without such an age publish in 10-30 ms.

Proven (code, m18's build): every retried new file pays the whole way again in every publish pass.

- It is hashed and copied into the store (`store_blob`, publish line 334) **before** the history gate (line 485) sends it back to `retry`.
  For a file below the large-file limit `store_blob` writes a temporary copy onto the NFS store and removes it when the blob exists
  (`📒️journal/🛢️blob/🦀️.rs:244-280`).
- Each pass also reads the whole journal for `stored_shas` and `path_journal` (183 segments, 249 MB over 23 origins), `history_holds`
  reads it again for every unproven-revert candidate, and `git log` runs for up to 10 s.
- A long turn is followed by "The replica resumed (gap)" (seen on m10, m15, m18, m20, m21). Resuming sets `watching_ms`, which makes
  files older than it candidates for that full read. A self-reinforcing loop.

Assumed, not measured: how large each machine's retry set is, and how the time splits between blob copies, journal reads and git.

What helps: m20's live change (history asked only for the unheaded paths, journal fallback, 256 paths per pass) lets retries clear and
bounds a pass; install A's incremental `JournalIndex` removes the `path_journal` re-read. Still left after both, not built here:
`history_holds` and `stored_shas` read every segment per call, and holds are decided only after `store_blob`.

The three crates were placed on the hub by hand at 17:53 CET.

## 4. Why the manifest went out first (code reading)

- The root `Cargo.toml` has a head, so its put has a base and never asks the history. The new files have none and wait.
- The module hold knows TypeScript and JavaScript imports and syntax, nothing about Cargo members. Change-set marks group only the events of one pass; a held file is not an event.
- Hub at 17:48 CET: `Cargo.toml` names the three crates, their folders are absent. On m18 they exist (gate `listing`).
- Not verified: that m18 was the machine that published this `Cargo.toml`.

## What this means for install A

- `~/.ff` already stops asking git for genuinely new files (`Some(None) if !files.contains_key && !named => None`). It should end the new-file wait.
- `~/.ff` does **not** change the pack re-read (`probes` still in memory, `objectsum` identical).
- **Conflict risk:** someone is changing the live tree now: `🌿️git/📚️committed` (17:07 CET) and `📮️publish` (17:41 CET) scope `committed_paths` to the asked paths. It overlaps install A's version of the same lines.
- Until install A or that change reaches m18, a finished pack check will not release the three crates. They can be read from m18 through the gate (`read`) if they have to reach the hub by hand. Not done.

## Proposed fix (not built)

1. Pack: accept without reading when the head of the path is a put of the same size and the pack's trailer equals the hash in its name; persist what was checked.
2. Check after the ordinary paths of a pass, bounded in time, not only in bytes.
3. Hold a workspace manifest while a member it names has files that are not published.
4. Show silent retries as holds and report the true age of each published change.

## Side effects of the investigation

- A gate call through `repo` reported that a background promotion of the changed live tree started on the hub.
- One read-only `git log` over the whole history ran on the loaded hub.
