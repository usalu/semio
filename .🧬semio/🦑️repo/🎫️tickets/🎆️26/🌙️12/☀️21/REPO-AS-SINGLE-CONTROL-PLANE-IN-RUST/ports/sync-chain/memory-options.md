# 🧠️ Memory of the replica daemon: options

## First: most of the deletions are loose Git objects

- Of 773,409 delete rows, **691,271 are loose Git objects** (`.git/objects`; the other folders: 43,772 ticket folders, 15,164 `.bazel-sandbox-*`, 11,618 other, 11,282 `.cache/f/index`, 302 elsewhere).
- **A new store root starts with 0 delete rows.** It starts with **516,141 rows** if it is seeded with what is live today; of those 23,466 are live loose Git objects and 108,039 `.cache/f/index` links. Without `.git` and `.cache/f/index` it is about **384,000 rows**.
- Where the counts come from: `state-checkpoint.md` in the ticket, one read-only measurement of the present state on 22 December (1,289,550 rows, 773,409 of them deletes). 516,141 is rows minus deletes; 384,000 is an estimate from the per-folder split. The seed tree itself was not counted: a chosen tree with other contents gives another number.


M = measured earlier, E = estimated from field sizes. Nothing was measured for this page. Details and assumptions: `replica-memory.md`; state file: `../../state-checkpoint.md`.

## Today
| Figure | Value |
|---|---|
| Rows (M) | 1,289,550: 516 k live, 82 k deletions of tree paths, 691 k deletions of loose Git objects |
| State file (M) | 264 MB, of it path text 132 MB |
| Daemon footprint, peak (M) | 2.5 GB, 3.3 GB |
| Loading the state alone (M) | 1.63 GB |
| Bytes per row (M, footprint / rows) | about 1.9 KB |
| Explained by the four row tables (E) | 1.2 GB, about 0.9 KB per row; the rest is not attributed |
| New root at its start, 516 k rows, no deletions (E) | 0.83 GB in the tables, about 1.3 to 1.7 GB footprint if the rest shrinks with the rows |

## Two figures for anything mapped
"Own" is memory the daemon allocates. "Touched" adds the pages of a mapped file that are resident while in use. Those pages count as memory in use; the system may drop them again, because they are clean.

## Options (all E)
| Option | Saves | Costs | Measure first |
|---|---|---|---|
| A. No rows for loose Git objects (`.git` private) | about 0.3 GB of today's store; nothing in a new root that never gets them | the decision on `.git`; a case per snapshot reader | probe states `all` against `nogit` |
| B. One row table instead of `files` + `manifest` (rows that differ kept aside) | 0.5 to 0.6 GB, most allocations | every reader of the two maps, Rust and TS | probe: bytes and allocations per table |
| C. No second path and hash in digest and verdicts | about 0.35 GB | digest kept as flag and term on the row | same probe |
| D. Paths as directory tree (names once) | path text 66 MB → about 14 MB per table that holds paths, for 416 k tree paths (name sizes M from the tree: full paths 65.5 MB, all file and directory names 10.9 MB) | an id per path everywhere; a full path is built when needed | share of path bytes in the footprint |
| E. Saves stream rows instead of cloning them | about 0.4 GB of the peak | state writer reads live tables | peak during a save |
| F. Rows in sorted files, memory-mapped, plus a small table of changes | own: the tables drop to an index and the changes, 5 to 20 MB; touched: up to the file, about 0.12 GB at 516 k rows (about 225 B a row), about half with shared path prefixes | new state format with TS twin, crash safety, merging; see below | page faults and time of one full pass and of 10,000 random lookups, warm and cold |

B, C and D overlap: their savings do not add up.

## What lookups cost with F (E)
| Daily work | Access | Cost |
|---|---|---|
| Event of another machine arrives | 1 lookup: filter, index, one or two pages | microseconds warm, milliseconds cold |
| Publishing changed files | 1 lookup per file | the same |
| Known-file scan, proof | sequential pass over all rows | every page touched: 0.12 GB resident for the pass |
| Manifest digest | kept as a running sum | no lookup |
| Jump, seed, snapshot | sequential merge of two sorted streams | one pass, no table in memory |
| Is this path new | filter first | usually no page read |

## Smallest figure considered reachable (E)
For 516 k rows: **about 50 to 100 MB own** (interned paths, index, changes, watcher) and **up to about 0.2 GB with touched pages** during a full pass. Price: B, D, E and F together, which is a new storage layer in two languages, and no code may hold all rows as objects. Without F, B + C + D + E: about 0.2 to 0.3 GB own.

## How fast deletions return to 773,000
**No rate can be given from data at hand.** The 773,409 delete rows were counted once; no note records the period they cover, and the real store was not read. Of them 691 k are loose Git objects: a root that does not share `.git` does not get those again, so only the tree figure (82 k, period also unknown) is comparable.

What a rate would mean (arithmetic only, D = deletions a day): 773,000 are reached after 773,000 / D days, so 77 days at 10,000 a day and 2 years at 1,000 a day. Each 100,000 deletions add about 70 MB of memory (E) and about 22 MB per snapshot (E). The deletion counter (`deletion-counter.patch`) gives D after one day.

## Measured column
Open until the build slot. The probe (`replica-memory.md`, "The probe") also has to run at the size of a new start: its state `expired` is that (516 k live rows, no deletion rows); it needs a second run without the `.git` and index rows (384 k).
