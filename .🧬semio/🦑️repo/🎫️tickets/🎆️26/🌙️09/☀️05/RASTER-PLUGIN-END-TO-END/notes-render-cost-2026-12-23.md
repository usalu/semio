# What a render costs with many layers, 2026-12-23 (raster-colour)

From reading source; no timing exists until the measurement below runs. Not compiled.

## What triggers a composite render

| Gesture | Trigger | Images encoded |
|---|---|---|
| Camera move (React: end of pan or pinch, once per frame for a wheel burst) | composite window config changes; composite and navigator render | none |
| One brush stream tick | the preview document carries the painted layer's new image | that one layer |
| Commit, undo, opacity, visibility | document changes | changed images only |

Encoding once per image was already in place (asset transport, `notes-asset-transport-2026-12-22.md`): the memo is keyed by the content digest of the image's child handle and holds it through a `Weak`.

## What every render still does, per window

1. Concatenates the base64 of **all** images into `assetsJson` (`🚪️io/🎞️scene-projection`).
2. `scene_surface` clones the scene, moves the lane out and runs FNV-1a over the whole string (`scene_lane_hash`).
3. `paged_text_carrier` copies it into tree pages.

So a camera move with 20 layers costs no encoding but several passes over every image's base64. Removing that means publishing image bytes by digest on request (`SceneContent` / `prepare_scene_pages_with_content`, today only used for the meshes lane), with the raster windows, `Paint2dHost` and the wgpu host asking for digests they lack. **Not done**: it crosses the guest contract and both hosts.

## Changed now

- The memo was unbounded across undo history (every old image a snapshot still owns kept its encoding). It now keeps the images of the latest projection plus 32 MiB of others, oldest dropped first.
- PNG encoding borrows the pixels (`encode_png_rgba8`); one copy of the whole layer per encode is gone.

## Measurement (release)

```bash
cargo test --release -p semio-s-artifact-raster-raster-io -- --ignored --nocapture render_cost
```

20 layers of 1500×1500. Prints, for first render, camera move, one stroke tick: images encoded, `assetsJson` bytes, projection time, lane hash time, lane split time.
