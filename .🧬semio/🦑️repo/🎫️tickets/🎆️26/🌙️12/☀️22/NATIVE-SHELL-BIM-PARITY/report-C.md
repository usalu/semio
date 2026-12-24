# Package C report (3D): flags, engagement rows, camera commit, zoom to fit, claimed touch, context pick, held picture

Nothing was compiled or run. All edits are in `/Users/ueli/.frz-native/tree`. Abbreviations as in `brief.md`.

## Changes per file

### W (`🔨️modules/♾️infinite/🌍️world`)
- `🌉️bridge/🎞️scene-bridge`: record fields `engagement_gesture`, `engagement_cycle`, carried to state and part of the change check; new `world3d_fitted_orbit` (the fit maths, shared by the delivered fit and zoom to fit).
- `🧩️components`: state flags; `WorldCameraSync.commit`; `WorldCameraState.flight` / `reduced_motion`; `press_hits_selection` removed (hover based).
  - new `⏱️camera-commit`: `WorldCameraCommit`, the twin of `createCameraCommitV1`.
  - new `🔍️view-fit`: `world3d_fit_bounds`, `world3d_view_fit_share`, `World3dViewFlight`.
- `🧲️cursors`: `WorldRayPickPurpose::Context`, `world3d_instance_is_selected`, `world3d_pick_instance_now` (the ray cursor run at once), `world3d_projection_rotates`.
  - new `✌️claimed-touch`: `World3dClaimedTouch`, `world3d_claimed_touch_intents` (here, not in interaction, because that crate is near `maxSourceBytes`: 258459 of 262144).
- `🧵️interaction`: settle waits for `commit`; a queued press sends the owed camera first; press/release/cancel/wheel drive the schedule and stop a flight; Cancel also retires a marquee and a left orbit; press-on-selection is decided by a pick at the press point; secondary press uses the `Context` pick under every utility.
  - new `🎥️commit-and-context`: `world3d_now_ms`, flush actions, deadline, `world3d_context_pick_parts`.
- `🎛️host`: new `🎮️shell-requests` (`world3d_request_fit`, flight step, `world3d_flush_camera`, `world3d_camera_commit_deadline_ms`, `world3d_context_pick`, `world3d_claims_touch`, `world3d_claimed_view`); flight stepped in `step_world3d_camera_fit`; flight and due camera count in `world3d_cursor_work_pending`.
- `🦀️.rs` (facade): re-exports of the above. It is a re-export root but lies under W, which my task gave me.

### R
- `🛎️frame-actions/🎮️interaction-state/🖐️world-touch`: `feed`/`due` now return `WorldTouchFeed`; `apply` decides the claim at the first finger. Call sites in `interaction-state/🦀️.rs` pass the value through and need no change.

## Decisions
- Item 3: `world3d_flush_camera(state)` returns the actions (`Vec<ActionDescriptor>`: navigation note, `setCamera`) so the caller can dispatch them before the key's own action.
- Item 5: claim = what `world3d_left_press_orbits` refuses, a terrain brush, or an on-selection press on a selected instance; never on `one_finger_orbit` profiles.
- Item 4: a parallel camera is zoomed too. React's `flight.tsx` calls `fitCameraFromBounds` without a viewport, so React only recentres an orthographic view: a gap on the TS side.
- Item 4: selection bounds come from the transformed mesh box (the existing fit code's measure), which is a superset of React's per-vertex bounds under oblique rotations.
- Item 6: right press on a selected instance or on empty space publishes nothing. The middle press keeps its old pick (and its clear on empty space), because `📜️journal-sequences.json` (`pan-drag`, wgpu) and a unit law pin it. Current React `handleEmptyClick` returns for `button !== 0`, so that fixture row and its `why` text are stale: needs a fixture decision.

## Item 7: held picture, no change
An unfinished lane cannot reach `sync_world3d_state`.
- Only `render_world_3d` calls it, and in the shell that runs only in the `Paint` phase of `🗣️Interpreter/🎯️targets/🧊️wgpu/📄️retained-document-consumer` (lines 409-436).
- Paged lanes: `Reconcile -> ResourceGate (324) -> Resource (346)`; `Viewport -> Paint` is reached only on `SceneResourceTurn::Ready` (383), i.e. after every lane was verified by size and hash and handed into the mounted scene (`⚙️engine/🪟️surfaces/🚚️resource` phases `Store` 205, `Handoff` 219). `Waiting` stays in `Resource`.
- Inline lanes travel in the same document, which is published whole; `merge_scene_lanes` only skips paged or wrong-length carriers.
- So the `unwrap_or_default()` in `🔄️sync-and-overlay` only meets a malformed lane, not an unfinished one.
- Not examined: what the presented frame shows for a window while its consumer waits (package F, shell side).

## Integration requests

### 1. `R/🎯️targets/🧊️wgpu/🧊️renderer/🛎️frame-actions/🎮️interaction-state/🦀️.rs`
a) Wake-up timer. Replace `wake_deadline` with:
```rust
    pub fn wake_deadline(chrome: Option<f64>, monotonic_now_seconds: f64, wall_now_ms: f64, camera_ms: Option<f64>) -> Option<f64> {
        let touch_ms = [world_touch::next_deadline_ms(), text_touch::next_deadline_ms(), camera_ms].into_iter().flatten().min_by(f64::total_cmp);
        world_touch::merge_wake(chrome, monotonic_now_seconds, wall_now_ms, touch_ms)
    }
```
In `🧠️app-runtime/🦀️.rs` (line ~336) and `🖥️frame-presentation/🎬️present-step-inner/🦀️.rs` (line ~428), pass as fourth argument (with `self.shell` / `wall_now_ms` in the first, `shell` / `app_now_ms()` in the second):
```rust
shell.surfaces.world3d_states.values().filter_map(|state| infinite_world::world::world3d_camera_commit_deadline_ms(state, app_now_ms())).min_by(f64::total_cmp)
```
b) In `handle_key`, after `note_touch(false)`, so a key receives the camera first:
```rust
        if !modifiers.repeat && action != KeyAction::Space(false) {
            let pending: Vec<ActionDescriptor> = self.shell.surfaces.world3d_states.values_mut().flat_map(infinite_world::world::world3d_flush_camera).collect();
            for action in pending {
                if let Err(error) = PointerCtx::of(&mut self.shell).as_actions().dispatch_action(action).await {
                    log_debug(&format!("camera commit failed: {error}"));
                }
            }
        }
```
c) Same block at the top of `handle_pointer_button` under `if down` (a press on chrome or another surface; presses on the same 3D surface are already ordered inside the world).

