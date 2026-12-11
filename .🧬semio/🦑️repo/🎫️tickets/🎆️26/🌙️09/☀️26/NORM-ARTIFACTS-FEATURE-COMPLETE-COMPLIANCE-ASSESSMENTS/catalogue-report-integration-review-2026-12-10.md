# Catalogue Report Integration Review

`NormHost::report()` supplies the expected shared `CheckReport` type. `setSelectedCheckId` uses the existing Results-window config target resolver, which can resolve a Results instance when invoked from another window. The referenced rendering helpers are public. The new source test renders the actual catalogue in both languages and inspects actions, but it does not dispatch the catalogue action or verify the subsequent visible selection.

The host report supplied to the catalogue can be partial: `LiveView::with_lanes` paints with `live_within` and exposes `settled` and progress separately. The renderer currently labels an empty partial match as no corresponding result and reports a partial match count without pending context. A pending-aware path is needed before treating either as complete.

The selected check config can also be superseded in `LiveView::with_lanes` by picked interaction entities or the transient check lane. EN 1997 does emit `live_check_focus_effects` for the selection action, but the action's success across nonempty selection, document-level checks, pending reports, and transient check state needs an end-to-end witness. `check_trace_action` does not itself issue the framework focus-window action, so selecting from the catalogue alone does not establish that the target window is raised. No compile or live browser test was performed during this review.

At 19:58:50 local all three framework Rust package directories again had mode 0666; no permission was modified by this review.
