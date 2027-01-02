# 📋️ Play: disk and memory of the 49 open pieces, and the smallest safe rule (2 January 2027, 02:05)

By reading only; nothing was started. None of the 49 has been built with the release profile of today, so "measured" is said wherever a figure is one, and all else is an estimate.

## Answers

1. **30 GiB is a spoken rule, not a measured need.** It stands in no program for play: `pool-worker.py` itself asks for 12 (18 on g1-m17 and g1-m22). The finished play jobs used 0.5 to 3.3 GiB, one that compiled everything 4.9.
2. **15 GiB is too little on its own, though, for a reason outside the job.** The build on the Mac keeps a reserve free (6 % of the disk, at most 15 GiB: 13.5 GiB on a 256 GB Mac) and grants a new working folder only if about 4.4 GiB more fit. Together 17.9 GiB, less what old, unused working folders on that Mac can give back.
   - Seen on g1-m07: jobs were refused at 9.0 to 12.3 GiB free, one of them for six minutes; others got their folder at 12.2 to 14.3, probably because old folders could go. So below 18 it is luck.
   - Read in the code of today: `disk-watermark` (reserve), `lanes` (4 GiB at least; 4,507 MiB was asked on g1-m07). The job outputs name the 4,507, not the reserve; that both belong together is my conclusion.
3. **Memory decides, not disk.** By estimate 16 pieces fit into 4 GB, with flow-brep and probably 8 more; 6 are at the edge; 18 do not fit.

## Proposed rule

- **Start at 18 GiB free** (lowest of ten minutes, from `free-disk-now.json`); `bim` at the figure in its row. One play piece per Mac at a time; before the next one the disk is read again.
- **Stop at 10 GiB** on every Mac. Today `pool-worker.py` hands over 8, and 15 on g1-m17 and g1-m22; with a start at 18 the 15 would end a piece that only uses its 3.3 GiB.
- Everything else stays: ten quiet minutes, nobody waiting, calm memory, store under 200 ms.
- **Memory:** group A with 3,200 MB, or 4,000 where the Mac books unknown libraries higher (g1-m10, g1-m22), until `remote-exec`'s repair lets a booking grow. After three measured pieces of group A the booking follows the measurement.
- Below 25 GiB a Mac clears its own store of finished units. That costs minutes, not safety; the use in the table already counts with an empty store.

## The groups

| Group | Pieces | What is known of memory | Into 4 GB? |
|---|---|---|---|
| A, small extensions | 16 | four measured at about 1,590 MB (hub, 26 December, without LTO, another level of optimisation) | yes, by estimate |
| B, extensions with file formats, acoustic | 8 | flow-brep 2,925 measured; the others unknown | probably |
| C, stdio | 7 | finished sisters: library 2,431 to 4,108, last step up to 4,187 | at the edge; stdio-image probably |
| D, whole plug-ins | 17 | of six comparable ones five took 4,553 to 5,105 in the last step (mathematical 4,676, note, raster, procedural, flow); nest stayed below 4,096 | no, 4,700 to 5,300 to be booked |
| E, energy | 1 | its crates `energy_model_mutations` 7,089, `_initialization` 5,600, `_snapshot` 4,464 (list of large crates) | no; belongs to the heavy ones |

**A doubt about group A:** three sourcing extensions with as many crates (544 against 543) stand in the list with 4,116 to 4,221 MB; the profile is not named there. So the first piece of group A is the test: if it stays below 2,000 MB, the estimate holds.

**Changed by this:** energy counts as heavy from now on: 48 light ones open, 16 heavy. (Its three figures name no profile either, but 7,089 is far above 4,096.)

## The order, small ones first

"New" = own crates nobody has built when its turn comes. "Uses" = 3.3 GiB plus 9.1 MB for each new crate, as in `play-disk-per-piece-2027-01-01.md`. "Start" = 18, or reserve plus use where that is more.