### 2. Shift+1 / Shift+2 (package A's key route)
With the pointer over, or focus in, the 3D surface `state`:
```rust
state.camera.reduced_motion = semio_renderer_wgpu_host_base::host_platform_prefs().prefers_reduced_motion;
infinite_world::world::world3d_request_fit(state, selection_only);
```

### 3. `S/🖐️pointer/⌨️keyboard-and-palette/🔁️deferred-menus/🦀️.rs`
a) In `open_context_menu`, directly before `let ContextMenuSurfaceResolution { .. } = self.input.resolve_context_menu_surface(..)`:
```rust
        if !unpointed && tree_item_id.is_none() {
            let window = self.input.retained_context_menu_window(x, y).map(|(window_id, _)| window_id);
            let select = window.and_then(|window_id| self.surfaces.world3d_state_for_window_mut(&window_id)).and_then(|state| infinite_world::world::world3d_context_pick(state, x, y));
            if let Some(action) = select {
                if let Err(error) = self.as_actions().dispatch_action(action).await {
                    self.chrome.error = Some(error.to_string());
                }
            }
        }
```
Without it the right press still selects, but only after the menu was built. `unpointed` already covers the menu key.
b) A held finger on 3D currently only asks for suggestions (notice "no target" otherwise), so no menu opens. In the `suggestion_holds` loop, before `open_world3d_suggestions_at`:
```rust
            if matches!(self.input.world3d_suggestions_request(x, y, &self.surfaces, true), Some(None)) {
                self.open_context_menu(x, y, None).await;
                continue;
            }
```

### 4. Tests outside my ownership that the camera schedule changes
`R/🧱️elements/⚙️EngineCanvas/🧪️tests/🧩️wgpu-engine-surfaces/🌐️world3d-window-pointer-and-orbit-laws/🦀️.rs` expects `setCamera` right after a wheel and after a move without a press. Append to both action lists:
```rust
    let mut wheel = publish_world3d_intent(state, /* unchanged */);
    wheel.extend(infinite_world::world::world3d_flush_camera(state));
```
(same for `dragged`).

### 5. Size receipt
`World3dState` grew, so `🧱️boxed-fixed-slots/🔣️.json` (`scenes::AdmittedSurfaceMap<World3dState>`) must be re-measured; the law in `🔬️wgpu-admitted-surface-map` says to recommit the pair.

## Tests added

| Package (cargo) | File | What |
| --- | --- | --- |
| `semio-os-infinite-world-components` (`world_components_unit`) | `🧩️components/🧪️tests/🔬️unit` | all rows of `🎥️camera-commit.json`; `🔍️view-fit.json` bounds against per-vertex transforms; flight share |
| `semio-os-infinite-world-host` (`world_host_journal_sequences`, feature `testkit`) | `🎛️host/🧪️tests/📜️journal-sequences` | all rows of `engagement-gesture.json` on the 100 px orthographic surface (touch rows through the claimed recogniser); claimed orbit/zoom/pan; withheld press; camera drag/wheel/press/key; fit; context pick rows (copied from the TS test's inline table, which is no JSON fixture); flags follow and reset |

Updated existing laws in that package: two wheel journals and one saturation law now let the quiet time pass; the right-gesture law on empty space now expects no selection.

The touch rows drive `World3dClaimedTouch` and the intents, not `world-touch` itself (its crate `semio-renderer-wgpu-frame-actions` has no world testkit); its existing tests were adapted to `WorldTouchFeed`. The shared fixtures have no third-party Rust oracle; the TS suites are the reference.

## Unsure it compiles
- `world3d_pick_instance_now` builds a `StepContext` as `⚙️EngineCanvas/…/🎲️board2d` does.
- Test code in `journal-sequences` (closures, fixture indexing).
- New imports across the crates; workspace lints may flag one.

## Not done
- Integration requests 1-5.
- The engagement pointer move queued before a press is still sent (React discards it); unchanged.
- `twoPoint` free projection does not lock the pitch in the claimed orbit (no native orbit does).
- No device or GUI check.
