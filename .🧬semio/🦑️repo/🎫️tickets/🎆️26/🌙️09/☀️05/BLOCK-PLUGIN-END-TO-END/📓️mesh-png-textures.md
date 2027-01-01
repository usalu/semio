# Authored textures in Block mesh PNG output

The named Block PNG export projected textured GLB geometry into the existing
CPU rasterizer but used a constant material colour per triangle. The added
fixture uses an authored textured plane with a neutral 2 by 2 image and an
independent PNG reader. The original exporter generated no primary-colour
interior pixels in run 20270101T120357724Z-14389-rhmlzg.

PNG export now admits embedded PNG, JPEG and WebP base-colour pixels through
the bounded browser image readback. The renderer reuses a decoded image
within a source and caps retained colour pixels across the export. For each
textured triangle it interpolates the authored UVs, respects the texture
coordinate channel, viewport transform and wrap modes, and multiplies the
sampled linear RGB by the authored factor and the existing light rig.
Alpha-masked samples are discarded before occupying depth. Cancellation
releases a previously created bitmap or closes one that arrives late.
The unchanged geometry export tests retain exact textured GLB bytes.

All 27 existing mesh export tests passed in 20270101T120945075Z-20006-jqgc50,
including slice progress and formats for 540,800 triangles. The three
focused PNG tests passed in 20270101T121006663Z-20283-tc5r8s with independent
pngjs decoding and Three texture-coordinate checks, plus bitmap cancellation.
The PNG remains lit by the existing CPU snapshot model. This change covers
base colour and masks. Other material maps, blended transparency, and
mipmapped filtering still require work for full viewport parity.

Real headless Chrome also decoded the four fixture texels through the default
native bitmap path and returned the exact sixteen RGBA bytes with zero page
errors in 20270101T121248771Z-22896-riw4aw. The loopback harness bundles
the current texture helper and the shared native image code. Together with
the exporter fixture this checks the rasterizer and browser decode paths.
The fresh mounted Block Pages flow still needs release admission.


## Translucent base color

The PNG renderer now treats authored glTF BLEND surfaces as a separate raster pass. Opaque depth and outlines settle first. Authored translucent triangles composite back to front in linear RGB, multiplying the base-color factor by texture alpha. The two triangles of a quad share an edge without painting a sample twice. The supersampling resolve weights colors by coverage. Translucent faces skip the opaque outline pass, and a textureless MASK with a factor below the cutoff is omitted. Triangle collection, sorted-run merges and large translucent faces use the existing cancellable progress pacing.

The language-neutral fixture describes a red textured foreground, a blue translucent background and an opaque green occluder. glTF Transform writes the GLBs and PNGjs independently decodes the rendered output. The red reproducer expected alpha 64 and got 255 in run 20270101T122508768Z-37287-0j3jv1. The source regression passed against the layered, reversed-order and occluded scenes in run 20270101T122623370Z-40875-e6jc2c. All 27 mesh export regression tests, including the 540,800-triangle cooperative PNG, passed after the composition refinement in run 20270101T122648633Z-42517-5tfh2s.

The exporter sorts by triangle centroid. Intersecting translucent triangles and stacks of many near-zero-alpha fragments can differ from a per-pixel high-precision renderer. The installed Pages proof predates this change.

The opaque raster loop also had no cooperative yield inside a large single face. The neutral quad reproduced a completed export despite an attempted mid-paint abort in 20270101T123441240Z-74821-6710xs. The raster now checks cancellation and yields at bounded scanline intervals, including for opaque untextured faces. Progress remains monotonic when the work moves between triangles or parts. The five focused PNG tests passed in 20270101T123510908Z-76830-95sf8y.

The final combined mesh export run 20270101T123537242Z-78858-8n6t77 passed all 32 tests, including the 540,800-triangle PNG and mid-face cancellation.
