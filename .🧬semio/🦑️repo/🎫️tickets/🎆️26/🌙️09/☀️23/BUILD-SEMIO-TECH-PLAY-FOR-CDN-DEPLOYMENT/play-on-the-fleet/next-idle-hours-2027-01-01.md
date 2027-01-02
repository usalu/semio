# 📋️ Play: the open light components in the best order for idle hours (1 January 2027)

9 of 68 finished with descriptor: mathematical, nest, stdio-bim, stdio-binary, stdio-documents, stdio-media, stdio-pdf-1-4, stdio-text, stdio-video.

10 rest because of XLSX until its author's work is on live: demonstrator, fem, norm-energy, norm-eurocode, norm-eurocode-ground, norm-eurocode-materials, norm-eurocode-structural, norm-product-data, sequence, vcs. Their lines lie in `rest-until-midday.json`.

49 open, in this order. "New" = own crates nobody has built yet when its turn comes, after the ones above it.

| # | Component | New | MB | Macs | Line | Mark |
|---|---|---|---|---|---|---|
| 1 | acoustic | 2 | 4000 | m10, m22 | in the pool | a file is missing on live; may be red |
| 2 | cad-aec-energy | 2 | 4000 | m10, m22 | in the pool |  |
| 3 | cad-aec-structure | 2 | 4000 | m10, m22 | in the pool |  |
| 4 | cad-spatial-shape | 2 | 4000 | m10, m22 | in the pool |  |
| 5 | stdio-pdf-1-7-editors | 4 | 4000 | m10, m22 | in the pool |  |
| 6 | stdio-pdf-1-7-viewers | 4 | 4000 | m10, m22 | in the pool |  |
| 7 | stdio-pdf | 2 | 4000 | m10, m22 | in the pool |  |
| 8 | imperative-control | 7 | 4000 | m10, m22 | in the pool |  |
| 9 | imperative-effect | 2 | 4000 | m10, m22 | in the pool |  |
| 10 | imperative-logic | 2 | 4000 | m10, m22 | in the pool |  |
| 11 | imperative-math | 2 | 4000 | m10, m22 | in the pool |  |
| 12 | imperative-text | 2 | 4000 | m10, m22 | in the pool |  |
| 13 | imperative | 10 | 4000 | m10, m22 | in the pool |  |
| 14 | forms | 29 | 4000 | m10, m22 | in the pool |  |
| 15 | stdio-image | 39 | 4000 | m10, m22 | in the pool |  |
| 16 | writer | 40 | 4000 | m10, m22 | in the pool |  |
| 17 | cad-aec-building | 46 | 4000 | m10, m22 | in play-pieces.jsonl |  |
| 18 | process-concrete | 35 | 3200 | m18, m07 | in the pool |  |
| 19 | process-metal | 2 | 3200 | m18, m07 | in the pool |  |
| 20 | process-robotic | 2 | 3200 | m18, m07 | in the pool |  |
| 21 | process-wood | 2 | 3200 | m18, m07 | in the pool |  |
| 22 | flow-bim | 60 | 3200 | m18, m07 | in the pool |  |
| 23 | flow-dictionary | 2 | 3200 | m18, m07 | in the pool |  |
| 24 | flow-list | 2 | 3200 | m18, m07 | in the pool |  |
| 25 | flow-logic | 2 | 3200 | m18, m07 | in the pool |  |
| 26 | flow-math | 2 | 3200 | m18, m07 | in the pool |  |
| 27 | flow-primitive | 2 | 3200 | m18, m07 | in the pool |  |
| 28 | flow-draw | 3 | 3200 | m18, m07 | in the pool |  |
| 29 | flow-text | 3 | 3200 | m18, m07 | in the pool |  |
| 30 | playbook | 9 | 4000 | m10, m22 | in the pool |  |
| 31 | reasoning | 35 | 4000 | m10, m22 | in play-pieces.jsonl |  |
| 32 | dag | 13 | 4000 | m10, m22 | in play-pieces.jsonl |  |
| 33 | trinity | 18 | 4000 | m10, m22 | in the pool |  |
| 34 | flow-brep | 43 | 4000 | m10, m22 | in play-pieces.jsonl |  |
| 35 | playbook-procedural | 3 | 4000 | m10, m22 | in play-pieces.jsonl |  |
| 36 | stdio-cad | 32 | 4000 | m10, m22 | in the pool | held by remote-exec behind the trial play-pre-stdio-cad |
| 37 | animate | 48 | 4000 | m10, m22 | in play-pieces.jsonl | lock of the hub on live; may be red |
| 38 | shooting | 45 | 4000 | m10, m22 | in the pool |  |
| 39 | lowpoly | 30 | 4000 | m10, m22 | in play-pieces.jsonl |  |
| 40 | draw | 46 | 4000 | m10, m22 | in the pool | code never built |
| 41 | stdio-mesh | 48 | 4000 | m10, m22 | in the pool | code never built |
| 42 | layout | 52 | 4000 | m10, m22 | in the pool |  |
| 43 | gis | 57 | 4000 | m10, m22 | in play-pieces.jsonl |  |
| 44 | stdio-semio | 60 | 4000 | m10, m22 | in the pool |  |
| 45 | remodel | 67 | 4000 | m10, m22 | in play-pieces.jsonl |  |
| 46 | block | 68 | 4000 | m10, m22 | in the pool |  |
| 47 | wfc | 82 | 4000 | m10, m22 | in play-pieces.jsonl |  |
| 48 | energy | 142 | 4000 | m10, m22 | in play-pieces.jsonl | a file is missing on live; may be red |
| 49 | bim | 256 | 4000 | m10, m22 | in play-pieces.jsonl |  |

