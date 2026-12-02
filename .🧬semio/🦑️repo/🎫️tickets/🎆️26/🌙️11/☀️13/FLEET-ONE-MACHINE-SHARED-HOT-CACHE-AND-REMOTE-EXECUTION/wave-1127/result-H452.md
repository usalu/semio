# H452 fseventsd growth: source and fix (12/02 08:2x) — measurements first

## Measurements (g1-server, no root)
| What | Measured |
|---|---|
| fseventsd footprint | 79 GB at 08:11, 80 GB at 08:2x (`top -l 1 -stats mem`); `footprint -p` is not readable without root |
| Our attached images (`.cache/b/*/m`, 8 here + 6 under `~/.sinc/play`) | **all 14 already have `.fseventsd/no_log` and Spotlight "Indexing and searching disabled"** — images are not the source |
| `/tmp/ss`, `/private/tmp/sg`, `.cache/scratch`, `.cache/test-sandbox` | 1 to 573 entries, 0 to 3 changed in 10 min — not the source |
| `.cache/f` | 92 k files, 310 changed in 10 min; `~/.cache/semio/cas` 150 k files, 16 k changed in 10 min (bounded publish churn) |
| live checkout (without `.git`, images) | 417 files changed in 10 min |
| **`~/.l-H403` (land overlay base of one lane)** | **262 k files with mtime in the last 10 min** (find capped at 400 k) |
| **`~/semio-wave-sp` (lane overlays)** | **105 k files changed in 10 min** |
| cloned roots of one land overlay | `🧰️framework` = 94.5 k files (53.9 k regular files); one land = whole clone (`cp -cR`) **plus whole removal** (`landRemoveOverlayV1`) = about 190 k file events; fseventsd keeps these in memory and never frees them |
Conclusion: the dominant event source is the land overlay lifecycle (clone per land, remove per land), ~20x the live checkout churn. Rate matches the observed +4 GB/h during a busy fleet.

## Fix (stage `/Users/ueli/semio-wave-sp/1201/H452/stage`, 5 files + 2 new)
- Policy `overlay.retain` (schema + `🚉️land/🔣️.json`, true): the lane overlay stays after a run (flow no longer removes it and no longer retires the snapshot base) and the next run brings it up to date **in place** (`landUpdateTreeV1`): a file with equal size and mtime (±2 ms) is untouched, a changed or missing file is re-cloned (mtime restored), links re-pointed, files gone from live removed. Reads write no events. `retain:false` restores the old clone-per-run.
- Safety: marker file `.land-overlay` is removed when a build starts and written when it ends, so a build that died is rebuilt cold (remove + clone). Top-level overlay entries that are not cloned roots (links, mirrors, manifest folders, inputs, root files) are removed and rebuilt each run (hundreds of entries, not 95 k).
- Real measurement: cold clone of `🧰️framework` 59 s; warm update on the unchanged tree **0 files rewritten** (ctime check), 24–28 s of read-only walking on the loaded machine.
- Tests (mirror of the land module, one process, nice 10): land suite 70 → 71 pass (the three tests that expect removal now pin `retain:false`; new retained-overlay flow test: second run keeps the inode of an unchanged file, picks up a new live file, marker present) + new `🧪️tests/♻️overlay-update` (3 pass: updated clone equals a fresh clone by an independent Python sha256 digest `🐍️tree-digest.py`, inode of an unchanged file preserved, cancel and missing-clone cases). Stage-restricted `tsc` over overlay, flow and the new test: no error.

## Not done / next
- Remote worker overlays (`👷️remote-worker`, one folder per request, swept after an hour) still clone whole per request; same `retain` path can be applied by keying the folder per lane.
- Lane staging overlays by agents (`mk-ov.py`, `~/semio-wave-sp/*/ov`) are 105 k events per 10 min: should be updated in place the same way (or use link-farm overlays).
- Retained overlays hold APFS clones on disk (metadata + diverged blocks) until the existing sweep removes them with the checkout; confirm the sweep also drops overlays of retired lanes.
- fseventsd's current 80 GB cannot be shrunk without root; the fix stops growth only once landed. Overlay speed (walk 24 s) can be cut later by trusting a live-change journal.
