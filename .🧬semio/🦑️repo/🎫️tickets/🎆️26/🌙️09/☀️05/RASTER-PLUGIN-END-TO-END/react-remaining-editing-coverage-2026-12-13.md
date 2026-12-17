# React Raster Remaining Editing Coverage

## Highest-priority distinct gap

Painting at a known image pixel after navigating the camera is not established by the current browser evidence. The 6166 wheel run checks the live camera law and unchanged PNG, then the ordinary archive workflow; its wheel block in `🔬️raster-browser-workflow.ts` ends after the unchanged-PNG assertion and does not draw at the transformed point. The separate spatial-position run moves a layer and compares its exported pixels, but does not paint after that transform. Navigator recenter likewise checks unchanged output, not coordinate-correct subsequent editing. A user can therefore navigate successfully yet paint at an unintended location without these results detecting it.

Start with the existing normal React workflow entrypoint `🔬️raster-browser-workflow.ts` and `RASTER_CHECK_WHEEL_ZOOM=1`; extend the wheel block after its current pixel-preservation check. On a fresh deterministic 32×32 imported PNG with a known flat color, select Brush, use the measured live camera and canvas bounds to project a chosen intrinsic pixel well away from edges, perform a pointer stroke there, export and independently decode through the existing Sharp oracle. Assert that the target pixel changes, a distant control remains identical, and the changed-pixel bounding region agrees with the expected stroke footprint. Undo must restore the exact pre-stroke PNG; redo must restore the exact post-stroke PNG. Repeat after a real pan if the fixture can observe camera state, then exercise archive reopen. The existing wheel check instruments the host module to capture camera before/after; a subsequent paint assertion must use the actual observed camera and rendered placement rather than assuming a screen midpoint. Serialize this headed check against the live 6167 preview when available.

## Classification

This is missing end-to-end evidence, not a proven product defect. The React camera and spatial position checks have passed separately, and the existing model/gesture tests exercise coordinate transforms. No browser, build, server change, or product edit was made for this comparison. Long Wand/cancellation cleanup and flatten latency are independently observed product performance limitations documented in `raster-productive-editing-2026-12-12.md`; they should not be conflated with the untested coordinate workflow.

## Other distinct unverified scope

Acceptance includes convolution filters, layer deletion and ordering, pan, multilanguage UI, and multi-user behavior. The current productive-editing record does not provide equivalent fresh React end-to-end pixel/history evidence for each. Existing grouped drag and keyboard archive round trips and Escape cancellation are now covered and should not be treated as gaps.
