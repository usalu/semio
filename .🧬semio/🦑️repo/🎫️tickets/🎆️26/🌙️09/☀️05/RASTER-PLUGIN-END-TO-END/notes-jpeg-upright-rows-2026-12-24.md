# 🧭️ Rotated photos put upright line by line (`l3-jpeg-upright-rows.patch`, raster-colour, 2026-12-24)

sha256 starts `0418c73d`. Fifth patch of the large-import series: apply after the four in `notes-large-import-rows-2026-12-24.md` (dry run on `/private/tmp/l3` as it stands: clean).

## What changes
A baseline single-scan JPEG with an EXIF orientation (a portrait phone photo) is no longer decoded whole and then copied upright. The row decoder's lines are written straight to their upright place; the store then takes the finished picture as before.

| Rotated picture | Needed before | Needed now |
| --- | --- | --- |
| 24 MP 4:2:0 | 276 MB | 100 MB |
| 24 MP 4:4:4 | 456 MB (refused) | 100 MB |
| 50 MP 4:2:0 (arithmetic, no fixture row) | ~583 MB (refused) | ~207 MB |

These are admission's block sizes without the 80 MiB margin, computed, not measured. Progressive and multi-scan files keep the old path.

## Checked
Rust parses (**not compiled, not run**). The orientation arithmetic matches the whole path's formula for all 8 orientations and sizes 1–7 (checked in Python). The TypeScript admission twin passes the new fixture values under plain `node`; the `bun` test file was not run.

## Laws added
- Each orientation places lines where the whole-picture way puts them.
- A rotated baseline JPEG gives the same bytes on both paths, gives no rows to the store, and closes to empty.
- `admit_upright` / `admitUpright` just fits and just does not (shared fixture).

## Open
The upright buffer is zeroed in one turn (about 200 MB at 50 MP, once per import): not timed.
