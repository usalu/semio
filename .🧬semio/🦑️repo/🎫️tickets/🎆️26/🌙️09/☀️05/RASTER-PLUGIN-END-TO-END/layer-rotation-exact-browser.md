# Layer Rotation Browser Fixture

The ticket-only fixture drives the public Inspector Rotation control on an asymmetric 32 × 32 imported image. Its independent pixel permutation expects the centered layer rotated clockwise by 90 degrees on the 512 × 512 export. It checks the layer matrix and retained source image identity, exact exported pixels, Undo and Redo, and a fresh editable archive reopen followed by a second transform and Undo.

The transformed workflow anchor and syntax passed in run `20261213T170313937Z-20562-0l54c6`. No browser was started; runtime behavior remains unverified.

```sh
RASTER_BROWSER_HEADED=1 repo tools exec --light bun -- '.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️05/RASTER-PLUGIN-END-TO-END/layer-rotation-exact-browser.ts' http://127.0.0.1:6186
```

## Headed result

Run `20261213T170459295Z-22198-qkhp0n` passed on 6186. The public Inspector read back the +90° layer matrix and retained the source image asset key. Sharp confirmed exact complete RGBA after rotation, Undo, Redo, fresh editable archive import, resetting to zero and Undo in the reopened document. The rotated PNG SHA-256 was `0b30b37c46700c1abf59826dd3fe6d57e060353b4c326866aa27d7cdadb3c32a`.
