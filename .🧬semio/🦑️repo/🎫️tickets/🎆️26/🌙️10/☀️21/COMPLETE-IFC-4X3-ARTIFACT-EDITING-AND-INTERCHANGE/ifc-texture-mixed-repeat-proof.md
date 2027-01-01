# Isolated mixed repeat/clamp Canvas experiment

For repeat-S/clamp-T, the candidate divides the original unwrapped UV bounding box into a middle `repeat-x` image band and two edge bands made from the first and last image rows. Each edge pattern is stretched only in the clamped dimension. Repeat-T/clamp-S mirrors the construction with `repeat-y` and edge columns. The caller must establish the original triangle clip and affine UV-to-canvas transform before calling the experimental painter; wrapping per vertex would change interpolation across a repeat seam. Finite coordinates, 64-image extents, a 4,096-pixel per-axis ceiling and a 1,048,576-pixel total ceiling bound the candidate.

`ifc-texture-mixed-repeat-cases.json` and its schema describe asymmetric 3x2 coordinate cases. Ajv plus the independent Three.js euclidean-modulo oracle passed one case / 13 assertions in `20261231T191748962Z-83713-rdvtwv`, including both axes, negative and outside coordinates, exact analytic band coverage at 0 and the image edge, bounds rejection and a counterexample to wrapping before interpolation. Strict isolated TypeScript checking passed `20261231T191803884Z-86439-z3i6n2`. The analytic test does not execute Canvas.

`ifc-texture-mixed-repeat-proof.ts` is an isolated ticket-only draft, not an installed IFC renderer. Real Canvas pattern sampling, clip-edge antialiasing, strip seams, transformed/reflected triangles, cancellation and cross-browser behavior remain unverified. In particular disabling smoothing is a policy choice requiring visual and interoperability validation. No R369/R370 composition, registry, release or ordinary source was changed. A browser pixel proof is deferred while R369 managed browser admission remains active.

## Prepared real Canvas probe

`ifc-texture-mixed-canvas-browser.ts` is prepared but was not run while R369 managed admission is active. Its schema-backed 3x2 asymmetric opaque/transparent image is projected through a non-axis-aligned affine transform and two adjacent triangle clips. It independently computes UV at each pixel center, nearest repeat/clamp texels, and checks safe interior samples as well as both sides of each clamp boundary and the shared triangle edge. Each mismatch reports axis, pixel, UV and expected/actual RGBA; a seam failure is an actionable result rather than an omitted boundary. It verifies nonempty negative/outside, transparent and opaque sample categories.

Ajv schema validation and harness transpilation passed `20261231T192020233Z-98294-eoa2bc`. Independent geometric sample-coverage preflight passed `20261231T192035793Z-99109-526vy6` for both axes; it does not render Canvas. When browser capacity is available, run:

```sh
repo tools exec --light bun -- './.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️10/☀️21/COMPLETE-IFC-4X3-ARTIFACT-EDITING-AND-INTERCHANGE/ifc-texture-mixed-canvas-browser.ts' --language=en
```

No actual Canvas outcome is asserted.

A separate cached candidate creates at most one body pattern and two one-pixel edge patterns per owned image, canvas context and selected repeat axis. The single-row or single-column strips repeat a constant sample across the clamped dimension. It reuses the same immutable preparation across consecutive triangle draws and checks all required patterns before painting, so a failed allocation leaves the draw untouched. The bounded schema-backed fake-context test passed two cases and 28 assertions in `20261231T192155043Z-3237-01b71a`. The real Chromium harness compiled the cached renderer in `20261231T192218094Z-4306-qgzc4n`. Its cached and original raster paths remain unverified on an actual Canvas until capacity is available.

The cached browser probe reproduced reduced alpha on an internal shared diagonal at screen pixel (28, 37), from expected `[255,0,0,255]` to `[255,0,0,192]` (`20261231T192749548Z-65821-us9lsa`). The precise cause is under test. The next controlled comparison runs the identical mixed sampler under one connected clip, then a solid fill under the same two independent triangle clips (`20261231T195233077Z-43967-3vjlsf`). The original strict shared-edge assertion remains in the normal path.

## Shared sample coverage candidate

The reference compositor quantizes screen geometry to a shared 1/256-pixel grid, uses one top-left owner for every exact edge sample and blends ordered surfaces in premultiplied RGBA before a four-sample resolve. A shared mesh edge remains fully covered even across distinct UV islands. The language-neutral fixture is validated by Ajv and checked by independent Three.js barycentrics. The reference tests passed five cases and 24 assertions (`20261231T200206805Z-47306-hlelw2`), including both mixed wrap orientations, negative coordinates, opacity, cancellation, and source mutation after yielding. The reference is intentionally bounded to test surfaces.

A separate WebGL2 candidate renders on twice the output width and height with the original wrap/clamp sampling semantics, then resolves the four samples on the GPU. Its build preflight passed `20261231T200115160Z-1306-xc0av2`. The managed browser run `20261231T195233077Z-43967-3vjlsf` also exercises the existing two Canvas controls and compares GPU bytes against the reference on the neutral fixture and the affine scene containing the exact failed pixel. No browser outcome or production throughput claim yet. The shipped painter is outside this experiment.

## Chromium GPU result and Canvas clamp seam

Chromium executed the WebGL2 candidate twice (`20261231T195233077Z-43967-3vjlsf` and `20261231T201359564Z-83781-cwid22`). On each axis it exactly matched all 64 neutral fixture pixels and all 1,491 admissible samples of the original affine case. The first failing shared-edge pixel (28, 37) returned `[255,0,0,255]` on repeat S and `[128,0,128,255]` on repeat T. Both managed commands still failed their separate Canvas isolation assertions. First, the two antialias controls differed by one alpha unit at (32, 41). After allowing only that quantization difference in the diagnostic control, the whole-clip Canvas path revealed a second seam at the lower first/body clamp boundary, pixel (36, 61), returning `[255,0,0,159]` where a continuous opaque texel should preserve alpha 255. This seam exists with one polygon clip. The WebGL samples use direct texture addressing rather than those Canvas clamp bands. The production integration and its cross-engine performance and fallback remain open.
