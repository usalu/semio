# Draw wheel zoom release verification

Opposing wheel notches now use reciprocal factors in the Draw canvas and native camera token. A hundred off-center notch pairs previously moved the camera by 86.6 world units in the TypeScript fixture. The corrected camera returns to its starting coordinates and scale in either order. The independent gl-matrix oracle checks the cursor anchor and both zoom boundaries. The full mounted input suite passed 58 tests, including the navigator keyboard case, after the test canvas mock began reporting its viewport through the real resize callback. The [implementation report](draw-wheel-zoom-drift-dec30.md) records those runs.

The production Pages Chromium smoke now turns the wheel after redoing a rectangle. It checks that an initial notch visibly changes the canvas, then verifies that ten opposing pairs restore the rendered pixels. It samples the canvas image directly and uses a small colour tolerance to avoid relying on identical PNG bytes. The browser test is loaded by the current pinned acceptance runner, so the existing watchers keep their exact receipts.

- The pixel comparator matched an independent area calculation and refused a canvas resize in `20261230T191948497Z-64910-dn8sfz`.
- Pinned Chromium 156.0.8078.4 delivered trusted wheel events to a controlled canvas. The verifier observed 8.16% of pixels change on the first notch and zero drift after the reciprocal sequence. It rejected a separate run using the former asymmetric factors. Run `20261230T191948481Z-64912-uqvchp` verifies the browser check itself.
- Pages script syntax and the production browser-runner contract passed in `20261230T191948478Z-64911-8z51v8` and `20261230T192002611Z-79928-ogldm7`. The source policy checks the issued native styling token and frontend camera source.

The native camera test remains queued under `20261230T191504080Z-70705-s7g9e6`. Both release producers and all three watchers were confirmed live in `20261230T191958099Z-74066-732hko`. The real Draw browser wheel check still awaits the exact candidate. The Pages checkout still contains the preview.
