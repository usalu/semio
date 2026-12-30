# Roundstone bay continuity

The August 2028 normal-weather preview at 1:200 showed a horizontal band across the full width of the water. In the baseline native software render, the dark transition ran from about pixel row 407 through row 424 in a 960 × 720 frame. The old outlook joined the level water to four differently coloured sloping strips that rose from model depth 16 m to 17 m. That steep transition changed both surface lighting and colour.

The Twin Cantilever outlook now has one level water mesh at Y −1.55 m. Its near edge follows the existing beach vertices. Its far boundary joins the five forward bearing points at a horizontal radius of 200 m from the authored eye. Straight chords between samples keep the full width continuous. The relief at radius 203 m uses the existing sampled rise/run for each available bearing. The 200 m reference is the existing illustrative view distance. No offshore terrain data or new measured shoreline is implied. The compact landscape overview still ends at 16 m model depth. No changes were made to sun direction, weather, the camera, the site assets or the browser controls.

## Verification

- The new fixture and test first failed on the old plain strips in run 20261230T072552634Z-73298-90s4h7. The checks require a single horizontal mesh, matching beach vertices and ridge feet, a 200 m distance to every sampled waterline point and unchanged skyline angles. All nine landscape cases passed 7,857 assertions in run 20261230T072812457Z-4303-rbnwv5.
- The 1:50 posed sightline in run 20261230T072748296Z-98902-599qt0 reaches only water along the 12° downward centre ray, at 31.504 m. The expected distance follows from 6.55 m of height divided by the sine of 12°. The upper rays remain clear.
- The same native August outlook was compared before and after in runs 20261230T072558687Z-74632-gd1cpy and 20261230T072648325Z-85493-89qu2q. The horizontal band disappeared. All 67,200 pixels in rows 380 through 449 now share RGB #3b6872. The skyline stayed at the same apparent height. The generated view was removed after inspection.

## Remaining rendering limitation

The larger outlook increases the visible world bounds from roughly 58 to 287 m across the bay. The software renderer fits its 1536 × 1536 sun and overhead shadow maps to all opaque lit geometry. This produces faint stepping in the narrow grass shadows beneath the stone walls and coarser rock contacts, visible at the original 960 × 720 size. The more distant ridge also shades darker. Camera fit does not control these shadow bounds. Further improvement belongs in the shared renderer’s shadow projection or cascades. No browser or GPU comparison was performed.
