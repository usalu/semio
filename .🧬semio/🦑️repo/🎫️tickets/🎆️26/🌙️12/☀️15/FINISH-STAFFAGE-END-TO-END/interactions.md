# Staffage website follow-up

The earlier end-to-end checks covered catalog routes and standard views. They missed named floor plans and short desktop layouts. These checks measure the rendered drawing and hold model responses back to exercise those cases.

## Floor plans

Named building drawings now use the same zoomable stage as standard plans. Switching to a standard view clears the named drawing. The stage handles the zoom buttons, wheel, pinch and drag. The playground keeps placement dragging separate from panning the sheet. When a second finger takes over before the browser delivers the first capture event, the stage cancels the tentative placement drag.

[The Chrome interaction check](zoom.mjs) opens the slope cantilever house, checks the rendered width of its cellar plan after clicking Zoom in, then zooms and pans that plan and the standard top view. It adds the house to the playground, sends two simultaneous touch points over it, verifies that the position stays fixed during zoom, then moves the house and pans the surrounding sheet.

## First visit

The builder draws SVG silhouettes and linework from the existing catalog. It embeds the drawings in the entry document. The hero can paint before the application starts. Category previews use the embedded drawings until their live figures appear. Desktop queues up to four background model loads at once and prioritizes the current viewport. Direct asset navigation bypasses the preview queue. The compact phone directory uses the embedded drawings alone. The playground asks for its current palette page and placed figures. No catalog IDs were added.

[The first-visit check](first.mjs) opens a fresh Chrome context for each size and deliberately holds back catalog model responses. It checks every drawing for nonzero bounds, checks that the manual category prompt is gone, then releases the responses and waits for live desktop figures. Timings on loopback with intercepted requests are diagnostic only.

## Verification

- [Local release](http://127.0.0.1:6072/#/) and [cellar plan](http://127.0.0.1:6072/#/houses/slope-cantilever-house?dw=cellar-plan). The build uses the production Vite configuration with [reuse of unchanged payloads](rebundle.mjs). [Release verification](verify-release.mjs) checked the catalog before and after bundling. All 2,340 asset and style documents matched. All 45 referenced CSS resources resolved. [Module graph inspection](graph.mjs) found the 3D modules outside the initial load.
- Desktop Chrome at 1280 × 720 enlarged the cellar plan from 475 to 593 CSS pixels with one click. Wheel and pinch reached 2,849 pixels. Reload retained that width and Fit restored the original. The same sequence passed at 390 × 844, reaching 2,196 pixels from 366. Phone checks used Chrome emulation and synthetic touch input. The placement and empty-space drag checks ran on desktop.
- All ten categories drew before the first model response at 1280 × 590, 390 × 844 and 1440 × 900. With responses blocked, desktop made four concurrent model requests and the phone directory made zero. The first sampled drawings appeared within 154–256 ms on this local run. The two desktop layouts showed live figures after responses resumed.
- [Browser flow](browser.mjs) passed search, style selection, export, language switching, comparison and placement persistence. All eight English and German label checks and ten site tests passed. React and site TypeScript checks passed. The local release is running on port 6072. No public deployment was made.
- The homepage passed a ten-second idle check and its independent browser responsiveness check. At ten seconds, 15 previews were live and 38 were still. The page retained 77,328 DOM nodes after garbage collection against a 400,000 limit. Live drawing cost was 7,992 of 8,000 points. The host interrupted the longer 40-second reruns while under memory pressure.
- 69 focused React tests passed across the archive grid, model viewer, catalog loading, playground tabs and drag suites. One long catalog test was excluded by its normal test level. The host interrupted the full React rerun. The earlier full-suite result in [the original report](completion.md) predates these fixes.
