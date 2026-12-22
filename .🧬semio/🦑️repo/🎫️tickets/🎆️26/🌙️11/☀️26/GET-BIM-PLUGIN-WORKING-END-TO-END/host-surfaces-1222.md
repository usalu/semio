# host-surfaces, 2026-12-22

## Part 1: no remount while a scene pages in (live TypeScript)

- `🖼️surface-views`: `PagedSurfaceView` holds the last complete scene (spine and lanes as one pair) and renders the
  same host instance with it until the successor is complete; a thin progress bar lies on top. Selection and
  gesture overlay lanes stay live. The first load shows only progress, as before. An outdated load is dropped.
- Tests: `🗣️Interpreter/🧪️tests/🚚️surface-scene-lanes` (`🔣️held-scene.json`). Two stale tests there were repaired
  (selection is an overlay lane; `icon-render` has a lane).
- The idle pointer-move item was not examined; it belongs to host-input now.
- Not seen in a browser.

## Part 2: content-addressed mesh resources

See `mesh-resources-1222.md` and `mesh-resources-1222.patch`.
