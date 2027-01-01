# 🚚️ `repo run` and a Rust store that is a plain folder (1 January 2027, 05:05)

Question of lean-builds. By reading and from records we already have; nothing tried on a Mac.

## Answer
**It does not get through while somebody has written there in the last ten minutes, and otherwise it MOVES the whole content away.** That is for a store `.cache/b/r` without an image and without the mark of a proper plain store (`fixed.dir`, or `plain.dir`, which one check also accepts).

| State of `.cache/b/r` | What the opener does | Place |
|---|---|---|
| `fixed.dmg` lies there | opens or attaches the image | `🧱️fixed/🌱️birth`, `decideNativeFixedPartitionV1`: "open" |
| no mark, `m` empty | removes `m`, makes a new image | `🏠️machine-state`, `imagelessMountSettledV1` |
| no mark, content in `m`, held or written less than ten minutes ago | refuses, the content stays | `🔒️leases/🚚️moves`, text `content-stays-…` |
| **no mark, content in `m`, nobody there** | **renames the content to `.cache/b/r-stranded-<ms>`, then makes an empty image** | `imagelessMountSettledV1`, `quarantineNativeFixedStrayRootV1` |

The moved content is not deleted by that step. The mesh's collector may take it once room is short and nothing in it was written for an hour (stated in the code's own text). For the next build it is as good as gone: the units lie in another place.

## It has happened
| Mac | Moved at | Size now |
|---|---|---|
| g1-m14 | 31 Dec 19:22:01 | 2.1 GiB |
| g1-m17 | 31 Dec 22:32:31 | 1.1 GiB |
| g1-m03 | 31 Dec 23:43:43 | 0.0 |
| g1-m06 | 1 Jan 01:04:10 | 0.1 GiB |

By which command is not known; the opener is shared by several.

## Who has a plain store now (records of 04:52 to 05:00)
- With content: **g1-m02 10.4 GiB, g1-m10 5.5, g1-m22 1.8.** Almost empty: m03, m06, m08, m11, m14, m15, m16, m17. An image: only g1-m21. No store at all: m07, m18, m20.
- Not seen: whether m02, m10 and m22 have the mark; the record names only the largest files. g1-m03 has `plain.dir`. The hub has neither.

## Why there are so many
Inferred: the gate's emergency clearing takes `rust` whole, image included; the next Cargo run writes into a bare `m`. So the clearing of every hour and this move belong together. See `who-clears-the-compiled-units-2027-01-01.md`.

## The moved stores, one by one (records of 04:59 to 05:01; order: nobody clears them)
| Mac | Folder below `.cache/b` | Size | Files | Counted whole | Free disk |
|---|---|---|---|---|---|
| g1-m14 | `r-stranded-1798741321505` | 2,145 MiB | 34,699 | no, at least that | 39.3 GiB |
| g1-m17 | `r-stranded-1798752751484` | 1,082 MiB | 22,015 | no, at least that | 29.9 |
| g1-m06 | `r-stranded-1798761850265` | 109 MiB | 16,598 | no, at least that | 12.8 |
| g1-m03 | `r-stranded-1798757023496` | 0.7 MiB | 3 | yes | 13.7 |

- g1-m14 and g1-m17 hold compiled units (`u/l/…/debug/build/…`). Whether a store is complete as a build sees it cannot be told from the records; `.cache` of other Macs is closed to us.
- g1-m14 has two more of 27 December: `d-stranded-1798379936549` (683 MiB) and `t-stranded-1798381881678` (59 MiB).

**What could clear them by itself:** the mesh's own collector (`meshCollectRetainedBirthsV1`): names `…-stranded-…`, nothing inside written for one hour, no longer a mount point. Its round begins below 28 GiB free (floor 24 plus 4), read in the policy. So g1-m06 and g1-m03 are open to it at every round, g1-m17 is 2 GiB above, g1-m14 is safe for now. That the two small ones are still there after hours below 28 I cannot explain. No switch of ours holds it back; it is part of mesh 42's package for the day.
**Ours do not touch them:** my watcher and the class `repository-partitions` take `b/p`, `b/n`, `b/o`, `b/r` and names that begin with `birth-`, nothing named `-stranded-`.
