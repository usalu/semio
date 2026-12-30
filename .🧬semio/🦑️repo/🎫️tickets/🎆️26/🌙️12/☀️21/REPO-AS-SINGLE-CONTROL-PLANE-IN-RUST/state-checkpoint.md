# 🗜️ Why `.cache/f/state.ckp` is 264 MB (22 Dec, read-only)

## What it is
The whole local state of the replica daemon (`🤝️shared-worktree/🔁️replica`): one row per path it ever knew, in columns. File 264,485,203 B, 39 parts; `state.ckp.prev` 264,486,029 B; `state.wal(.prev)` 0 B. 1,289,550 paths = 1,289,550 file rows.

| Part | Bytes |
| --- | --- |
| `book.pages` (path text) | 131,584,151 |
| `files.sha` | 41,265,600 |
| `files.ms`, `.bytes`, `.mtime`, `.seen`, `book.starts` | 5 × 10,316,400 |
| `files.targets` | 5,942,215 |
| `memo:recent.hashes` | 5,205,430 |
| `files.counter`, `book.hashes`, `book.folded` | 3 × 5,158,200 |
| `folds.*` | 6,592,480 |
| rest | about 6.8 MB |

## What the rows are
773,409 rows (60 %) are **deletes** (flags 5). With path text and 89 fixed bytes per row they are about 119.6 MB (45 % of the file).

| Paths | Rows | Deletes | Live puts and links |
| --- | --- | --- | --- |
| `.git/objects` (loose) | 714,748 | 691,271 | 23,466 |
| ticket folders | 229,794 | 43,772 | 186,006 |
| other | 210,199 | 11,618 | 197,856 |
| `.cache/f/index` (Git index realm) | 119,321 | 11,282 | 108,039 links |
| `.bazel-sandbox-*` | 15,164 | 15,164 | 0 |

A sample of delete rows (every 997th row, 752 paths) was absent on disk, all of them. I found no rule that ever drops a delete row (searched for tombstone expiry in the replica sources); the book compaction keeps every path a row holds.

## Written
By the live daemon (native `repo replica run`, pid 54156) as a whole file, never appended: when remote events or proofs are unsaved, at most every `persistMilliseconds` 60 s and at most 5 % duty (`persistDutyPercent`), on stop, on restart, after a recovery and after a proof. `unsaved_events` counts folded remote events and proofs, so a machine working alone rewrites rarely: last write 06:09, seen at 18:11. Each write keeps the previous file, so one save writes 264 MB and the pair holds 529 MB. The copy of the maps is taken on the daemon's loop (`snapshot-copy`), the encoding and writing on a thread.

## Read
| Reader | When |
| --- | --- |
| `Replica::open` (`⚙️engine`, `load_state`) | every daemon start and restart |
| `repo replica status` (`📊️facts::gather`) | every call |
| TypeScript `openReplica` / `dryOpenStateV1` | TS daemon start; self-check of new code |
| `repo replica join` | existence only |

## Cost in commands
- `repo show projects` (3.2, 3.9, 3.5 s) and `repo fleet status` (0.6, 0.4, 0.1 s): **no**. Neither reaches `load_state` (its only Rust callers are the two above).
- `repo replica status`: **21.5 and 25.0 s**, 4 to 5 s CPU, peak footprint **1.63 GB** (load average about 10, memory pressure "warn"). A 10 ms `sample` of one run (2,222 samples): `lag` 456, `memcmp` 313, `read_head` 261, `segments_of` 250, `load_state` 241 (about 2.4 s), a path filter over the state 184. Much of the time is reading the store (`/Volumes/semio-store`) and walking 1.29 M entries in maps; `load_state` alone is about a tenth.
- Daemon memory: RSS 11 MB and 150 MB twenty seconds apart, so most of its state is likely compressed or swapped. Reading the file costs 0.1 s; the cost is the maps of 1.29 M entries built from it.

## Proposal: worth a part of its own
1. **Expire delete rows.** Drop a delete once every origin that is not retired has attested a cursor past it and the path is absent here; the same rule in the store snapshot, or a jump brings them back. This is a protocol change (a stale peer must not resurrect a path: `newPathPutVerdictV1` reads "no head and no tombstone"), so schema, TS and Rust together, with fixtures for a lagging and a returning origin. Effect from the figures above: about 264 to 145 MB, 60 % fewer map entries.
2. **Loose objects first.** 691,271 of the deletes are loose Git objects, named by their content: a late re-put of one is harmless, so they may be able to expire without the cursor condition. Check `loose-drain` before relying on this.
3. **`repo replica status` should not load the whole state.** Have the daemon publish the few counts it needs in `replica-status.json`.
4. Separate and smaller: `.bazel-sandbox-*` should never have been shared (15,164 rows); ticket folders hold 186,006 live files.

Not checked: how long `snapshot-copy` takes, daemon start time, and the share of each step inside `lag`.

## Design only: when a delete row may go (22 Dec, nothing implemented)
A delete forgotten too early brings the file back from a machine that was away, so age alone never removes a row.

**Members.** Every origin of the store without `retired.json`: today 5 of 23, each attesting `cursors` (its position in every journal) in `attest.json`. `g1-m09` has no attestation and would block until it attests or is retired.

**Rule.** The delete event of a row lies at a position `p` in the journal of its publisher. The row may go when every member's attested cursor of that journal is past `p` and the path is absent here and not queued. A row stores time and origin, not `p`; so compaction keeps, per origin, `settled[origin]`, the time of the newest event before the lowest attested cursor of all members, and an older delete of that origin qualifies. A member without a fresh attestation holds it back.

**The store remembers that it forgot.** Snapshot and `compaction.json` carry `forgotten[origin]`, the highest time dropped; the snapshot drops the same rows.

**A machine that comes back behind** (a cursor, or an un-retired origin, older than `forgotten`) does not replay. It takes a full comparison with the newest snapshot: a local file the snapshot lacks and that still equals what its own state says it received moves to `.cache/f/lost`; a file it changed itself since is published as new and reported; nothing goes without a copy.

**Incoming puts.** `newPathPutVerdictV1` reads "no head and no tombstone" as new: a put without base whose sender's attested cursor is behind `forgotten` must be held.

**To examine before building:** a blob referenced only as the `base` of a dropped delete (compaction keeps those); the proof digest over live paths must not see a difference; TS and Rust twins with fixtures for a current member, a lagging one, one returning behind, an un-retired one and a silent one.

## The `.git` rows
691,271 delete rows lie under `.git/objects`. Once `.git` is private they mean nothing and could be dropped at load, live rows too. **Not yet:** git-private is reverted until after turn 7 (a3eb3d). What could bring them back afterwards: old events (filtered in the Rust follow and the TS bootstrap, per a3eb3d) and the paths through snapshots (Rust seed, jump, proof fold), which nobody has proven. A part that drops them needs a case that feeds a snapshot with `.git` rows to each of these.
