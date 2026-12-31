# Draw SVG effects on radius-corrected arcs

An SVG path can specify radii smaller than required to connect its endpoints. The exported SVG path expanded those radii according to SVG rules, while Draw's emitted filter region still used the uncorrected radii. A valid painted portion of the arc then became fully transparent in the downloaded SVG.

The JavaScript and native SVG writers now keep the current point and subpath start during the existing one-segment scan. They use the actual transformed arc extrema when sizing the filter region and retain effect and stroke padding. This avoids collecting or resweeping the path. The native writer reuses the scene geometry library and the production source policy requires its updated files.

The shared fixture records the expected filter rectangle and an interior pixel. Sharp independently rendered the before-fix SVG in `20261230T163527377Z-6083-losilh`, where the intended opaque pixel was transparent. The full funded JavaScript SVG and borrowed scene suite passed 13 tests and 65,301 assertions in `20261230T163618312Z-20695-equk1j`. Both release source policy tests passed in `20261230T163712925Z-36266-0m75hj`.

The native writer test for the same filter rectangle is registered in live run `20261230T163712932Z-36265-w7qk0j`, with no native result yet. The canonical production jobs are still in host admission, and the local Pages manifest remains the preview.
