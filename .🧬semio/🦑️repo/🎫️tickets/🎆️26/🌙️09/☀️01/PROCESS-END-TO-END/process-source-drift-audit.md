# Current Process source drift audit

Compared the eight named editor files against the retained cut at /Users/ueli/.l/3f08/c/6c0a8741ebeb. This was a source review only; no builds, runtime tests, browser gestures, or product edits were performed.

## Findings and release impact

1. **Current release acceptance remains unproven.** The product changed after the retained cut. Existing evidence from that cut cannot establish that the current artifact passes touch gesture, placement, cancellation, or host publication acceptance. The new interaction-behavior fixture checks per-window session flags only; it does not exercise a touch gesture, commit, cancel, or the real renderer and host. Run the current end-to-end acceptance against a freshly emitted artifact, including single-window and two-window placement, touch drag/gesture, commit and cancel, and verify state isolation and return to select.
2. **No newly introduced touch/place/cancel defect was established in the named diffs.** The live changes replace the global projected utility lookup with window_utility: rendering and dispatch resolve the addressed view, placement resolves the actual Workpiece instance, and engagements project each instance separately. The shared resolver honors explicit per-window null, falls back to the projected value only for the addressed window, and resolves kind IDs to an addressed, focused, or unique instance. This is intentional window isolation; treating another window’s null as a regression would be incorrect. Existing tests assert the new ownership fixture and retain document-mutation/return-to-select and deferred-instance cases, but those tests were not run in this audit.
3. **Pre-existing panel routing risk, not a drift regression.** In placement transient, the from_panel allowlist omits ArmCuringCompoundSpray and ArmFloorSawCrosscut even though match arms exist. A panel-origin action with no addressed window cannot resolve the sole Workpiece through this path; the early return prevents its fixture transient from being published. The omission is present in the retained cut, so this audit does not claim it was introduced by these changes. Determine whether these commands can be dispatched from an unaddressed panel in the actual host before counting those workflows as accepted.

## Evidence

- Workpiece window_engagements, lines 261–275; transient placement lines 142–147; edit editor implementation lines 13–22 and 664–670; kit active_utility lines 84–86.
- Shared ViewModel window_utility: framework modules manifest view-model Rust, lines 341–354.
- Interaction behavior tests lines 386–402, 429–483; window-utilities.json covers three session projections.
- No test was run: the request prohibited builds and the existing relevant behavioral cases are Rust suite tests, not an independently executable lightweight neutral check.

## Follow-up

The later Catalogue panel trace confirmed a visible placement authority defect and added a targeted fix. See [catalogue-panel-placement-fix.md](catalogue-panel-placement-fix.md); it supersedes the earlier lack of a confirmed defect.
