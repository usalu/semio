# 🪨️ Second build: old rows of git objects leave memory (1 January 2027)

Stage `~/.local/share/semio/second-build-old-deletions-stage` (4 files, about 115 changed lines, most of them tests). **Not compiled, not run.**

## Numbers other Macs compare (read)
**None changes. Old and new programs agree.**
- `manifestRows`, `manifestDigest`, `manifestHeads`, `manifestJudged`, `heads.json`, the saved proof: all go through `proof_row`, which leaves out everything below `.git/objects/` (`🧾️manifest-proof/🧮️digest:49`).
- `files`, `manifest` of the attestation (`🏃️daemon/🩺️report:30-44`): deletions are skipped.
- `register_lag` (`⚙️engine:435`): leaves out `.git/`.
- Snapshots and blob clean-up of the store read the journals, not these maps.

## What these rows really are
**Read:** the program never publishes the deletion of a loose object. `retire_allowed` (`🧷️packgate:48`) lets only authorised packs leave; the test `…never_publishes_an_object_delete` says the same. A loose object that a pack holds gets a *local* deletion row at the version of its put (`absorb_row`, `⚙️engine/🌿️stage:146`). The manifest still says put. After a restart the manifest is rebuilt from the register and says deletion too (`💽️engine-persist:71`).

So an "old deletion of a git object" is the local note "a pack holds this". It is not a fleet deletion. The fleet's head stays in the journals. Nothing is published when the note goes.

**Measured** on the hub's `state.ckp`, read only, 1 January about 06:00:

| Rows | Count |
|---|---|
| all | 1,576,713 |
| deletions | 996,238 |
| of them loose objects | 912,715 (92 %) |
| other `.git/objects/` | 357 |
| ordinary | 83,166 |

Loose rows by age of their version: over 3 days 812,761; over 7 days 758,131; over 14 days 660,316; over 21 days 436,534; over 30 days 7,366; over 60 days 0. **30 days would gain nothing now.**

## Who reads the rows, and what happens without one (read, lines of B)
| Place | file:line | Without the row (loose object) |
|---|---|---|
| fold: newest wins | `📒️journal/🧮️fold:24`, `⚙️engine:801` | an old put that is read again wins, is queued, then absorbed or written |
| apply a put | `🛬️engine-follow:441` | a pack holds it: absorbed again, not written |
| requeue after refold, seed, jump | `⚙️engine:809-822` | **queued again** (today the equal version keeps it out); see cost below |
| old put over a deletion | `⚙️engine:726` | `.git/` is not judged here, no change |
| retired origin | `⚙️engine:586`, `:883` | an old object counts as a new path and is accepted or sent; harmless |
| publish, file missing | `📮️publish:538-542` | no row, nothing sent (today: nothing sent either) |
| publish, file present | `📮️publish:545` `loose_held` | held while a pack holds it; the row is not needed |
| publish, file present, no pack | `📮️publish:786-1045` | sent as a new put of the same object; today the same, except a differently packed copy of the same object may now be sent once |
| heal of missing objects | `⚙️engine/🌿️stage:33` | reads live puts only; after a restart already none |
| counts and digests | see above | no change |
| orphan heal, save, queue | `⚙️engine/🧾️proof:31`, `💽️persist:22-24` | nothing |
| compare after restart, drift | `🔄️engine-refresh/🔬️compare:47,94` | `.git/` is left out |
| snapshots of the store | `📒️journal/📸️snapshot:70` | already drop deletions older than 90 days |

## The rule
A row goes when all hold:
1. the register says deletion,
2. the path is a loose object (`loose_object_id`: 2 hex, then 38 hex; no packs, no refs),
3. its version is older than **14 days**,
4. it is not in the queue, and the manifest has no other version for the path.

Both maps drop it. **When:** at open, and in the daemon at most once an hour in a quiet turn. Only while no refold, seed or jump runs and every origin is read. The state becomes dirty, so the next save writes it without these rows.

**Why 14 days:** git keeps unreachable loose objects that long (`gc.pruneExpire`). It takes 72 % of today's loose rows. Content-named objects are safe at any age, so N only limits repeated work.

**"Every Mac has read past it":** not asked. The program does not know it cheaply (cursors are positions, rows carry only a time), and nothing depends on it: a Mac that is behind reads the journals itself.

## Gain (estimated)
- Memory: about 0.28 GB today, about 0.38 GB once today's rows are all older than 14 days (scaled from 0.37 GB for 877,000 rows).
- State file: about 95 MB of 318 MB.
- The first start still loads the old state. Full gain from the second start.

## Tests (not run)
In `⚙️engine/🧪️tests`:
- `only_the_old_rows_of_loose_objects_are_forgotten_…` with the fixture `🧫️fixtures/🪨️forgotten-objects.json` (old and young objects, ordinary file, `.cache/f`, pack, ref, look-alike names; ordinary ones 400 days old).
- `forgotten_objects_stay_gone_over_a_restart_…`: young rows stay; 21 old rows go; published numbers unchanged; gone after save and load; an old put is absorbed (pack) or written (no pack); the deleted ordinary file stays deleted.
- Changed: `a_loose_object_that_a_kept_pack_holds_is_never_published_…` expected the row after a restart. It now expects none and **still** expects that the object is not sent. This test is the main proof of safety.

Worker: `semio-framework-replica-engine` (tests and `scenarios`), then `semio-framework-replica-daemon`. No third-party output to compare with.

## Doubts
1. **Cost after a refold, seed or jump:** the snapshot and journals still hold the puts, so up to 900,000 rows come back into the queue and are absorbed again. Meanwhile memory is back up, the replica drains and does not attest sync. `absorb_queued_loose` is built for such queues; not measured for this case. How often a hub jumps: not checked.
2. An object that no pack holds any more (git dropped it as unreachable) is written again on such a re-read. The next clean-up removes it.
3. If its blob is gone from the store, that path stays "blob-missing" and blocks sync. Blobs of fleet puts are kept by the store's clean-up, so I expect this only if a real old deletion exists in the journals and the put is read without it. Not handled.
4. Memory freed at the first prune may stay with the process until the next start (allocator).
5. The worker on the save may replace the two maps by tables. Then `forget_old_objects` must be rewritten on the tables; the rule stays.
6. `capped` or `pending` origins delay the prune; a hub that is always behind would prune only at a quiet moment.
7. Other test crates with fixed old times and a reopen: only searched by text, not run.
8. The TypeScript twin has no such rule; no shared fixture forces it. Not read.
