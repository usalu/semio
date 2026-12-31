# 🪜️ Order of the TypeScript stages for one disk total (30 December, not for the user)

Page for the user: `disk-budget-proposal-2026-12-30.md`. Nothing below is built. "Read" = from code; "inferred" marked.

## Stage 1: the number and the watcher. Removes nothing.

- **Where it runs:** in the worker's fleet-collect pickup, beside `relieveFleetCollectPressureV1` (read). No new program.
- **The number:** `total = min(94, size - 24 - other - 30)`, `other = size - free - ours`. `ours` = allocated blocks of the image files (`.cache/b/*/fixed.dmg`, compiler lanes), the content store's own census figure, the ledger's recorded sizes, the plain Rust store's lane sizes, plus booked bytes from `disk-reservations`. No walk of a whole tree: the mesh census walks 2.6 million files in 3 minutes (m12 record), too dear every minute. **Inferred:** cheap figures every 10 minutes are enough; booked builds are read each time.
- **What it reports, per machine:** size, free, other, ours per area with its share and age of the figure, booked, total in force, "under 32", and what stage 2 **would** remove: collector, items, bytes, and why each is allowed (dry run of the existing collector).
- **Where:** one small file of its own that the worker publishes with its other records (`origins/<machine>/disk-total.json`), plus one line in the worker's own output when the verdict changes. Not in `fleet status` at first: its summary has a Rust twin (read: `🚢️fleet-status/🧮️aggregate/🦀️.rs`), which would make the stage wait for the native release.
- **Before landing** (rule of 29 December, 07:55): measured memory and the list of what it opens. `stage-reach.py` clean.
- Two days of records.

## Stage 2: collecting, one area at a time, each its own landing

1. Content store (`store-keeps-the-floor-stage`: finish its tests first).
2. Ledger folders and superseded dependency generations (collectors exist).
3. Built products that nothing holds.
4. Plain Rust store `.cache/b/r/m`: oldest lanes first (`cargo-stores-stage` finds the store; the lane order is new).
5. Last: the mesh's emergency step stops removing the whole Rust cache while the orderly steps can still give room. It touches the sync's digest.

## What would make us not switch collecting on

- `other + ours + free` misses the disk size by more than 5 GiB on a machine (clones counted twice, or an area not seen).
- Any item in the "would remove" list that is in use, held, unsent, set aside, lost, in recovery or of unknown origin. One is enough. Law `🛟️work-stays` extended first.
- It would clean the same area more than twice an hour, or refill follows removal (churn): the shares are too small.
- Most machines under 32 by their own figures: cleaning cannot help; the question goes to people.
- The watcher itself costs more than its booked memory, or delays the pickup.
- The figures swing by more than 10 GiB between readings without a cause we can name (swap, git packs).

## Not known

How `~/.l` divides into ours and hand-made folders on m11 and m12; whether workers use the compiler lane; cost of each share in units compiled. The watcher can answer the second and third only if it also records compile counts beside the sizes.
