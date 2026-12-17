# Layer Shear Browser Fixture

The public Inspector exposes Horizontal shear (`transformShearX`), as well as both scale controls. At unit scale, zero rotation and shear 1, the authored affine is `[1, 0, 1, 1, 0, 0]`. For the independently decoded centered 32 × 32 fixture in a 512 × 512 document, inverse lookup at destination pixel centers maps row `y` to source row `y` beginning at output x `224 + y`. The fixture compares every RGBA byte after setting shear, Undo and Redo and checks that the original image asset identity remains unchanged.

The workflow anchor and transformed syntax passed in `20261213T171300858Z-28085-w53l38`. No browser was started; matrix publication, rendering and history remain unverified.

```sh
RASTER_BROWSER_HEADED=1 repo tools exec --light bun -- '.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️05/RASTER-PLUGIN-END-TO-END/layer-shear-exact-browser.ts' http://127.0.0.1:6186
```

## Headed result

Run `20261213T171411308Z-30185-pn5wsr` passed on 6186. The public Inspector set horizontal shear to 1, preserved the underlying image asset, and matched the independent inverse-coordinate oracle across all 512 × 512 pixels. Undo and Redo matched the exact original and sheared bytes. The sheared PNG SHA-256 was `a21e27c7fb2243e17d8a3b4881dcd3e1fafc445c81c2173edc7a6523620306c8`.
