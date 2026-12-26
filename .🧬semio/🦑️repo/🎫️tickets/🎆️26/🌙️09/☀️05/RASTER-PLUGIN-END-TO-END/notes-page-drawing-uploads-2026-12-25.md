# Why the page uploads the whole picture on every frame (2026-12-25, by reading; nothing compiled or run)

## Cause of the 180 uploads

`RasterImage::to_peniko` (canvas renderer) wrapped the same pixels in `peniko::Blob::new`, which hands out a new identity on every call. vello 0.9 keeps images in its atlas by identity and uploads only new or dirty ones (`vello_encoding/src/image_cache.rs`), so every rebuilt scene uploaded all 16.7 MB again and took another atlas slot. While a composite is pending the scene is rebuilt every frame.

Fixed in `engine-image-identity-on-l2n.patch` (`bb8daf15`): an image and its clones keep one identity; test added. With it an upload happens only when the composite published new tiles, at most once per frame.

## The other questions

- **Restarts:** `RetainedComposite::invalidate` restarts only when view, layer stack, styles or images differ; progress and viewport do not (the viewport only reorders tiles). Restarts during one edit were not counted at run time.
- **Step count as the brake:** a frame advanced at most 262,144 steps, and a step is one pixel of one compositing command, so one plain layer needs about three steps per pixel (~48 frames at 4 MP). The patch also advances the composite for the rest of the 8 ms decode share of each frame.
- **Only the changed rectangle:** not done. A published picture is still a new image and uploads whole. It needs one long-lived texture per composite, written per finished tile and handed to vello with `override_image` / `mark_override_image_dirty`, so it changes the renderer's image command and the GPU session. The law "one changed tile uploads one rectangle" belongs to that step.
- **PNG:** the published picture is PNG-encoded by the worker (`scene_projection` → `raster_asset_from_semio_image_snapshot`) into the surface's document JSON and decoded again by the page. Raw pixels would change that surface contract; worth it after `list<u8>` crosses as one typed array, since raw bytes are larger. Not done.
- **The three frames of 10, 7.5 and 2.5 s:** still unidentified. A new 4 MP atlas entry per frame may have made the atlas grow and repack; that is a guess. Measure again with this patch and a named engine.
