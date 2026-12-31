# Draw Bézier fit bounds

Zoom to Fit, Zoom to Selection and the navigator now find quadratic and cubic extrema after applying the layer affine transform. Previously the fit included every control point, so a curve could have substantial empty margin around it. The cubic derivative solver handles the linear case and uses a stable quadratic-root calculation.

The quadratic and reflected cubic regressions first failed in `20261230T154758680Z-18762-s100h1`. Both passed after the repair in `20261230T154823858Z-25127-8yk6xr`. The neutral fixtures are sampled independently with Three.js, including the cubic with a linear derivative. The full Canvas2d suite passed 59 cases and 307 assertions in `20261230T154836373Z-28036-lu3w4t`. Both release source-policy checks passed.

The production producers and downstream release gates remain live. A fresh candidate is still absent and the local Pages checkout remains the prior preview.
