# Context menu focus and scroll

Context menu keyboard navigation now reveals each path row with the explicit target API, so a submenu in its own portal can reveal both its parent row and its focused child in their separate viewports. The omitted `MenuSurfaceContext` declaration was restored with the `id` and `ref` shape consumed by the controller and supplied by the existing `ChromeAwareWindowScrollSurface` focus-boundary provider.

The unmocked focused DOM regression measured parent/child scroll `[0, 70]` before and `[70, 70]` after; a second DOM check verifies that the real focus-boundary provider and portaled menu share the owner identity. Both tests pass and strict TypeScript rooted at ContextMenu passed. Shared source reverted the scroll change twice during the work; the current bytes should be checked when incorporating subsequent concurrent edits.

## Live restoration check

The shared live file had returned to `revealScrollFocus(view, row)`, which does not match the focus helper signature. Restored `revealScrollTarget(view, row)` and its import. The real `MenuSurfaceContext` export remained present. The ownership and nested-scroll DOM tests passed (2/2), and standalone strict TypeScript for ContextMenu and imports passed.

The live Layout `mobile-tabs.json` and Command `viewport.json` exist at this check. An immutable source snapshot records its own captured contents and cannot acquire a fixture added later; current live existence therefore does not prove presence in a previous cut. The observed live ContextMenu reversion has no identified writer or cause in this check. Check required input existence and changed-source identity immediately before allocating a new snapshot, and avoid competing writes to the same owner; neither measure establishes why a previous reversion happened.
