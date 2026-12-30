# Draw visible raster refinement

Draw keeps baseline rasters available and requests the higher screen tier only when at least one measured Canvas pane can see a placement at a density that exceeds the available samples. Each pane couples its own committed viewport and CSS dimensions with its DPR. One device pixel of padding preserves requests at antialiased edges. The raster gate uses the existing indexed painted geometry for image rectangles and pattern fills.

A repeated pattern uses the painted owner's footprint and the tile's sampling scale. Stroke patterns, effects, and initial framing use conservative demand when the exact footprint is unavailable. A live pan, transform, crop, or inspector effect continues to show the baseline while the changed camera or document is being committed. The detail tier uses the existing scene-wide raster lane. Per-asset detail would require coordinated changes to lane ownership, partial failure, and accounting, as documented in [the asset refinement design](draw-asset-specific-raster-design-dec30.md).

## Verification

- The shared fixture adds nine cases for pane visibility, split display densities, clip padding, patterned placement, updated camera position, and withdrawal. Five failed under the old demand policy. The revised independent Three.js projection with Box2 intersection passed all 27 cases in run `20261230T080020865Z-23563-uweje5`.
- Current-source Rust syntax and mounted preparation wiring checks passed in run `20261230T080105530Z-77754-uu4eit`, covering 14 declarations and five call sites. Three framework declaration files had five unchanged syntax-tool diagnostics.
- The [viewport withdrawal review](draw-viewport-withdraw-review-dec30.md) records independent JSON Schema, TypeScript parser, and Protocol Buffers checks. The GraphQL declaration now uses the framework's existing UInt64 scalar. Declaration validation passed in run `20261230T080351903Z-85477-6qwpv1`. The source trace found no live Draw endpoint for that SDL.
- Native and frontend producers `20261229T171758936Z-54141-8mzj14` and `20261229T165236508Z-93370-7llnjn` still reported host recovery and capacity-ledger waits at 08:01 UTC. Stage, browser acceptance, and Pages promotion watchers were still active. The new candidate manifest was absent. The Pages directory retained its previously staged preview.
- The isolated native proof now emits the same Rust visibility and sampling functions over all 27 cases from the shared fixture. Generated Rust parsed successfully in run `20261230T080320112Z-43396-9rf1xe`. Compilation is still pending.
- The fleet's only free sample at 08:02 UTC was `g1-m12`. Its source publication was unsealed and its readiness was stale. The native producer stays queued through the supported local route.

## Release acceptance

The pinned browser matrix now includes the [visible-pane journey](draw-visible-pane-raster-contract-dec30.md). It checks that an offscreen image leaves the baseline in place when display density rises, then pans the image into view and verifies baseline-to-sharp publication at fixed camera magnification. Browser launch rejects mismatched release and Wasm pins. Command wiring and promotion receipt tests passed in runs `20261230T080654489Z-41530-510jjo` and `20261230T080720457Z-80519-dssomy`. The updated acceptance and promotion receipts are `20261230T080706567Z-57638-slfrxp` and `20261230T080725374Z-88669-066xc3`. They are waiting on the same stage and producers. Neither watcher has installed a release.

The journey starts at DPR 0.25 so the imported image stays below the refinement threshold through all three zoom steps. Its pan clears the entire image footprint before the DPR change. The focused geometry and decode gate checks passed 18 assertions in run `20261230T080904952Z-37640-qw5scg`. Fresh Chromium execution is pending. The 08:09 producer logs still showed capacity ledger waits and active swap pressure.
