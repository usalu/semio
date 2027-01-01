# May `repo run` be opened again? Not before the Rust store is born as a folder (1 January 2027, 06:26)
Tried on the hub in private repositories below `/private/tmp/sg`, each with a clone of `🧰️framework` and a tiny crate (`birth-trial/short-root.test.ts`). Every time the path stayed the same from birth to build.

| State of `.cache/b/r` | `repo cargo check` afterwards |
|---|---|
| plain folder without a mark (most Macs today) | exit 0 |
| the same folder, born as a marked FOLDER partition, content moved back | exit 0, twice; same lane, same content |
| no store; opened the way `repo run` opens it: it bears a disk IMAGE (`fixed.dmg`, 10 GB envelope, 30 MB used) | **exit 101, twice, after 170 and 171 s**: "the host volume has no room for an image of its own (host-free)" |

The hub had 39 GiB free. Small Macs have less.

## Corrected
My claim of 05:16 that `repo cargo` refuses after the birth of a folder partition is wrong. I had renamed the private repository between birth and build; that alone caused `LeaseTransaction`.

## What follows
1. `repo run` opened again as it is would bear such an image on every Mac without a store (g1-m07, m18, m20), and by this trial people's `repo cargo` would then fail there.
2. The cure: where no image stands, the opener bears the Rust partition as a FOLDER, and gives a plain store with content the mark in place. Nothing is moved, and both commands then use one store. The mark without a move is not tried yet; birth with moving the content back is.
3. So the birth program is worth keeping until this is decided.

## Not known
- How `repo cargo` does on g1-m21, the only Mac with a real image.
- Whether the limit "host-free" gives way at more free disk.
- A whole `repo run` on a folder partition.

## 06:31: the cure is laid as a stage
`the-compiler-partition-is-born-as-a-folder-stage`, 2fc36e2f4e77f9aeb6d6b11e7f28895bb536d1ca9af204f4599cc36afb1e290e, 3 files (one program, two test files), reach clean, not in a shared closure. The opener already could bear a partition as a folder when the disk is short; now it does so for the Rust partition on macOS always, if none was born yet. Tests in the light line (`folder-store-tests.txt`), types not run, no landing before both are green. It covers Macs WITHOUT a store. A plain store with content still only stops `repo run` with a sentence; taking it over in place comes after that.

## From worker-readiness' records, about 06:45
- g1-m21 (disk image, 89.8 GiB in `.cache/b/r`, 134.7 GiB free): no ending of a `repo cargo` is recorded, good or bad. With that much room "host-free" is unlikely there (inferred).
- "host-free" was seen on small Macs before, on the blocker board of 22 December: g1-m14 (entry 384, every lane refused with 22 GiB free), g1-m22 (entry 119, over 30 minutes; the lanes need 23 GiB, the image had 20). g1-m17 (entry 327) waited for a lane without a stated reason. Whether the cause is the same as in the trial is not known.
- It fits the trial: beside an image each lane wants an image of its own, and small Macs seldom have that room. It speaks for the folder form.

## Which Macs are concerned (worker-readiness, records each of 15 Macs publishes itself, about 06:44 on 1 January)
| Rust store `r` | Macs |
|---|---|
| plain folder with content, no receipt | 12 of 15; largest g1-m16 23.3 GiB, g1-m18 14.9, g1-m02 7.5 |
| empty, no receipt | g1-m14, g1-m20 |
| disk image | g1-m21 |

- **So the folder birth helps only g1-m14 and g1-m20.** On the other twelve `repo run` stops with the sentence of the repair until a plain store is taken over in place. That step is the one that counts. (Earlier I named g1-m07 and m18 as Macs without a store; m18 has one now.)
- Other partitions: one case, g1-m15, `g` (graph), 195 MiB without receipt, its content beside `m` and not below it. By the text of the code such a leftover of the graph, which can be computed again, is meant to go aside.
- Limits: the record cannot tell an empty `fixed.dir` without receipt (as `p` on the hub) from "missing", nor does it always see `plain.dir`. Not known: g1-m01, m04, m05, m12, m13, m19.

## 07:25: a plain store taken over where it lies
Nothing needs to move: in every attached folder partition the content is `m`, and the empty placeholder the mark names is `v`. So the adoption makes an empty `v`, writes the receipt, and gives the mark its name last. Until then the partition is what it was; whoever builds in it keeps every path.

Tried in a private repository (`birth-trial/adopt-in-place.test.ts`, `birth-trial/adopt.ts`):
| Step | Result |
|---|---|
| `repo cargo check` before | exit 0 |
| adoption | 2,021 entries the same: names, inodes, modes, contents, file times |
| opened twice the way `repo run` does it | accepted, 48 GiB, nothing beside `r` |
| `repo cargo check` after, twice | exit 0, same lane |

**Stage:** `repo-run-and-repo-cargo-share-one-store-stage`, 9fff3278cd95d06339e02bda09d21d5fa38338e3bf5121aec65b68ea0944d752, 5 files, laid by `lay-one-store-stage.py`; lands after `a-plain-compiler-store-is-never-moved-stage`. It replaces `the-compiler-partition-is-born-as-a-folder-stage`. An adoption that was cut off is taken up again (in the stage's test, not run yet).

**Not tried:** a whole `repo run` on an adopted store; the adoption of a store of many GiB (the mark does not depend on the size, the first measuring of the content does); a build that runs during it (in the stage's test only a program that writes to an open file).

## Before `repo run` opens (conditions named by fast-landings, about 07:50)
| Condition | State |
|---|---|
| no store is moved | the repair; its tests wait |
| no image where a folder serves | the cure; its tests wait |
| `repo cargo` before and after: plain store | tried, exit 0 |
| … : no store, then a folder | the folder birth is tried on a plain store set aside; with no store at all only the image was tried. TO DO |
| … : folder | tried, exit 0 |
| … : disk image | exit 101 on the hub, already without the cure. TO DO with more free disk, or on g1-m21 by its people |
| one whole `repo run` in a private repository | TO DO, first on a plain store |

The whole `repo run` needs a copy of the whole checkout, not only of `🧰️framework` (that alone took 129 to 196 s today). So it runs when the hub is calm: after the whole read, or tonight.
