# 🫳️ Why a kick leaves most of the "slack" (by reading, 28 December)

Hub, 06:38: `graph` file 3.69 GiB, used inside 2.76 GiB, slack 953 MiB, given back 3.62 MiB, counted as effective.

## 1. What lies between "used inside" and the file's blocks

"Used inside" is `diskutil info`'s used space of the **one mounted volume** (`📏️usage/🟦️.ts`). The file holds more:

| Cause | Size | Known from reading? |
|---|---|---|
| APFS container metadata | about 1–2 MiB + size/256 (under 20 MiB here) | the repo's own bound: too small to explain it |
| The sibling `semio-trim` and the test file | gone after the kick | yes |
| Snapshots inside the image | could be anything | **no**; the kick deletes none |
| Granularity of the image format: a hole can be punched only for a whole unit of the file; a unit with one live block stays | could be most of it, grows with churn | **no**; the unit of this format is not stated in the repo |
| 4 KiB host blocks | negligible | |

So the figure "slack" is an upper bound of what a kick can return, not an estimate. The blocks a kick frees were mostly returned by earlier kicks or trims. Two measurements would separate the two open causes: `diskutil apfs listSnapshots <mount>`, and container used (size − free) against volume used.

## 2. Should a meagre kick wait longer too?

**Yes.** The test file came back, so the mechanism works; the image simply has nothing more to give, and each further kick costs a 256 MiB write and two volume operations. Proposed rule, on top of `give-back-learns-stage`:

> a kick that returned less than 5 % of the slack it started with counts like an ineffective one (wait 1, 6, 24, 168 h); one that returned 5 % or more resets the count.

The line says it: "gave back 3.62 MiB of 953 MiB slack: left alone for {hours} h". Caveat: the count must not reset just because the slack grew later; with the ladder that ends at 168 h an image gets a new try at least weekly.

**Cases:** hub `graph` (3.62 of 953 MiB = 0.4 %: waits). For g1-m17 (`products`, 174 MiB returned) and g1-m20 (`graph`, worked) I have the returned or the file size but not both figures; their full lines are needed before they can be rows.

Note: with the 20 % share rule of the learning stage, the hub's `graph` (25 %) would still start once.
