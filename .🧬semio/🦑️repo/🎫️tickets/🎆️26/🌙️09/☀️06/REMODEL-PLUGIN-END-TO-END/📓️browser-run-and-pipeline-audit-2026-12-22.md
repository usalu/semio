# 📓️ Browser run and pipeline audit, 2026-12-22

## Browser run (React playground, `?example=demo`, 33 synthetic-orbit photos, 320x240)

| Step | Result |
|---|---|
| Import Frames (Command > Transfer) | 33 photos within about 15 s, with count and Cancel |
| Default settings, stride 5 | only 7 of 33 photos used; almost no matches |
| Stride 1: matching | 86 s, 10,361 matches accepted |
| Stride 1: camera placement | 4 s, 33 of 33 cameras, 598 points |
| Stride 1: bundle adjustment | 135 s, no progress shown |
| Stride 1: dense, fusion, mesh | about 1 s; 17,000-25,000 samples per depth map, 32 fused points, **0 triangles** |

The run reported "Complete, ready to finalize" although the mesh was empty.

The photos were handed to the shell's own file input by a page script (the operating system dialog cannot be driven), served by `🐍️serve-frames.py`.

## Fixed

- `build_engine_params` applied the video sampling stride again to stored frames: photos were dropped, videos were sampled twice (1 in 25).
- `encode_jpeg` panicked on transparent pixels; alpha is now dropped.

## Audit findings (read in the code, not run)

1. Frames above 262,144 pixels and sets above 64 frames are refused.
2. A mesh above 512 vertices or triangles is dropped, and the run still ends as Complete.
3. The texture is limited to 64 px, never shown, and probably not exported.
4. Dense reconstruction uses at most 12 views; voxels have a floor of 0.2 m and 32 cells per axis.
5. EXIF is not read; the focal length is max(width, height).
6. About eleven offered settings have no effect; AKAZE runs ORB.
7. Engine failure text is dropped, so users see a generic failure.
8. The ingest form shows Min Sharpness 0 while the document holds 0.30 (seen in the browser; applying the form kept 0.30).
9. Both import commands sit in a command tab outside the visible strip.

## Video in the browser

- `Import Video` opened no picker: the shared effect decoder (`🎭️actor/🖼️wire-turn`) had no case for `request-media-frames`. Added, with the fixture test `🎠️kernel/🧪️tests/🎞️media-frames-request` and the target `verify-media-frames-request`.
- After the fix an H.264 MP4 (320x240, 5.8 s, recorded in the page from the 33 photos) imported as one stream with 35 frames in about 10 s. A reconstruction from the video has not been run.
