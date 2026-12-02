# Context Menu Pointer Journey

`cad-journey-context.ts` selects the exact Building Slab row, opens its addressed Building pane menu with a real right-click, and clicks the localized Duplicate and Delete menu items. It compares all Building scene IDs before and after each command, identifies the duplicate, and checks fresh notices and faults for an unknown command. The scenario runs in independent English and German sessions. It tests the pane context menu; it does not assert that a tree row has its own menu.

Select it with `CAD_JOURNEY_CASES=cad-journey-context LANGS="en de" sh <ticket>/run-journeys.sh`, from the repository root with the staged host already running. The existing runner writes its output and JSON verdict under the selected journey output directory. Transpilation succeeded using `repo tools exec --light bun -- build ... --target=bun --external="*"`. No browser was started and no runtime verdict is claimed.

## Current artifact failure and witness correction

The `59ba1d06…` run opened and clicked the menu in both languages, then observed 11 Building instances instead of 12, with no recorded faults. The delete step did not execute because it depended on the failed duplication; it is not a separate observed delete dispatch failure.

The original witness pressed Escape after selecting the Slab and before opening the menu. The World selection overlay explicitly supports Escape clearing selection, and the CAD duplicate/delete handlers use the current `cad` selection when the menu provides no explicit object ID. The original log did not record the selection after Escape, so this is a strong witness explanation, not a confirmed root cause.

The journey now omits that unnecessary Escape, asserts the exact selected ID immediately before and after the right-click, verifies the menu row’s ID and dispatch action, and records the trusted pointer click before checking the exact scene ID changes. The corrected file transpiles; it has not been run in a browser. No product changes were made.

## Selection-aware rerun preparation

On the `59ba1d06…` rerun, English duplication produced no scene change after a trusted menu click; German duplication added one ID, while the subsequent delete removed a different pre-existing ID than the painted Slab. The prior witness only checked the host-merged `data-selection-json`. The renderer documents that this can temporarily differ from `data-guest-selection-json`; CAD’s menu ignores the request hit and its duplicate/delete handlers use the guest `cad` selection. The observed divergence therefore cannot by itself distinguish an action-routing defect from a stale guest selection or hover mismatch.

The revised scenario waits for painted and guest selections to agree on the exact Slab ID, finds a stable actual hover of that same object, checks the context request hit and selected IDs, then uses a trusted pointer click. Duplicate and delete use separate pre-action ID sets and run independently. Ticket-only response instrumentation captures the exact menu action and arguments, app-channel command bytes, dispatch hint, and response or refusal; failure text includes those events and both selection states. The journey and both injected JavaScript fragments transpiled or passed syntax checks. No browser was started for this revision, so no result is claimed.

## Portal focus and pointer isolation

The pinned `59ba1d06…` bilingual run exposed a real selection-scoped context-menu failure. The original host blur forwarded when focus moved to a portaled menu. The renderer now binds the menu to the actual mounted window focus boundary, preserves focus within that exact pane across the portal, and stops menu pointer events bubbling into the underlying world gesture recognizer. Menu controls retain normal pointer and keyboard focus; true external and other-pane focus loss is still forwarded. The pane token is process-local and does not rely on secure browser contexts.

The focused JSDOM/React run passed 8 tests in 3 files (`context-focus-vitest2.log`), including nested layout, different owner, null focus, a real portal focus exit, menu pointer isolation, and window capture delivery. The subsequent current-renderer browser run still reproduced the CAD command no-op: a real menu action reached the guest without a host blur, but no instance changed. This remains under investigation; pointer isolation is not yet a browser-level resolution of the CAD operation.

The full command trace subsequently exposed an `interactionSelect` with an empty target list before the context request. The World3d secondary pointer entered the primary gesture recognizer and the canvas missed-click handler had no button filter. Both paths now reject secondary selection; primary release, cancellation, and button `-1` release retain their prior handling. A language-neutral secondary-button fixture and mounted host case accompany the existing primary marquee case. The focused host and post-fix bilingual browser runs are queued under repository capacity.

The current renderer with pinned `59ba1d06…` passed all four real-pointer checks: English and German duplicate and independent exact-selected-object delete. The trace confirmed that the earlier failure came from a secondary missed click issuing `interactionSelect` with an empty replacement before the context request. The focused real World3d host test now passes both the secondary no-selection case and existing primary marquee case. The independent language-neutral gesture oracles pass 3/3 (81, 17, and 89 checks); their pre-existing camera wiring assertion was corrected to the actual `dispatchSettled` call. A serial viewer, editing, and import-path browser followup is in progress.

The current-renderer serial followup completed successfully: viewer, 12 bilingual editing checks, and bilingual isolated OBJ, STEP, cancel, unknown-format, oversize, and DWG cases all exited 0. The complementary bilingual general, history, viewer, full I/O, and tightened context suites are now running on a freshly verified staging of the same pinned component.

## Final current-renderer verification

Fresh split staging verified the served `59ba1d06a6f7c5d5ff0f004b1ba7fcffbd6ca7b60a1aaea73261840b9e0bf282` component, its three core digests, canonical Wasm layout, and descriptor parity. The serial bilingual complementary journeys all passed: general 14/14, history 8/8, viewer 2/2, full I/O 24/24, and context pointer dispatch with the strengthened no-selection-command witness 4/4. The separately run current-renderer bilingual editing journey passed 12/12, giving 64/64 across these suites. The isolated viewer and bilingual OBJ, STEP, cancel, unknown, oversize, and DWG followups also all exited 0. See `🗑️generated/all-journeys-59ba1d06-context-regression/summary.txt` and `🗑️generated/followup-59ba1d06-context-regression/summary.txt` for raw evidence. The browser process and reservation were released.

The repository source-only TypeScript checker passed the six changed production files (context menu, window blur handler, mode-window boundaries, World3d host, pointer admission, and pointer release/missed-click) with existing declarations: zero errors, zero declaration drift, and no importers selected. The check used a 1536 MiB capacity reservation and did not regenerate owners.
