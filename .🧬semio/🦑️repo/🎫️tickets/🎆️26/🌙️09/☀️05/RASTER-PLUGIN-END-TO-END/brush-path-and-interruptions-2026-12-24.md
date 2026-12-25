# Brush path, and what interrupts a long import (raster-colour, 2026-12-24, l2, nothing built)

## Brush: pointer to visible pixels (web renderer, `🖌️Paint2dHost`)
| step | where | cost |
|---|---|---|
| pointermove → coverage of the new segment, on the main thread | `✍️editing/🖌️live-stroke/🟦️.ts` `LiveStroke.extend` | measured below |
| next animation frame → `putImageData` of the changed rectangle onto a layer-sized canvas | `✍️editing/🟦️.tsx` `showLive` | not measured |
| GPU composite of that canvas (mix-blend-mode) | browser | not measured |
| every 16 samples: one `paintStroke{phase:"stream"}` to the guest | `🟦️.tsx` `STROKE_STREAM_BATCH` | does not delay the picture |
| pointer up: commit in the guest, preview held until the new image arrives | guest | turns below |

No guest turn, round trip, tile or item limit lies between the pointer and the visible preview.

Measured (node 24, the real `LiveStroke` module, segments 8 px long):
| layer | brush | first point | per sample, hard | per sample, hardness 0.5 |
|---|---|---|---|---|
| 1000² | 20 px | 0.3 ms | 0.09 ms | 0.05 ms |
| 1000² | 300 px | 3.7 ms | 0.63 ms | 2.66 ms |
| 4000² | 20 px | ≤ 6 ms | 0.03 ms | 0.04 ms |
| 4000² | 300 px | 4.9 ms | 0.63 ms | 2.38 ms |

Each stroke allocates a layer-sized `ImageData`, coverage buffer and canvas (about 144 MB for 4000²). Node allocates lazily, so the browser cost of that first frame and of uploading such a canvas is NOT known; measure it in the browser before changing anything.

## Commit (guest)
Measured publication of a 3-point stroke (binary 0903, l1): items ≈ 2,100 + 4 per decoded KB, copied ≈ 0.4 MB + 2 × decoded RGBA; fits 100², 250² and 512². Turns ≥ max(items / 1,024, copy / 1 MiB):
| layer | publication turns (extrapolated) | at ~4 ms per turn (assumed) |
|---|---|---|
| 1000² | ~18 | ~0.1 s |
| 4000² | ~250 | ~1 s |

Brush size does not change these; it changes the rasterising steps: `RASTER_ONE_ITEM_APPLY_FUEL = 256` (`📬️store-preparation/🦀️.rs:61`) lets one apply step paint about 256 pixels. A 300 px segment of 500 px is ~220,000 pixels, ~860 steps, a few turns. The dominant limit for large layers is `preparation.maximum_items = 1024` against a cost that grows with the whole layer, not with the stroke.

No patch: the preview is already immediate; raising the item grant lengthens single publication units (no time bound inside one), and the real lever is that a commit handles the whole layer (tiles, l3). Raising the 256 is safe-looking but its gain is small and unmeasured.

## What interrupts a long import
**Corrected 2026-12-24** (first version was wrong; found by the image-limits agent, checked here): ordinary commands of one instance are serial (`⌨️typed-command` `ordinary_serial`, `🖱️inline-interaction-and-latest-wins` `ordinary_typed_operation_unsettled`). While an import computes or publishes, a brush stroke, a new layer or a menu command **waits**; it cannot make the import stale. Round-robin never sees it.
- **Undo and redo** do not wait: they take back the previous history edit and make the import stale.
- **A collaborator's edit** also makes it stale.
- The consequence for the user is the opposite of what I first wrote: nothing can be painted until a long import has finished.
- A turn is atomic; cancel is handled between turns.

## Law
`worker-turn-undo-law.patch`, on top of `worker-turn-budget.patch`: undo between long turns holds and the outdated import publishes nothing. It states what reading predicts; if it fails, the reading above is wrong.
