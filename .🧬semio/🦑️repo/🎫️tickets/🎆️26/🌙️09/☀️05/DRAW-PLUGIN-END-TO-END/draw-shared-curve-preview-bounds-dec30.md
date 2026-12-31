# Draw effect and preview bounds for Bézier curves

Draw now sizes curve effects and prioritizes pattern previews using the painted quadratic and cubic bounds. The former effect calculation included off-curve control points. For the quadratic regression it doubled the estimated height, and the transformed cubic case likewise reserved substantially more space than the curve occupied. The shared path calculation now supplies bounds for these uses as well as Zoom to Fit, with stroke padding still applied for effects.

The three language-neutral fixtures cover a quadratic arch, a reflected and scaled cubic, and a cubic with a linear derivative. Three.js independently sampled each curve. All three effect checks reproduced oversized bounds in `20261230T161827212Z-13040-8m85of`. The current Canvas2d suite passed 69 tests and 379 assertions in `20261230T161931066Z-30939-7vn9za`. The 17 mounted startup and image tests passed in `20261230T161907011Z-24032-n76kxg`, and the two release witness checks passed in `20261230T161906988Z-24031-1zp3zq`. The new shared path source is required by the release witness.

The exact release producers and native scene compiler remain queued. The cleaner's ignored-file scan is live, with no terminal result observed. Production staging and browser verification remain pending.
