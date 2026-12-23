# wgpu half of images by content (2026-12-23): prepared, not applied

`colour-wgpu-content-apply.py` (`python3 -I … [--check]`): 38 anchored edits in 26 files, 8 new files, 3 `Cargo.lock`
entries. No source file was changed. No framework budget changes: one publication carries what it did.

## What it does

- Content per paint surface (`🌳️tree/🍃️nodes/🎨️paint-content`), fed at reconcile; a `progress` entry in the scene's
  lane list changes exactly when the surface has to paint or ask again.
- Attach: ledger by opaque `digest`; only `image/png` is decoded; an unchanged digest is never uploaded again; a key
  renamed by the document carries the previous picture; keys are released only when nothing names them.
- One cache by digest for all paint surfaces; unnamed contents are kept up to 64 MiB, so undo and a second surface
  ask nothing.
- Pictures of visible layers are asked for first; unrequested pushed pages are accepted.
- `gone`: asked again with each new publication, three times per manifest, then "Image unavailable".
- No previous picture: a flat one (theme `muted`, the row's size, 512 without one).
- While something is missing: EN or DE sentence, percentage, bar and Cancel/Retry, with `status`, `progressbar` and
  `button` accessibility nodes; Escape cancels.

## Advertisement

Decided from `publish_raster_scene`: a content receiver gets the paged pipeline, where `documentSync` and
`pixelSelection` stay inline only up to about one resource page and are paged beyond. So wgpu merges paged paint
lanes (page by page, the previous text stays until the new one is whole) instead of changing the advertisement.

## Next request ahead: not possible

A body has one request set and one render in flight, and a resource has one requested offset, which depends on what
the last publication carried. Already done: up to 16 resources and 768 KiB are asked at once, more than one
publication carries, so the next render has its request. At about 384 KiB of a large image per publication, 60 MiB
takes on the order of 160 publications; progress and Cancel cover that, tiles or a transport change would shorten it.

## Anchors in the other session's files

One: `🗺️surface/🎨️paint/📥️image-upload/🦀️.rs`, after `uploads_pending` (adds `show_placeholder_key` and
`image_key_identity`). Nothing in `✍️gesture`, `🖥️raster-host` or wgpu `🖌️paint2d`.

## Verified

- `--check` passes; applied to a copy, all 28 Rust files parse (rustfmt) and a second run exits 2.
- Both TS twins pass under the installed vitest (3 tests) with `bun:test` swapped; `bun` is not on PATH.
- Not verified: no Rust was compiled or run.

## Open

- After applying: `repo` checks and tests for the UI contract, retained tree, shell-dock, ui-engine, scene-render and
  engine-attach-tests-2 crates.
- No test: the drawn status, the Cancel click, Escape, the accessibility nodes (they need a painted window). That
  Escape reaches the paint key route and that a repaint follows a click are read from source, not seen.
- A flat picture is a real buffer in the host; painting on it is untested.

## Follow-up: what is missing, previews, transfers (2026-12-23, applied, not compiled)

- No flat picture for the first image of a layer or mask that had none; other missing pictures get one after 300 ms
  (`PAINT2D_PLACEHOLDER_DELAY_MS`, the idle renderer wakes through `paint2d_placeholder_deadline_ms`).
- The compositor treats a pixel layer without its picture as transparent and a mask without its picture as absent
  (before, a missing mask picture failed the whole composite).
- A decode that has begun is never dropped by a newer picture of the same key; decodes not begun are skipped.
- A shared key shows the installed picture of its source at once, also while the source still decodes.

### Needed for "every finished preview stays until an image containing it arrived" (not implemented)

Nothing publishes a correlation yet (guest `🎞️scene-projection`, React `Paint2dHost` compare digests only).

1. Every edit (brush, pencil, eraser, gradient, retouch, streamed or not) carries a press id the host mints; today only
   streamed strokes carry `gesture`.
2. Each assets row (or each layer) lists the press ids its pixels contain (bounded, newest last). A preview goes when the
   installed picture of the key the layer names belongs to a row that lists it.
3. A press the editor refused or that undo removed before its picture arrived must be told apart from one still in
   work: publish the highest processed press per surface, or a refused/withdrawn list. The native host also needs the
   refusal message routed by press id.
4. Host: `⏳️settling` holds a list in release order instead of one slot, retouch previews replayed over one base.

### Present defect in the held preview (`✍️gesture/⏳️settling`, left as asked)

`advance_settling` ends a preview when the layer names a key that has any picture (`renamed`) or the old key is gone
(`replaced`). A repainted layer whose bytes are still coming now gets its new key with the previous picture shared under
it, so the preview goes while the pre-stroke pixels show. Condition needed: the picture of the key the layer names now
is present and is not the one seen at release (`Arc::as_ptr` differs from `seen`).

### Also open

- Content transfer of a superseded reference: `SceneContentStore::want` drops its partial pages and the guest answers
  only current images, so a large image repainted faster than it travels never completes. Needs the guest to keep
  serving the reference in transfer.

## Held previews (later the same day)

Implemented; any "not implemented" statement above about holding stroke previews is out of date. Not compiled. Rules in
`design-image-content-publication-2026-12-23.md`, "Stroke correlation contract". Open: a failed publication or a guest
restart leaves a preview until eviction; an image shared by two layers gets an overlay instead of a patch; each release
copies the layer picture once (not measured).
