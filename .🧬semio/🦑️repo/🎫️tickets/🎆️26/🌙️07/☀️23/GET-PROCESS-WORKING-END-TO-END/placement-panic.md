# Armed placement panic (placeCapability then worldPointerDown)

Status: ROOT-CAUSED and fixed; final serial run green (see Results).

## Root cause
Hub log (`p1-place-live.txt`): `ordered-map root must be explicitly retired before drop: OrderedMap<Option<String>> len=1` is `ViewModel.active_utility_by_window_id`, sent by the shell once placement is armed. Native laws only set `active_utility_id`, so they never owned a live map. The laws now send the view like the browser (`browser_view`: `activeUtilityByWindowId {window: utility}`, `activeUtilityId`, `windowId`, `focusedWindowId`, `windowInstances`) and reproduced the panic natively, backtrace (RUST_BACKTRACE=1):

`drop_glue<OrderedMap<Option<String>>>` <- `drop_glue<ViewModel>` <- `drop_glue<Option<ViewModel>>` <- `drop_glue<Process3dDispatchCtx>` <- `process3d_retained_reduce` (`✏️editor/🧵️retained-commands/🦀️.rs:150`) <- `BoundedArtifactCommandWork::step` <- `PlacementWork::step` <- retained command job.

`process3d_retained_reduce` built `Process3dDispatchCtx { view_state: context.view_state.as_deref().cloned() }`: a `ViewModel::clone()` makes a new ordered root that nobody retires. Only commands dispatched through this retained path with a non-empty map panic, which is why the unarmed path (empty map) worked. `editor-impl` `handle` had the same `view_state.cloned()`.

## Fix
`Process3dDispatchCtx` now borrows the host view: `Process3dDispatchCtx<'view> { view_state: Option<&'view ViewModel> }` (no owned root exists any more, so no drop path can leak it, including early returns).
Files:
- `✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧰️kit/🦀️.rs` (struct + accessor)
- `.../✏️editor/🦀️.rs` (`ctx = Process3dDispatchCtx<'_>` in the `app_commands!` row)
- `.../✏️editor/🧵️retained-commands/🦀️.rs` (borrow instead of `.cloned()`)
- `.../✏️editor/🪟️editor-impl/🦀️.rs` (borrow instead of `.cloned()`)
- `.../✏️editor/🎮️commands/🌍️world/🧪️tests/🔬️unit/🦀️.rs` (`Some(&view)`)
- `.../✏️editor/🧪️tests/🎮️interaction-behavior/🦀️.rs` (laws send the browser view)
- `🧰️framework/🔨️modules/🌱️value/🗂️ordered/🦀️.rs` (Drop message keeps type name + len; unchanged generic assert)
- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/🏃️runtime/🧰️ops/🖥️surface-render/🦀️.rs` (refresh path: `for_window_instance`/`for_panel` owned projections replaced by `scope_window_instance`/`scope_panel`, which return their aliases on drop; `?` early returns are covered). `cargo check -p semio-plugin-runtime-ops-surface` exit 0. The serde-decoded `RefreshRequest.view_state` is now handed to `instance.surface_contexts.displace_view(...)` (funded displaced retirement) on every path after `find_instance`: the refresh body runs in an inner closure and the view is swapped for an empty `ViewModel::new(locale, terminology)` and displaced after it, success or error. A `find_instance` failure (unknown instance id) still drops the request live; there is no instance whose retirement could take it.
Other owned-projection sites already use `scope_*` (`🧵️instance/🖼️render/.../🪟️projections`, `⌨️typed-command:91`, surface-render:376).

## Results
- Reproduction (before fix, laws with browser view, `placement-cargo-bt.sh`): 4/4 armed laws panicked with the backtrace above (log from the run at that time).
- After fix: `cargo test -p semio-framework-manifest-view-model` (framework workspace) 23 passed, exit 0 (`window_view_context_*`, `scoped_window_section_returns_its_original_map_aliases` ok).
- After fix: the armed laws got past the former drop site; the only failure was the settle's `process3d command requires host active utility context`, fixed by adding `activeUtilityId` (the host's projection output) to `browser_view`. Later full-file run failed all tests at `Process3dApp::close_fixture` (terminal-empty witness, 4096 idle turns) AFTER the armed assertions, together with unrelated tests, while another worker was editing the framework testkit (`semio-plugin-testing-laws` failed to compile with `succeed_event_stock` missing). `--lib` run: 41 passed, 4 failed (history_edits_end_to_end, a_frozen_scrub_tagged_host_configuration_press..., bearbeiten_pane_loads..., vcs_artifact_app_production_maintenance_swap...) with WorkLimit/fuel/no-terminal faults in archive load/close paths, not in view handling; baseline not separately verified.
- Final run (`view-fix-final.sh` / `view-fix-final2.sh`, via `repo capacity run`):
  - `cargo test -p semio-s-artifact-process-process3d-editor --test process3d_interaction_behavior armed_generic -- --test-threads=1`: 4 passed, exit 0 (browser-shaped view with non-empty `activeUtilityByWindowId`).
  - `cargo test -p semio-framework-manifest-view-model` (framework workspace): 23 passed, exit 0.
  - `cargo check -p semio-plugin-runtime-ops-surface` (after the refresh restructure): exit 0.
  - NOT run: the existing refresh law `surface_context_refresh_projects_panels_from_focused_window_state` (fixture view has a non-empty `activeUtilityByWindowId`, goes through `plugin_refresh_ui`); its host crate `semio-plugin-tests-12-2` is not resolvable as a package in either workspace (`did not match any packages`). No new refresh-path law was added.
  - Earlier full `--lib` run of the editor crate: 41 passed, 4 failed in archive load/close paths (WorkLimit/fuel/no terminal), unrelated to view handling; baseline not separately verified.

## Browser DOM for the scenario
- Active utility: the world host element `.semio-world-3d-host` (one per Workpiece window) publishes `data-selection-json` whose `activeUtility` is `"select"` by default, `"placeCapability"` after arming, and returns to `"select"` after the committed click (guest hands the host `SetActiveUtility(select)`). `data-interaction-json` also carries `activeUtility`. Assert via `JSON.parse(document.querySelector('.semio-world-3d-host').dataset.selectionJson).activeUtility`.
- Armed vs hover: the guest's `engagementSessionActive` is only in the guest selection JSON, not in the published DOM keys. The observable armed-with-valid-capability signal is `data-engagement-preview-json` on the same element: absent right after arming, present after a viewport hover (12 segments, `role:"cut"` for the saw), absent again after the commit/abort.
- Engagement status line (body text): `"<cursor>/<len> Steps · <volume> m³"` (`h.steps()` regex). After the commit `len` grows by exactly 1, and the cursor moves past it (config lane `SetCursor`) when the cursor was set.
- Artifact panel (Steps section, `[data-slot=tree-label]`): the new row label is the capability label `Cut` (step label = `capability.label`, not "Generic Saw — Cut", which is the Catalogue row). Enabled state: the row action button `aria-label="Enabled"` (icon eye; becomes eye-off and the row dimmed when disabled), no `pending` description when the cursor is past it. Origin machine saw / capability cut is not in the row text; assert it from the Inspection panel step fields or the document snapshot.
