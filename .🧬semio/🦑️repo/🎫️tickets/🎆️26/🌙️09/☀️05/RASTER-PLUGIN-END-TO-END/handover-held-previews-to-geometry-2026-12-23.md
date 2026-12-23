# Handover: held stroke previews in React (raster-colour → raster geometry, 2026-12-23)

`E` = `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements`, `H` = `E/🖌️Paint2dHost`.

## Files

- `H/✍️editing/📌️held-previews/🟦️.ts` (new): the drop rules, no DOM.
- `H/✍️editing/🟦️.tsx`: holds every finished preview, sends `gesture`/`press`, observes `presses` and the shown picture.
- `H/🖼️images/🟦️.ts`: a transfer in progress finishes and is shown before the newest image is asked; a new key keeps the
  layer's previous picture.
- `H/🧪️tests/🚚️image-content/🟦️.tsx`, `H/✍️editing/🧪️tests/🖱️selection-focus/🟦️.tsx`.
- `E/🗣️Interpreter/🚚️surface-scene-lanes/{⚛️receive,🧊️content}`, `E/🗣️Interpreter/🖼️surface-views`.

## State

TS tests pass (image-content 31, selection-focus 86, editing 138, live-stroke 19). This round is **not type-checked**
(memory hold) and nothing ran in a browser or against a real guest. The 20-stroke tests exercise the drop rules with a
simulated guest and composite in `sharp`; they do not render the overlay canvases.

## What the correlation guarantees

Full contract: `design-image-content-publication-2026-12-23.md`, "Stroke correlation contract". Rust not compiled.

- `presses[layerId]` in `documentSyncJson` (Composite windows), present from the first render on, `{}` when empty.
- `applied`: the image of that layer in this publication, or any later one, contains the stroke. Drop the preview only
  once such an image is **shown**, not when the list arrives.
- `refused`, `withdrawn` (undo): drop at once. Redo lists it as `applied` again.
- Listed nowhere: keep. Exception: dispatched before `oldest`, which counts as contained (256 per layer).
- Per person and session, never stored, never from others: another person's image says nothing about your press.
- Not guaranteed: the order of strokes relative to other people's edits, and anything after a guest restart.

## Open, now yours

Held previews draw above the whole composite; the eraser preview is a checker pattern; a retouch preview can be computed
without still-pending strokes; no memory cap (brush previews are cropped, retouch and gradient ones are full size);
switching to a content tool unmounts the overlay and loses held previews.
