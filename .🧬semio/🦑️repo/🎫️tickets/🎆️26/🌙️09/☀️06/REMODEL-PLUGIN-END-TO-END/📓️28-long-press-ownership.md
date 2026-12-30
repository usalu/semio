# Long-press surface ownership

`captureEditorSurfaceOwner` now pins the original document, shell element and shell identity in addition to the existing surface and input owner; it refuses targets under inert or shell-fault boundaries. The native context-menu branch validates the actual event target and rechecks the same captured owner after `held`, before allowing the browser event to propagate.

Neutral ownership scenarios and jsdom event/timer tests cover cross-shell reparenting, shell identity reuse, inert and fault boundaries, surface reassignment, nested-window events, timer delivery, a synchronous callback reassignment, and the unchanged valid native route. Nine cases failed before the repair; all 18 pass afterward. Scoped strict TypeScript for long-press and editor-input passes. No actual browser run was performed.
