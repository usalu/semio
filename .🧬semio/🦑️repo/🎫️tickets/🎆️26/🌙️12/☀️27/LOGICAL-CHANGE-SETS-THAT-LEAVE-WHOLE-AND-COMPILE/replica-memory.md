# 🧠️ Why the native replica holds 2 to 4 GB

28 December, about 02:00. Measured on the hub: its state file, and `vmmap --summary` of the running daemon. The program there is the installed one of 21 December; the code read is live's. Bytes per row in memory are **estimated**.

## Measured
| What | Value |
|---|---|
| Physical memory now / highest | 2.2 GB / 3.6 GB |
| Rows in the state | 1,397,857 |
| of them deletions | 877,481 (63 %) |
| of them files | 406,811 |
| of them other (links and rare states) | about 113,600 |
| Mean path | 100 bytes |
| State file, everything in it | 286 MB (paths 140, checksums 45, all other columns and indexes about 90, notes 10) |

So the whole state fits into 286 MB in its compact form. In memory it is several times that.

## Where it goes (by reading)
1. **Two full tables as text.** `load_state` turns the compact tables (numbers for paths, 32-byte checksums) into `files` (`BTreeMap<String, Known>`) and `manifest` (`HashMap<String, Entry>`). Each row has its own copy of the path, the time stamp as text and the checksum as 64 letters. Estimate: about 300 to 350 bytes per row and table, so 0.8 to 1 GB for both.
2. **A second copy at every save.** `snapshot()` copies every row of `files` with its path, builds the compact tables from it and writes them. At most every 60 seconds, longer when a save is slow. Estimate: 0.5 to 0.8 GB for the time of the save. This fits the distance between now and highest. Part of it stays with the process as free but not returned memory.
3. **Four more tables with a text per path or content** (found at 02:30):
   - `verdicts` (`⚙️engine/🧾️proof`): one yes or no per row of `manifest`, with the whole path as key. Up to 1.4 million rows, estimate 0.15 to 0.2 GB.
   - `ManifestDigest.terms` (`🏃️daemon/🩺️report`): path, time stamp and 32 bytes per live file. Estimate 0.1 GB.
   - `twin_index` (`🛬️engine-follow`): folded path and path of every live row, only after a first question about a twin. Estimate 0.1 GB.
   - `shas_cache` (`⚙️engine`): the checksum of every content any journal ever named, 560,545 now, estimate 0.07 GB. To build it, all journals are read and parsed (902,183 events), again after each fold in which somebody asks. That costs time more than memory.
4. Smaller: the ring of recent contents (up to 100,000 paths in memory), `lineage` (up to 64 old checksums per path, grows with the running time, never shrinks), the notes as raw bytes beside their parsed form.

## What is needed when
| Table | Every turn | Only sometimes |
|---|---|---|
| `manifest` | single paths: each incoming event, each waiting path | whole: save, comparison, digest |
| `files` | single paths: touched files; a slice in order for the drift check | whole: save, tree walk, view |
| deletions in both | single paths, to judge an old put over a deletion | whole: save |
| ring, lineage | single paths of incoming puts | whole: save (ring only the newest 20,000) |

**No turn needs a whole table as text.** With number keys the four tables above become one bit or one small number per row.

## Proposal, in this order
1. **The compact tables stay in memory** and the two text maps go: look up a path, get a small row, make text only for the row that is needed. The code for the tables exists (`📇️book`, `💾️state`) and is tested; the change is in the about 150 places that use the two maps. Expected: about 0.3 to 0.4 GB instead of about 1 GB.
2. **The save writes from these tables** instead of copying and rebuilding them. Expected: most of the peak goes.
3. **A limit for `lineage`** over all paths, like the ring has one.
4. Separate question: do deletions have to be kept for ever? They protect against old files coming back. Not touched without a decision.

Order of work: first an interface over the two maps without any change of behaviour, with all present tests, then the tables behind it. Proof: the same tests, plus a test with a million invented rows that measures memory.

This is no small change. I do not expect it to be proven in time for binary 1.

## Order by the main session, 28 December
**For binary 1 the small way, without a change of logic; the large way after binary 1 has proven itself.** Form I choose for the small way: path, time stamp and checksum become shared texts (`Arc<str>`). `files` and `manifest` then point to the same three texts for every row that is equal in both, and a save copies pointers instead of texts. Reading places stay as they are, because a shared text reads like a text; only the places that create a row change. Expected: about 200 bytes per row less in the second table, and most of the peak of a save. Estimated, not measured.

## Rule for deletions (a thought, nothing built)
A deletion may leave the table when every machine that is not retired has attested a cut that lies after it, and it is at least N days old (30 as a start). The number of the row and its last checksum go into a small file on disk, not into nothing. **When a machine comes back that was silent for longer than N days,** its old files must not count as new work: it starts receive-only, compares with the fleet, and each file the fleet does not know is looked up in that file on disk. Found there with the same checksum: it is a deleted file, it goes to `lost/`. Found with another checksum, or not found: held for a person, never published by itself. So the protection rests on the return of the machine and no longer on 877,000 rows in every memory. This needs the rule for silent machines from `no-self-seal-stage` first.

## First step: `save-lean-stage` (28 December, about 03:20)
lean-builds read from the records of 16 machines: about 2.2 GB at rest, jumps of 1 to 1.5 GB for one to two minutes, several times in ten minutes, and then back. By reading, a save holds the whole state **three times at once**: the rows as text (`snapshot`), the compact tables built from them, and the bytes made from the tables. I had counted only the first.

The stage (4 files, no change of logic, the written file stays the same byte for byte): the rows are given up row by row while the tables are built; the tables are moved into the writing step, and each column is given up once its bytes exist; the pages of paths are moved, not copied. Besides, every single number was turned into bytes through a small allocation of its own; now one block per column. Expected: the jump falls to about 0.4 to 0.5 GB. **Not compiled, not measured.**

Next candidate, not begun: the file scan (`🏃️daemon/📡️tiers/🦀️.rs:173`) copies all paths as text for as long as a scan runs.
