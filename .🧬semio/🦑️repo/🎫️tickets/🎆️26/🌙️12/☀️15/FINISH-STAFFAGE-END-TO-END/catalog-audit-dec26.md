# Staffage catalog audit, 26 December 2026

## Current structural census

The manifest has 465 unique entries in ten categories and 25 collections. On 26 December, a direct JSON census parsed all 465 corresponding realistic asset documents and all 2,325 non-realistic style documents. Every document identity matched its manifest path and each provided representation and volume entries at denominators 50, 100, 200 and 500. No collection member referenced an absent manifest ID. This is a structural check only: it did not validate geometry, poses, physical behavior, rendering, tests, or release freshness.

## Changes after the 15 December completion report

The 23 December collection ticket handoff.md and integration.md describe 75 added assets, increasing 390 to 465. They report the final 24 December state as all six styles and four scales present, 19 quick and 84 long integration cases passing, and a release build and smoke check. These are historical claims, not a fresh run or proof that the current deployment matches current source.

## Open findings from the later handoff

- The turned futuristic reclaimed bathtub front at 1:50 was reported to have 21.8% drawing/body disagreement after a paint-order change, versus 1.6% before. The handoff attributes it to short 2D hints and calls for fixing that rendition. Reproduce against current files before changing them.
- Three person-pushing-bicycle views were already failing to draw before the paint-order change. Reproduce and identify the views; the handoff does not give enough detail to claim a current failure.
- The same handoff says plan-projection and repo typecheck did not reach a verdict. Run these on the current checkout to resolve the gap. It also reports possible flicker while turned clips animate and up to 140 ms for a turned view versus under 10 ms previously; measure with the current source.
- The handoff reports replica synchronization disabled, with stale puts held and restored files at risk. Check current repo replica status and follow its base/conflict workflow before resuming synchronization; the December 24 statement may no longer describe the machine.
- The existing decision about futuristic pens below 0.1 mm at coarse scales remains documented for the developer. It is a print-quality choice, not a structural census failure.

The 15 December completion.md concerns the then-390-asset build; use the later 23 December handoff for the 465-asset release. Neither historical report substitutes for a current release freshness check.
