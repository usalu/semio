# R169 unload protection candidate

`ifc-unload-inspector-overlay.ts` exports pure app and panel transforms and a source-test registration helper. Exact R169 app and panel preimages, postimages and module hash are recorded in `ifc-unload-inspector-plan.json`; no ordinary source was changed.

The active predicate combines accepted edits, Name and document-name drafts, and the existing inspector draft predicate for earlier-edition and IFC4x3 properties, geometry, placement, rotation and tracked authoring forms. Relevant input, change and reset events synchronously arm beforeunload. A coalesced microtask reconciles against the current model after target listeners and synchronous UI updates, adding or removing the listener only as needed. Accepted edits arm immediately. Programmatic control and model transitions schedule reconciliation through updateControls; the earlier property panel explicitly notifies the app after render, draft edits and disposal.

Reset tracking defers removal of a form's dirty marker until the browser has performed an uncancelled reset. A per-form version preserves a new edit made in the same turn after reset. A canceled reset retains the marker.

The source JSDOM adaptation of the neutral two-edition suite passes IFC2X3 and IFC4.3 property dirty/revert and Keep/Discard, authoring form reset, canceled reset and same-turn re-edit. It checks synchronous arming plus the actual listener count in dirty and clean states (20261229T120754255Z-82842-ad47s0). Strict TypeScript passed (20261229T120730978Z-81942-j6f6lz). R169 packaged baseline reproduces missing earlier-property warning (20261229T120525746Z-78799-rn8zh9). Exact packaged candidate and browser navigation/BFCache validation remain for the coordinator.

beforeunload is a browser warning rather than persisted recovery; activation, generic wording and mobile/process-termination behavior remain browser-dependent. The existing diagnostic predicate intentionally treats tracked authoring forms conservatively. It does not repair other UI actions that independently overwrite drafts, such as a locale change outside a modal. No browser or managed build ran in this lane.
