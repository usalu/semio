# Gradient stop jumps on sheared layers

`🧬️schema/🧮️geometry/🎛️handles/🌈️gradient/🟦️.ts:55–57` offsets stop markers along the world-space axis normal, but then inverse-transforms the marker and projects it onto the local axis. Under shear that normal has a local along-axis component, so even a tiny drag moves the stop substantially. The Rust twin has the same calculation at `🦀️.rs:90–97`. The actual editor gesture uses `gradient_drag` in `✏️editor/🪆️1-any/🎮️commands/🖱️canvas-pointer-down/🎯️tool-context/🦀️.rs:321`.

Reproduction: linear axis `[0,0]` to `[100,0]`, a stop at `.5`, matrix `[1,0,1,1,0,0]`, tolerance `4`. Its marker is `[50,7]`; dragging to `[51,7]` changes the stop to `.44` instead of `.51`. Use `parameter(target, handles.start, handles.end)` in both implementations. The axis-line add-stop case likewise needs projection in world space (`🟦️.ts:59`; Rust line 100).

Add the case to the existing shared gradient-handle fixture and exercise the TypeScript implementation with the existing Bun unit harness and three.js `Line3` projection oracle (`🧪️tests/🔬️unit/🟦️.ts:19–30`). This reproduces and verifies the frontend-side calculation without a Cargo build.

## Fix and verification

Both geometry implementations now project stop movement onto the displayed gradient axis. The retained stop offset advances by the projected pointer delta, so its perpendicular marker gap does not enter the calculation. Inserting a stop from a click uses the same displayed axis. Endpoint movement still uses the inverse layer transform to update the gradient coordinates. Pulling a stop away continues to apply the existing removal threshold.

The shared fixture covers a one-pixel horizontal drag on a sheared layer, a perpendicular move below the removal threshold, and an off-axis click that inserts a stop at the nearest point. The first test reproduced the offset moving from 0.50 to 0.44 instead of 0.51. The three.js projection independently reproduced the expected offset.

- Red regression `20261230T190336096Z-74912-jw3b7c`; two passing TypeScript tests with 140 assertions after the fix in `20261230T190448314Z-48514-brtty3`.
- The Pages native source policy now requires the changed Rust geometry file. Three policy tests passed in `20261230T190448312Z-48515-mgradz`.
- Rust source and tests parsed independently in `20261230T190521236Z-82880-ux4z6e`. The real managed Rust fixture run is `20261230T190448322Z-48516-23fxfj` and was live without a result at the last observation.

Both release producers and staging, acceptance, and promotion were confirmed live in `20261230T190500724Z-61607-psf1cu`. The native test and production browser remain pending. The Pages checkout still contains the preview.
