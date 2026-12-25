# 📓️ Capture inputs (track `inputs`)

SUB = `✏️s/🔌️plugins/📸️remodel/🗿️artifacts/📸️remodeling/🏅️standards/🔖️1/🪆️subsets/✳️any`, E = `SUB/✏️editor`.

## State

**Not yet compiled or landed**, except where said. Staged in `~/.rb/work/inputs/new` (three-way base `~/.rb/work/inputs/base`).

| Piece | Where | State |
| --- | --- | --- |
| Per-action import limit 1792 chunks, restore of two reverted files, `photos:in` test | live and `~/.rb/work/base` | uncompiled |
| `framePriors`, `placement`, `region` + 4 mutations, all wire formats | staged | TypeScript suites passed in a scratch overlay; Rust not compiled |
| Pose files (COLMAP text/binary, `transforms.json`, CSV; COLMAP and `transforms.json` writers) | `E/⚙️engine/📷️camera/🗂️pose-files` | three.js oracle passed (269 numbers) |
| Depth (16-bit PNG, PFM, EXR), confidence, masks, alpha | `E/⚙️engine/🖼️images/🥽️depth` + framework pixels | sharp/three oracle 5 pass |
| GPS, time, XMP attitude, MP4/MOV location and lens | `E/⚙️engine/🖼️images/📷️photo/🛰️capture-metadata` | fixture written by sharp; MP4 boxes hand-built after the specification |
| One import: sorting, summary notice, pose cameras, panels | `E/🎮️commands/🖼️import-frame-payload`, panels | written only |

Test log: none of the Rust tests has run yet.

## Conventions

- Poses are camera-to-world; camera axes x right, y down, z forward (OpenCV/COLMAP). `position` is the camera centre in the file's world frame. COLMAP (world-to-camera) and `transforms.json` (OpenGL axes) are converted.
- Pose CSV: `name,x,y,z` with `qw,qx,qy,qz` or `yaw,pitch,roll` (z-up; zero looks along +X; yaw counter-clockwise about +Z, positive pitch up, positive roll lowers the right side).
- A pose part with no stated accuracy is **fixed**; with one it is refinable.
- Intrinsics are pixel-corner; pose-file cameras are scaled to the stored picture.
- Depth is z-depth in metres = 16-bit value × `metresPerUnit`; 0 = unknown. 16-bit PNG defaults to 0.001 (`depth_unit_scale_factor` of a `transforms.json` in the same import overrides); float input is quantised.
- Mask: 0 = ignore. Alpha wins over luminance.
- `region` is in reconstruction coordinates, before `placement`; world = scale·R·p + translation.

## Names

Companions are matched by file stem, case-insensitive, unambiguous only: `x.mask.png`, `x_mask.png`, `masks/x.png`; `x.depth.png`, `x_depth.png`, `x.pfm`, `x.exr`, `depth(s)/x.png`; `x.conf.png`, `x_confidence.png`.

## Limits

- WebP, HEIC, AVIF, TIFF, GIF, BMP stills are refused with a notice naming the format.
- Pose files of one import: 8 MiB together as picked. COLMAP needs cameras and images; `points3D` is read by the parser but not imported into the document.
- A pose camera assumes the picture's stored orientation; COLMAP ignores EXIF rotation.
- Video: container location and lens are parsed but not yet stored on frames (the browser path hands over decoded frames only).
- Delete of an asset that a frame record names is refused.
- Engine use of the records (`set_priors`) belongs to the quality track and is not wired; the mapping in run ingestion is open.

## Landed 2026-12-24, about 03:45 (this section replaces the earlier "uncompiled" remarks)

- Landed into `~/.rb/work/base` and live: schema (mutation is `set-frame-prior`, not `record-frame-prior`: `record` is no approved verb), images, camera, import command and panels, per-action import limit, pixels depth functions (`🔲️pixels`, live only).
- Tests, built from the base snapshot plus this track in `~/.rb/rm`: schema crates (model 2, model-diff 14, mutations 26), camera 22, editor-kit 11, cmd-ingest 1, editor lib 10 (includes the import limit), images 60, editor integration with filters `panels photo import photos_in calibrat`: 54 passed, 1 failed, 1 ignored.
- The failure is `add_stream::a_settled_add_stream_appends_one_uncalibrated_stream_the_media_panel_counts`: it expects "Streams: 0", which the current Media panel no longer renders. Not fixed here.
- Not run: the pixels test `🧪️companion/🌫️depth-samples` (left in `~/.rb/work/inputs/new`, not landed), any build of live itself.
- Live differs from the base in the import command and terminology: live had lost the mixed-camera matching; both now carry it together with g1-m21's model import.
- `~/.rb/rm` was given live's per-action import limit (`🎞️media-jobs`, two call sites in the staging actions); originals in `~/.rb/work/inputs/rm-backup`.
- Still open: mapping frame priors into the reconstruction run.
