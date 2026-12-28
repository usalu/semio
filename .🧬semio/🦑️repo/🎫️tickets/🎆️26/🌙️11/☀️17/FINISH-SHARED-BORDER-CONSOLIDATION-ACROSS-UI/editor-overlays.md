# Editor overlays and search ownership

## Scope

Map editing, node graph annotations and browser shell search. Earlier work is in [editor consistency](editor-consistency.md) and [ownership](editor-ownership.md).

## Window search

The effective layout supplies the mounted window IDs. The shell resolves each against the current app’s base windows, additional instances or hosted workspace. The palette offers actions of the focused instance. Each window’s search uses its own instance, even when focus is elsewhere. Direct actions use the owning controller and window ID. Staged actions unfold and expand that instance’s pane. Disabled rows stay out of executable window suggestions. App commands remain available across the app. A peer can offer an idle tool with an explicit target, while the options of an active session stay local. Cached descriptors now depend on the command rows, mounted windows and peer metadata.

The window-search.json vectors initially exposed sibling, unowned and disabled rows. A second case exposed live options from a peer. Both passed after the change. The retained search-check.cjs exercises the production selector, the search hook with isolated services and the mounted-window projection. It also checks the active palette, hosted controller, additional instance, staged form and missing focus. Run with the route-and-chrome module, window-search.json, search-items module and panel-hosting module as positional inputs, in that order. The harness uses TypeScript transpilation and React with isolated shell dependencies.

## Editing surfaces

The map uses two bounded columns. Measurement stays visible when the legend folds. The layer list, action bar, credits, place results and tile status can scroll within available space. Wrapped cells share borders. Reordering returns focus to the moved button without inserting layer IDs into selectors. Keyboard navigation follows the active search result. Map recovery controls share a frame.

Graph annotations use scoped help IDs and restore focus to the initiating entry. The editor fits within its surface and groups colors and actions into wrapping cells.

The overlay-layout.json fixture supplies sizes, languages, frame markers, gap and touch target expectations. The retained overlay-check.cjs uses React, Testing Library and JSDOM. It passed independent help IDs and focus, editing, action state and input method, folding and measurements, ordering and focus, search navigation, credit cells, tile progress, retry and completion. Browser mode uses Playwright with selected Tailwind and shared row styles. It checks DOM geometry with isolated services and button substitutes. It does not certify the border painter, a running application or native renderers.

## Integration limits

TypeScript syntax passed in the 18 source and test modules. Relative imports resolved except the existing DocumentLibrary shell import in search-items. The shared tree lacks the owning module, also referenced by other shell services. This was reported through repo. The isolated harness supplies no library entries. No replacement service was added.

The fleet request for five overlay test modules exited with code 2 before running the suites. The host could not supply a live replica cut and the unit cache reported a missing loss module. Full type checking, application integration, native parity and a repository-wide visual audit remain unverified.

## Chromium geometry

Playwright run 20261227T041314638Z-2049-8ypv7h exited successfully. At 150×180, 256×320 and 480×400, each with touch emulation off and on, measured adjacent wrapped cells had zero gap. The samples had no outer overflow, horizontal frame overflow, tested panel overlap or clipped scale readout. Map action cells measured at least 44 CSS pixels high. This includes a long German layer identifier, a pending tile retry and open search results. The separate empty-search status cell passed the JSDOM check.

An earlier narrow sample had a two-pixel gap. Layer controls now stretch to match the row while preserving minimum sizes. These measurements cover the sample markup and selected styles only.
