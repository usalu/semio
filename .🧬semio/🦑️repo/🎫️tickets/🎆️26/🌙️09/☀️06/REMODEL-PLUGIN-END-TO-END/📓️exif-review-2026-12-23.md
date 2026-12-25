# 🩹️ Review of the EXIF focal length import (2026-12-23)

Patch: `🩹️exif-review-2026-12-23.patch` (against live at about 20:04, 21 files; `patch -p1` from the repo root). **The Rust in it has never been compiled or run.** It goes further than a review, so its owner should pick from it. `🩹️exif-review-minimal-2026-12-23.patch` (18 files, also uncompiled) is for reference only: the owner began changing the same files in live at 20:06, so it no longer applies. It holds the same reader fixes and per-photo cameras with their tests, without the panel text and without the 0.8 fallback. It also makes "Calibrate cameras" read the lens estimate on the stream's first frame.

For the panel: a "Calibrate cameras" guess is labelled "from the camera", and when only later photos carry EXIF the panel still says "estimated from the image size".

## Findings (read in the code)
1. A photo's focal length is used only when that photo creates the stream; later photos and other lenses get the first value (`🖼️import-frame-payload`).
2. `photos:in` (`🎛️artifact-editor`) ignores EXIF and orientation. Not changed by the patch.
3. An offset calculation in the reader (`🖼️images/📷️photo`) can overflow on 32-bit, so in the browser. Fixed in the patch.
4. Digital zoom is not considered (matters only without the 35 mm tag). PNG `eXIf` is not read. Both added in the patch.
5. Video container metadata is not read. Not changed.

## Parts of the patch
| Part | State |
|---|---|
| Reader fixes (3, 4), plausible range 0.3 to 12 per candidate | uncompiled; fixture of 27 generated cases checked with sharp/libexif and mathjs in Bun, 3 of 3 |
| One camera per photo whose lens or format differs from the stream camera by more than 0.5 % (1) | **uncompiled design proposal**; each such photo adds a calibration and counts toward the 4,096-item edit limit; on a second run these cameras still hold the metadata values |
| Media panel names the source, recorded as a `photo-focal-<camera>` asset | uncompiled; overlaps the owner's own text; texts checked in Bun, 2 of 2 |
| Assumed ratio 1.0 → 0.8 | **leave out**: lands separately with the quality work |

Rust tests to run after applying: `-images` (`exif`, `photo`), `-editor-kit` (`focal`), editor target (`photo`, `calibrat`), `-sfm`, `-reconstruct`.
