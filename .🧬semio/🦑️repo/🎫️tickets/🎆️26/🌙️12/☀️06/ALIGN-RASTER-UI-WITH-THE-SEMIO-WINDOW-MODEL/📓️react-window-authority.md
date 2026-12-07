# React Window Authority Trace

Paint2dHost dispatches setCompositeViewport and setCamera as action descriptors with surfaceId. In mode-windows, each spawned body is wrapped in WindowInstanceIdContext with the namespaced host instance and InterpretedUiNode receives both that instance and the guest instance. InterpretedUiNode ownedAction stamps the host instance into provenance; inputActionWindowV1 prefers this to arguments and focus.

buildDispatchViewState strips the spawned namespace and filters the guest window roster to mounted instances. hostArmedViewContext invokes windowViewContext, which refuses a missing roster entry and otherwise sets windowId and activeWindowKindId from the exact entry. program-dispatch sends this view and a windowActionInvocation to invokeProgramInputV1; these surface actions have no commandAddress, so it calls handleAction. The browser channel adapter sends the admitted view unchanged in client.command alongside the encoded action. Thus a plugin.internal refusal after an input trace identifying raster-composite is consistent with the guest receiving an addressed window action, not evidence that React should infer focus or add a windowId argument.

The mounted-window-fetch tests cover roster and focus filtering; window-action-panel tests cover panel provenance and projection, but neither proves the real guest action emission round trip. No browser payload was independently inspected in this trace and no React changes or tests were made.

## Utility Clear Trace

handleSetActiveUtilityAction resolves the toggle and writes a null register value. guestActiveUtilityByWindowIdV1 preserves null, windowViewContext explicitly sets activeUtilityId to undefined for that window, and the action sends both that view and utilityId null. When the register changes it passes the window body to hostEffectRefreshScopeV1, forcing a refresh even if the guest reports no dirty scope. The spawned refresh separately projects the per-window utility map into guest IDs. Paint2dHost syncAll depends on scene.activeUtility and passes the new value to the Wasm raster host, whose setter replaces the previous string. The source does not prove that the live clear successfully reached the rendered scene; a browser scene trace or guest refresh investigation is needed.

A separate browser-actor projection concern exists: resolvedTargetViewState constructs a spawned guest roster while retaining host-prefixed utility-map keys. Its live relevance was not established for the local-only standalone Raster session, so no change was made.