## Memory: what is measured, and what to book

| Last step | Real peak, MB | Mac | From |
|---|---|---|---|
| mathematical | 4,676 | g1-m10 | remote-exec |
| stdio-binary | 4,187 | | remote-exec |
| library of stdio-media | about 3,330 (booked with 3,834 on g1-m22, 3,768 on g1-m10) | | computed with the margin of 1.15 |
| describing tool | booked with 4,096 until it came from the cache | g1-m22 | job output |
| four flow extensions (bim, dictionary, list, primitive) | about 1,590 | hub, 26 December | own measurement |

**From the Macs' logs (`remote-exec`, 1 January, morning).** They name a peak only above its budget: 1,536 MB for a library, 4,096 MB for a last step. "At most" is therefore a bound, no measurement.

| Component | Largest crates below the last step, MB | Last step, MB |
|---|---|---|
| stdio-video | `stdio_video` 3,064 and 3,538 | at most 4,096 |
| stdio-documents | docx 3,136, pptx 3,086, idml 1,925 | at most 4,096 |
| stdio-text | its format apps 1,643 to 1,879 | at most 4,096 |
| stdio-bim | `stdio_bim` 4,108 | at most 4,096 |
| stdio-pdf-1-4 | editor apps 2,431, viewer apps 2,433 | at most 4,096 |
| nest | three apps 1,748 to 1,882 | at most 4,096 |
| mathematical | `mathematical` 3,095 | 4,676 |

So not only the last step is large: the library just below it takes 3,000 to 4,100 MB in several components. A piece that stops below the component (`play-pre-…`, 2,560 MB) would meet that too.

**For the open ones no peak is known,** except the four flow extensions above; none of them has been built.

**Rule for the booking:**
- A Mac without three measured libraries of this profile books an unknown one with 3,072 MB: 3,200 is enough (g1-m18, g1-m07).
- With three or more it books 1.15 times their median: 3,996 MB on g1-m10 at 02:17. So 4,000 on g1-m10 and g1-m22; if a piece says "needs about N MB", raise to N.
- A component with a real peak above 4,000 (mathematical, stdio-binary) is to be booked with its own number from the start: 4,700 and 4,200.
- Small ones first also brings the median down.

## How to start it

The lines marked "in the pool" need nothing. The others: `sh start-feeder.sh 16` in this folder adds them in this order; it only writes lines and starts no job. Source: digest `b86da729…900be` (folder `play-whole-folder`, frozen).

## Disk, and what is known of memory (1 January, 23:13)

- **Disk:** `remote-exec` estimates that 48 of the 49 can begin with 15 GiB free and bim with 16, one piece at a time (`play-disk-per-piece-2027-01-01.md` in the shared notes). The rule of 30 GiB holds until the coordinating session changes it. Free disk comes from `free-disk-now.json` in the shared notes: take `lowestOfTenMinutesGiB`, refuse a Mac whose state is `silent`, check `writtenAt` first. g1-m22 had 7.4 GiB at 23:13; the 24.8 named earlier was 17 hours old and wrong.
- **Memory is the tighter limit:** 37 pieces book 4,000 MB on g1-m10 and g1-m22. g1-m10 could grant at most 3,811 between 23:03 and 23:12; build agent and sync of g1-m22 are off.
- **Measured besides the four flow extensions:** only flow-brep, last step 2,925 MB (hub, 26 December). These five were measured with `release+lto-off+cgu-16`, most likely not today's `lean` profile, and as the largest single process.
- **No peak known:** flow logic, math, draw, text; process concrete, metal, robotic, wood. First to measure: flow-logic and one process piece.
