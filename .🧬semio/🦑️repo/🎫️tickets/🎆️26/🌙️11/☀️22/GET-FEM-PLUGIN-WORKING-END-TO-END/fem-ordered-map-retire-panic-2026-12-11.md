# FEM guest panic `ordered-map root must be explicitly retired` (2026-12-11)

## Owner that dropped the map

- Panicking value: `OrderedMap<Option<String>>` len=2 is `ViewModel.active_utility_by_window_id` (the only such field; FEM 2D and 3D both carry two windows, so len=2).
- Path: `reactor.poll` -> `OriginalSurfaceRefresh::advance` phase 1 (`reactor/🪟️surfaces/native.rs`), the host refresh behind `[os-shell] tree window refresh failed`. Each slot asks `ViewModel::is_window_projection_of` / `is_panel_projection_of` whether its stored projection still equals the host view's projection.
- The version of those two methods in the 19:40 wasm (preserved at `.cache/f/lost/1797015553327-000000-g1-server/.../view-model/🦀️.rs`) built a throwaway projection to compare: `host.for_window_instance(id).is_some_and(|p| *self == p)` and `*self == host.for_panel()`. The temporary `ViewModel` was dropped live at the end of the expression, which the drop guard rejects. The 13:49 wasm predates the skip test, so it never panicked.
- The peer's intended counterpart is already in the tree (view-model `🦀️.rs`, mtime 17:41, landed after the 19:40 publish replaced it): `is_window_projection_of` / `is_panel_projection_of` compare field by field through `shares_host_context_with` (exhaustive destructuring of both sides), so no second owner is ever built. No code change was needed there; the wasm simply has to be rebuilt from the current tree.
- Error and early-return paths: every other projection site retires or returns its aliases: `SurfaceRole::project` results go to `displaced` on each refusal in `SurfaceContexts::insert`, `update_view` displaces the replaced projections, `ScopedWindowView::drop` returns both aliases, the view cache goes through `displace_arc` (retire only when last owner). The host-shell `for_window_instance` / `for_panel` sites (wgpu shell `session-and-topology`, `deferred-menus`, `dispatch-app-switch`, `dispatch-action`) run on the host, not in the guest, and hand their projections to `LiveViewState`; untouched.
- Other `OrderedMap` roots of the same pattern: `ViewModel.tool_run_trace_cursor_by_window_id` is the sibling root and goes through the same two comparison methods (now clean). Grep of non-test code in the framework and `✏️s/🔌️plugins/🏗️fem` finds no further call that builds a `ViewModel` and lets it fall out of scope.

## Law

- New: `surface_context::tests::recognising_the_mounted_projection_of_the_host_view_drops_no_live_ordered_root` in `reactor/🪟️surfaces/🧪️tests/🪟️surface-context-lifecycle/🦀️.rs`. It mounts the three fixture surfaces (two windows plus a panel, `activeUtilityByWindowId` len=2) into a `SurfaceContexts`, asks each stored projection the refresh's skip question with the guard live, and retires everything through the real controlled retirement (`drain`). On the old implementation the temporary projection would drop live with len=2 and fail with exactly the browser message; it passes on the current tree. (Not run against the old body: editing the live shared file would replicate; reasoning by construction.)
- Existing guard-live law in the view-model crate (`window_view_context_tests::projection_equality_agrees_with_the_projection_it_replaces`, `Retiring` wrapper) also passes.
- Runs (lane `C:\t\om`, `-j 3`, `RUST_MIN_STACK=134217728`, `build.rustc="rustc"`, `rustc-wrapper=""`, `build-dir-new-layout=false`): `semio-plugin-plugin-program --lib surface_context` 13 passed; `semio-framework-manifest-view-model --lib window_view_context` 5 passed.

## Peer break fixed to unblock the build

- `RetirementCursor` core lost `coalesce_cold` (replaced by the trait method `retire_cold_run` and `pair_cold_run`), but `♻️retirement/🧱️record/🏛️original/🦀️.rs` still called `super::coalesce_cold` (E0425, `semio-framework-value-retirement`). Fixed: `OriginalRecordRetirement::step` now runs the same bounded cold run itself (up to `COLD_RUN_STEPS`, each step quoted from `grant_after`, failures carry the progress so far). Backup: `C:\t\sync-backup-2026-12-11\agent6\original-record-🦀️.rs.bak`.

## 2D editor_app suite

`cargo test -j 3 -p semio-s-artifact-fem-2d-editor --test editor_app` (script `om-test.sh`): 154 passed, 3 failed in 894 s. No `explicitly retired` panic anywhere in the log. The 3 failures are cost ceilings, identical with and without my retirement edit:
- `command_cost::a_camera_commit_costs_a_bounded_window_config_write_independent_of_the_document`: setCamera 1263 items, ceiling 1245.
- `command_cost::a_single_entity_edit_costs_its_delta_and_not_the_document`: addNode 605 items, ceiling 585.
- `command_cost::a_pick_refreshes_only_the_bodies_that_read_a_selection_and_spends_each_phase_inside_its_ceiling`: retirement phase 88 items, ceiling 74.
The overages are 1.4-3.4 percent on two and 19 percent on the retirement phase; they come from the peers' retirement-core cold-run rework (item counts of the retirement phase), not from the view-model path. Ceilings were left untouched (not weakened). Follow-up for the retirement-core owner.

## Cleanup

Lane `C:\t\om` and `C:\t\omtmp` deleted; generated logs removed. Kept: `om-test.sh`, `om-law.sh`.

## Files

- Edited: `🧰️framework/🔨️modules/🌱️value/♻️retirement/🧱️record/🏛️original/🦀️.rs`; `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/🪟️surfaces/🧪️tests/🪟️surface-context-lifecycle/🦀️.rs` (new law).
- Fix for the panic itself: already in `🧰️framework/🔨️modules/🛂️manifest/🖼️view-model/🦀️.rs` (peer, 17:41).

READY FOR WASM
