# Draw viewport pattern previews

Visible pattern fills and strokes now share the image decode priority used by pictures in the viewport. The canvas resolves both tiles through the current scene's raster asset map and retains measured bounds for immutable pattern records across camera moves. Offscreen tiles and images remain available for background prefetch. When geometry cannot be bounded, the canvas keeps the pattern eligible.

The neutral fixture compares the visible transformed outline against an independent gl-matrix projection. It also checks that a visible fill and stroke start before four distant images, that remaining background assets eventually start, and that panning does not remeasure unchanged pattern geometry. The startup regression reproduced both visible tiles waiting behind the four offscreen pictures in run `20261230T161247817Z-15634-6xzze4`.

The complete Canvas2d suite passed 65 tests and 343 assertions in `20261230T161329384Z-26443-u4vl94`. All 17 mounted startup, layer boundary, and original-demand tests passed in `20261230T161358175Z-34784-9ci9vi`.

The release producers and native scene test still await machine memory. The staged candidate and production browser checks remain pending. The cleaner's active Git child is still enumerating untracked ignored files. The current cleanup source permits that read-only scan up to 900 seconds, and the observed child remained within that bound.