| # | Group | Component | New | Uses, GiB | Start, GiB | Largest step, MB | Into 4 GB? |
|---|---|---|---|---|---|---|---|
| 1 | A | cad-aec-energy | 2 | 3.3 | 18 | about 1,600 (estimate from the four measured ones) | yes |
| 2 | A | cad-aec-structure | 2 | 3.3 | 18 | about 1,600 (estimate from the four measured ones) | yes |
| 3 | A | cad-spatial-shape | 2 | 3.3 | 18 | about 1,600 (estimate from the four measured ones) | yes |
| 4 | A | imperative-control | 7 | 3.4 | 18 | about 1,600 (estimate from the four measured ones) | yes |
| 5 | A | imperative-effect | 2 | 3.3 | 18 | about 1,600 (estimate from the four measured ones) | yes |
| 6 | A | imperative-logic | 2 | 3.3 | 18 | about 1,600 (estimate from the four measured ones) | yes |
| 7 | A | imperative-math | 2 | 3.3 | 18 | about 1,600 (estimate from the four measured ones) | yes |
| 8 | A | imperative-text | 2 | 3.3 | 18 | about 1,600 (estimate from the four measured ones) | yes |
| 9 | A | flow-bim | 69 | 3.9 | 18 | 1,590 measured | yes |
| 10 | A | flow-dictionary | 2 | 3.3 | 18 | 1,590 measured | yes |
| 11 | A | flow-list | 2 | 3.3 | 18 | 1,590 measured | yes |
| 12 | A | flow-logic | 2 | 3.3 | 18 | about 1,600 (estimate from the four measured ones) | yes |
| 13 | A | flow-math | 2 | 3.3 | 18 | about 1,600 (estimate from the four measured ones) | yes |
| 14 | A | flow-primitive | 2 | 3.3 | 18 | 1,590 measured | yes |
| 15 | A | flow-draw | 3 | 3.3 | 18 | about 1,600 (estimate from the four measured ones) | yes |
| 16 | A | flow-text | 3 | 3.3 | 18 | about 1,600 (estimate from the four measured ones) | yes |
| 17 | B | acoustic | 2 | 3.3 | 18 | unknown | probably |
| 18 | B | cad-aec-building | 46 | 3.7 | 18 | unknown | probably |
| 19 | B | process-concrete | 33 | 3.6 | 18 | unknown | probably |
| 20 | B | process-metal | 2 | 3.3 | 18 | unknown | probably |
| 21 | B | process-robotic | 2 | 3.3 | 18 | unknown | probably |
| 22 | B | process-wood | 2 | 3.3 | 18 | unknown | probably |
| 23 | B | flow-brep | 48 | 3.7 | 18 | 2,925 measured | yes |
| 24 | B | playbook-procedural | 3 | 3.3 | 18 | unknown | probably |
| 25 | C | stdio-pdf-1-7-editors | 4 | 3.3 | 18 | sisters: library up to 4,108, last step up to 4,187 | at the edge |
| 26 | C | stdio-pdf-1-7-viewers | 4 | 3.3 | 18 | sisters: library up to 4,108, last step up to 4,187 | at the edge |
| 27 | C | stdio-pdf | 2 | 3.3 | 18 | sisters: library up to 4,108, last step up to 4,187 | at the edge |
| 28 | C | stdio-cad | 32 | 3.6 | 18 | sisters: library up to 4,108, last step up to 4,187 | at the edge |
| 29 | C | stdio-image | 39 | 3.7 | 18 | its libraries 2,760 measured; last step unknown | probably |
| 30 | C | stdio-mesh | 71 | 3.9 | 18 | sisters: library up to 4,108, last step up to 4,187 | at the edge |
| 31 | C | stdio-semio | 68 | 3.9 | 18 | sisters: library up to 4,108, last step up to 4,187 | at the edge |
| 32 | D | playbook | 9 | 3.4 | 18 | expected 4,500 to 5,100 | no |
| 33 | D | imperative | 10 | 3.4 | 18 | expected 4,500 to 5,100 | no |
| 34 | D | forms | 28 | 3.6 | 18 | expected 4,500 to 5,100 | no |
| 35 | D | writer | 28 | 3.6 | 18 | expected 4,500 to 5,100 | no |
| 36 | D | lowpoly | 30 | 3.6 | 18 | expected 4,500 to 5,100 | no |
| 37 | D | reasoning | 35 | 3.6 | 18 | expected 4,500 to 5,100 | no |
| 38 | D | dag | 13 | 3.4 | 18 | expected 4,500 to 5,100 | no |
| 39 | D | trinity | 18 | 3.5 | 18 | expected 4,500 to 5,100 | no |
| 40 | D | shooting | 45 | 3.7 | 18 | expected 4,500 to 5,100 | no |
| 41 | D | animate | 18 | 3.5 | 18 | expected 4,500 to 5,100 | no |
| 42 | D | draw | 46 | 3.7 | 18 | expected 4,500 to 5,100 | no |
| 43 | D | layout | 52 | 3.8 | 18 | expected 4,500 to 5,100 | no |
| 44 | D | gis | 57 | 3.8 | 18 | expected 4,500 to 5,100 | no |
| 45 | D | remodel | 67 | 3.9 | 18 | expected 4,500 to 5,100 | no |
| 46 | D | block | 68 | 3.9 | 18 | expected 4,500 to 5,100 | no |
| 47 | D | wfc | 82 | 4.0 | 18 | expected 4,500 to 5,100 | no |
| 48 | D | bim | 256 | 5.6 | 19.5 | expected 4,500 to 5,100 | no |
| 49 | E | energy | 142 | 4.6 | 18.5 | one crate alone 7,089 | no |

## First steps, once both of you agree

1. `cad-aec-energy` on one Mac alone: read its peak and disk, compare with the table.
2. Then one process piece, because four pieces hang on that figure.
3. The rest of A and B, then C. D waits for Macs that can give 5 GB, or for smaller last steps (`lean-builds`).

## Where it could run

Free disk at 01:43: g1-m10 21.1, g1-m16 32.2, g1-m17 27.7, g1-m20 18.1, g1-m21 176.3; below 18: g1-m07 15.7, g1-m22 11.3, g1-m18 11.1. The lines in the pool name only g1-m07, m10, m18 and m22. Of those, g1-m10 alone has the disk. After the user's word of 2 January g1-m16, m17, m20 and m21 could be added; whether each of them can take our jobs is not checked here.

**Memory at 02:06:** none of them could start even a piece of group A. The most any of them could grant was 2,969 MB (g1-m10), 3,200 are needed.

## Checked by `remote-exec` (2 January)

- **Agreed:** start at 18 GiB (`pool-worker.py` now asks for it before a build), the groups for planning, and `cad-aec-energy` first, alone on one Mac.
- **Stop at 10 GiB:** done, except on g1-m17 and g1-m22. Their 15 protects unsent work, and they take no play for now.
- **Group D** has to be booked in full from the start until the repair that lets a booking grow is released; its tests are running.
- **Macs:** only g1-m10 for now. Not g1-m16 (memory), m17 (on hold, unsent files), m20 (unsent files, old records, old code), m21 (sync off, 12 calls waiting, 44 GB of swap unexplained). g1-m14 comes next, with 39.8 GiB free and calm, once its folders are secured.
- **Still open:** the word of the coordinating session on the disk rule and the rank files.
