use semio_s_artifact_bim_model_bim::editor::bim::fixture::context::{bim_app_with_demo, canvas_scene, dispatch_in, dispatch_scoped, history_verb, view, world_scene};
use semio_s_artifact_bim_model_bim::editor::bim::BimCommand;
use semio_plugin::app::TypedOperationResultLane;
use semio_plugin::{Effect, PluginApp, ViewModel};
use semio_ui_locale::Locale;

const WINDOW: &str = "bim-plan";

/// 🥞️ The stack of the thread a mounted gesture test runs on: the unoptimised frames of the 115-tool app construction and its mounted turns overflowed the 8 MiB default (cycle 52), 32 MiB held every test of the file (cycle 54). Virtual memory, committed lazily.
const MOUNTED_APP_STACK_BYTES: usize = 32 * 1024 * 1024;

fn on_a_big_stack<F: std::future::Future<Output = ()>>(test: impl FnOnce() -> F + Send + 'static) {
    std::thread::Builder::new()
        .name("bim-gesture-app".into())
        .stack_size(MOUNTED_APP_STACK_BYTES)
        .spawn(move || {
            let mut future = std::pin::pin!(test());
            let mut context = std::task::Context::from_waker(std::task::Waker::noop());
            while future.as_mut().poll(&mut context).is_pending() {
                std::thread::yield_now();
            }
        })
        .expect("spawn")
        .join()
        .expect("the mounted gesture law holds");
}

fn armed(utility: &str) -> ViewModel {
    ViewModel { active_utility_id: Some(utility.into()), ..view(Locale::En, &[(WINDOW, semio_s_artifact_bim_model_kit::editor::bim::modes::edit::windows::plan::WINDOW_KIND_ID)], Some(WINDOW)) }
}

fn at(x: f64, y: f64) -> (f64, f64) {
    (400.0 + 40.0 * x, 300.0 - 40.0 * y)
}

fn press(x: f64, y: f64) -> BimCommand {
    let (x, y) = at(x, y);
    BimCommand::CanvasPointerDown(semio_s_artifact_bim_model_bim::editor::bim::commands::canvas_pointer_down::CanvasPointerDown { x, y, width: 800.0, height: 600.0, ..Default::default() })
}

fn hover(x: f64, y: f64) -> BimCommand {
    let (x, y) = at(x, y);
    BimCommand::CanvasPointerMove(semio_s_artifact_bim_model_bim::editor::bim::commands::canvas_pointer_move::CanvasPointerMove { x, y, width: 800.0, height: 600.0, ..Default::default() })
}

fn release(x: f64, y: f64) -> BimCommand {
    let (x, y) = at(x, y);
    BimCommand::CanvasPointerUp(semio_s_artifact_bim_model_bim::editor::bim::commands::canvas_pointer_up::CanvasPointerUp { x, y, width: 800.0, height: 600.0, ..Default::default() })
}

#[test]
fn two_clicks_of_the_wall_tool_write_one_wall_in_one_undoable_row_through_the_mounted_app() {
    on_a_big_stack(|| async {
        let mut app = bim_app_with_demo().await;
        let wall = armed("wall");
        let first = dispatch_in(&mut app, press(10.0, 10.0), &wall).await;
        assert!(!first.edited_document(), "the first click only sets the start");
        dispatch_in(&mut app, release(10.0, 10.0), &wall).await;
        let second = dispatch_in(&mut app, press(14.0, 10.0), &wall).await;
        assert!(second.edited_document(), "the second click writes the wall");
        let snapshot = app.snapshot().expect("snapshot");
        assert_eq!(snapshot.walls.len(), 5);
        let created = snapshot.walls.values().find(|row| row.name.starts_with("Wall ") && row.storey == "st-ground" && semio_s_artifact_bim_model_storey_levels::editor::bim::gestures::plane::axis_ends(&row.axis).0 == [10.0, 10.0]).expect("the drawn wall");
        assert_eq!((semio_s_artifact_bim_model_storey_levels::editor::bim::gestures::plane::axis_ends(&created.axis).1, created.wall_type.as_str()), ([14.0, 10.0], "wt-300"));
        history_verb(&mut app, "undo").await;
        assert_eq!(app.snapshot().expect("snapshot").walls.len(), 4, "the click is one history row and its inverse removes the wall");
    });
}

#[test]
fn a_move_shows_the_preview_in_the_window_transient_and_never_touches_the_document() {
    on_a_big_stack(|| async {
        let mut app = bim_app_with_demo().await;
        let wall = armed("wall");
        dispatch_in(&mut app, press(10.0, 10.0), &wall).await;
        let before = app.document_pack().await.expect("pack");
        let moved = dispatch_in(&mut app, hover(13.0, 10.0), &wall).await;
        assert!(moved.wrote(TypedOperationResultLane::WindowTransient) && !moved.edited_document(), "a move writes the window transient only");
        let after = app.document_pack().await.expect("pack");
        assert!(before.pack == after.pack && before.spr == after.spr, "a preview never changes document bytes");
        let scene = canvas_scene(&mut app, semio_s_artifact_bim_model_kit::editor::bim::modes::edit::windows::plan::BODY_KEY, &wall).await;
        let marks = scene.overlay_layers_json.expect("an overlay lane");
        assert!(marks.contains("preview:"), "the rubber band is painted over the plan");
        assert!(marks.contains("3.00 m"), "with its length");
    });
}

fn batch(samples: &[(f64, f64)]) -> BimCommand {
    let pixels: Vec<[f64; 2]> = samples.iter().map(|(x, y)| { let (x, y) = at(*x, *y); [x, y] }).collect();
    let [x, y] = *pixels.last().expect("a batch carries a sample");
    BimCommand::CanvasPointerMove(semio_s_artifact_bim_model_bim::editor::bim::commands::canvas_pointer_move::CanvasPointerMove { x, y, width: 800.0, height: 600.0, samples: pixels, ..Default::default() })
}

#[test]
fn a_move_batch_follows_every_coalesced_sample_and_each_move_paints_only_the_overlay() {
    on_a_big_stack(|| async {
        let mut app = bim_app_with_demo().await;
        let wall = armed("wall");
        dispatch_in(&mut app, press(10.0, 10.0), &wall).await;
        let plan = semio_s_artifact_bim_model_kit::editor::bim::modes::edit::windows::plan::BODY_KEY;
        let before = app.document_pack().await.expect("pack");
        let first = dispatch_in(&mut app, batch(&[(11.0, 10.0), (12.0, 10.0), (13.0, 10.0)]), &wall).await;
        assert!(first.wrote(TypedOperationResultLane::WindowTransient) && !first.edited_document(), "a batch of moves writes the window transient only");
        let first_scene = canvas_scene(&mut app, plan, &wall).await;
        let one = first_scene.overlay_layers_json.expect("an overlay lane");
        assert!(one.contains("3.00 m"), "the rubber band ends at the newest sample of the batch: {one}");
        dispatch_in(&mut app, batch(&[(14.0, 10.0), (15.0, 10.0)]), &wall).await;
        let second_scene = canvas_scene(&mut app, plan, &wall).await;
        let two = second_scene.overlay_layers_json.expect("an overlay lane");
        assert!(two.contains("5.00 m") && !two.contains("3.00 m"), "the next batch replaces the marks");
        assert_eq!(first_scene.layers_json, second_scene.layers_json, "the plan under the preview is the layer the first move already painted");
        let after = app.document_pack().await.expect("pack");
        assert!(before.pack == after.pack && before.spr == after.spr, "moves never change document bytes");
        let (p50, p95, p99) = semio_s_artifact_bim_model_gestures::editor::bim::gestures::step_latency(semio_s_artifact_bim_model_gestures::editor::bim::gestures::STEP_SITE_MOVE).expect("the trace recorded the move steps");
        assert!(p50 <= p95 && p95 <= p99, "the move latency is on record: {p50} {p95} {p99}");
    });
}

#[test]
#[ignore = "release benchmark"]
fn a_wall_rubber_band_move_fits_the_one_millisecond_interactive_lane_at_the_95th_percentile() {
    on_a_big_stack(|| async {
        let mut app = bim_app_with_demo().await;
        let wall = armed("wall");
        dispatch_in(&mut app, press(10.0, 10.0), &wall).await;
        for step in 0..200 {
            dispatch_in(&mut app, hover(11.0 + f64::from(step % 40) * 0.1, 10.0 + f64::from(step % 7) * 0.1), &wall).await;
        }
        let (_, p95, _) = semio_s_artifact_bim_model_gestures::editor::bim::gestures::step_latency(semio_s_artifact_bim_model_gestures::editor::bim::gestures::STEP_SITE_MOVE).expect("the trace recorded the move steps");
        assert!(u64::from(p95) <= semio_framework_job::INTERACTIVE_LANE_WALL_US, "a move step took {p95} us at the 95th percentile, the interactive lane gives {} us", semio_framework_job::INTERACTIVE_LANE_WALL_US);
    });
}

#[test]
fn escape_cancels_the_chain_and_a_double_click_ends_it() {
    on_a_big_stack(|| async {
        let mut app = bim_app_with_demo().await;
        let wall = armed("wall");
        dispatch_in(&mut app, press(10.0, 10.0), &wall).await;
        dispatch_in(&mut app, BimCommand::CanvasEscape(semio_s_artifact_bim_model_gestures::editor::bim::commands::canvas_escape::CanvasEscape {}), &wall).await;
        assert!(!dispatch_in(&mut app, press(14.0, 10.0), &wall).await.edited_document(), "after escape the next click starts a chain");
        let (x, y) = at(14.0, 10.0);
        dispatch_in(&mut app, BimCommand::CanvasDoubleClick(semio_s_artifact_bim_model_bim::editor::bim::commands::canvas_double_click::CanvasDoubleClick { x, y, width: 800.0, height: 600.0, ..Default::default() }), &wall).await;
        assert!(!dispatch_in(&mut app, press(18.0, 10.0), &wall).await.edited_document(), "after a double click the next click starts a chain");
        assert_eq!(app.snapshot().expect("snapshot").walls.len(), 4);
    });
}

#[test]
fn switching_the_utility_cancels_the_gesture_of_the_window() {
    on_a_big_stack(|| async {
        let mut app = bim_app_with_demo().await;
        dispatch_in(&mut app, press(10.0, 10.0), &armed("wall")).await;
        assert!(!dispatch_in(&mut app, press(14.0, 10.0), &armed("beam")).await.edited_document(), "the beam tool starts its own gesture: the wall chain died with the utility");
        assert_eq!(app.snapshot().expect("snapshot").walls.len(), 4);
    });
}

#[test]
fn the_select_utility_selects_the_wall_under_the_press_and_a_hotkey_arms_a_utility() {
    on_a_big_stack(|| async {
        let mut app = bim_app_with_demo().await;
        let selected = dispatch_in(&mut app, press(4.0, 0.0), &armed("select")).await;
        assert!(!selected.edited_document());
        let selection = app.interaction_state().await.selection.get(semio_s_artifact_bim_model_interaction::editor::bim::interaction::BIM_ELEMENT_DOMAIN).map(|selection| selection.ids.clone()).unwrap_or_default();
        assert_eq!(selection, vec!["w-south".to_string()], "the press selected the wall through the framework's own interaction lane");
        let armed_wall = dispatch_in(&mut app, BimCommand::ArmWall(semio_s_artifact_bim_model_coordination::editor::bim::commands::arm_utility::ArmWall {}), &armed("select")).await;
        assert!(armed_wall.requested_effects.iter().any(|effect| matches!(effect, Effect::SetActiveUtility { window_id, utility_id } if window_id == WINDOW && utility_id == "wall")));
    });
}

#[test]
fn the_world_window_draws_with_the_ground_point_of_its_ray() {
    on_a_big_stack(|| async {
        let mut app = bim_app_with_demo().await;
        let windows = [("bim-world", semio_s_artifact_bim_model_kit::editor::bim::modes::edit::windows::world::WINDOW_KIND_ID)];
        let wall = ViewModel { active_utility_id: Some("wall".into()), ..view(Locale::En, &windows, Some("bim-world")) };
        let down = |x: f64, y: f64| BimCommand::WorldPointerDown(semio_s_artifact_bim_model_gestures::editor::bim::commands::world_pointer_down::WorldPointerDown { position: vec![x, y, 0.0], ..Default::default() });
        assert!(!dispatch_in(&mut app, down(10.0, 10.0), &wall).await.edited_document());
        assert!(dispatch_in(&mut app, down(14.0, 10.0), &wall).await.edited_document(), "two ground points write a wall");
        assert_eq!(app.snapshot().expect("snapshot").walls.len(), 5);
    });
}

fn typed_in(value: &str) -> BimCommand {
    BimCommand::EngagementInput(semio_s_artifact_bim_model_gestures::editor::bim::commands::engagement_input::EngagementInput { value: value.into() })
}

fn submitted(value: &str) -> BimCommand {
    BimCommand::EngagementSubmit(semio_s_artifact_bim_model_gestures::editor::bim::commands::engagement_submit::EngagementSubmit { value: value.into() })
}

#[test]
fn a_wall_is_typed_through_the_entry_field_of_the_mounted_window_and_escape_empties_the_field() {
    on_a_big_stack(|| async {
        let mut app = bim_app_with_demo().await;
        let wall = armed("wall");
        let typing = dispatch_in(&mut app, typed_in("20, 20"), &wall).await;
        assert!(typing.wrote(TypedOperationResultLane::WindowTransient) && typing.wrote(TypedOperationResultLane::Presence) && !typing.edited_document(), "typing keeps the line locally and shares it, and never touches the document");
        let anchor = dispatch_in(&mut app, submitted("20, 20"), &wall).await;
        assert!(!anchor.edited_document() && anchor.wrote(TypedOperationResultLane::WindowTransient), "the first point only anchors the chain and empties the field");
        let second = dispatch_in(&mut app, submitted("@4<0"), &wall).await;
        assert!(second.edited_document(), "the polar offset writes the wall");
        let snapshot = app.snapshot().expect("snapshot");
        let created = snapshot.walls.values().find(|row| semio_s_artifact_bim_model_storey_levels::editor::bim::gestures::plane::axis_ends(&row.axis).0 == [20.0, 20.0]).expect("the typed wall");
        assert_eq!(semio_s_artifact_bim_model_storey_levels::editor::bim::gestures::plane::axis_ends(&created.axis).1, [24.0, 20.0]);
        history_verb(&mut app, "undo").await;
        assert_eq!(app.snapshot().expect("snapshot").walls.len(), 4, "a typed point is one undoable row like a click");
        dispatch_in(&mut app, typed_in("3, 3"), &wall).await;
        let escaped = dispatch_in(&mut app, BimCommand::CanvasEscape(semio_s_artifact_bim_model_gestures::editor::bim::commands::canvas_escape::CanvasEscape {}), &wall).await;
        assert!(escaped.wrote(TypedOperationResultLane::WindowTransient) && escaped.wrote(TypedOperationResultLane::Presence), "escape empties the line it had kept");
    });
}

#[test]
fn tab_takes_the_typed_line_with_it_even_when_it_locks_nothing() {
    use semio_s_artifact_bim_model_gestures::editor::bim::commands::gesture_keys::{GestureNext, GesturePrevious};
    on_a_big_stack(|| async {
        let mut app = bim_app_with_demo().await;
        let wall = armed("wall");
        for command in [BimCommand::GestureNext(GestureNext {}), BimCommand::GesturePrevious(GesturePrevious {})] {
            dispatch_in(&mut app, typed_in("3, 3"), &wall).await;
            let tabbed = dispatch_in(&mut app, command, &wall).await;
            assert!(tabbed.wrote(TypedOperationResultLane::WindowTransient) && tabbed.wrote(TypedOperationResultLane::Presence) && !tabbed.edited_document(), "the kept line is gone, here and for the others");
        }
    });
}

#[test]
fn the_gesture_in_progress_shows_in_the_3d_window_as_its_engagement_preview() {
    on_a_big_stack(|| async {
        let mut app = bim_app_with_demo().await;
        let windows = [("bim-world", semio_s_artifact_bim_model_kit::editor::bim::modes::edit::windows::world::WINDOW_KIND_ID)];
        let wall = ViewModel { active_utility_id: Some("wall".into()), ..view(Locale::En, &windows, Some("bim-world")) };
        assert!(world_scene(&mut app, &wall).await.engagement_preview_json.is_none(), "nothing in progress, nothing shown");
        let down = |x: f64, y: f64| BimCommand::WorldPointerDown(semio_s_artifact_bim_model_gestures::editor::bim::commands::world_pointer_down::WorldPointerDown { position: vec![x, y, 0.0], ..Default::default() });
        dispatch_in(&mut app, down(10.0, 10.0), &wall).await;
        let moved = BimCommand::WorldPointerMove(semio_s_artifact_bim_model_gestures::editor::bim::commands::world_pointer_move::WorldPointerMove { pane: "bim-world".into(), position: vec![13.0, 10.0, 0.0], ..Default::default() });
        dispatch_in(&mut app, moved, &wall).await;
        let preview = world_scene(&mut app, &wall).await.engagement_preview_json.expect("the rubber band shows in 3D");
        assert!(preview.contains("segment") && preview.contains("13"), "{preview}");
    });
}

#[test]
fn a_wall_is_drawn_with_the_arrow_keys_alone_through_the_mounted_window() {
    use semio_s_artifact_bim_model_gestures::editor::bim::commands::cursor_keys::{CursorLeft, CursorPlace, CursorRightFar, CursorUp};
    on_a_big_stack(|| async {
        let mut app = bim_app_with_demo().await;
        let wall = armed("wall");
        let far = || BimCommand::CursorRightFar(CursorRightFar {});
        let moved = dispatch_in(&mut app, far(), &wall).await;
        assert!(moved.wrote(TypedOperationResultLane::WindowTransient) && !moved.edited_document(), "a cursor step shows the tool's marks and writes no document");
        let anchored = dispatch_in(&mut app, BimCommand::CursorPlace(CursorPlace {}), &wall).await;
        assert!(!anchored.edited_document(), "the first place only anchors the chain");
        for _ in 0..3 {
            dispatch_in(&mut app, far(), &wall).await;
        }
        dispatch_in(&mut app, BimCommand::CursorUp(CursorUp {}), &wall).await;
        dispatch_in(&mut app, BimCommand::CursorLeft(CursorLeft {}), &wall).await;
        let second = dispatch_in(&mut app, BimCommand::CursorPlace(CursorPlace {}), &wall).await;
        assert!(second.edited_document(), "the second place writes the wall");
        let snapshot = app.snapshot().expect("snapshot");
        let created = snapshot.walls.values().find(|row| semio_s_artifact_bim_model_storey_levels::editor::bim::gestures::plane::axis_ends(&row.axis).0 == [1.0, 0.0]).expect("the wall drawn from the keyboard cursor");
        assert_eq!(semio_s_artifact_bim_model_storey_levels::editor::bim::gestures::plane::axis_ends(&created.axis).1, [3.9, 0.1], "three coarse steps right, one fine step up and one fine step left from the anchor");
        history_verb(&mut app, "undo").await;
        assert_eq!(app.snapshot().expect("snapshot").walls.len(), 4, "a placed cursor point is one undoable row like a click");
    });
}

#[test]
fn an_offset_previews_in_the_window_transient_and_its_closing_click_writes_one_undoable_row() {
    on_a_big_stack(|| async {
        let mut app = bim_app_with_demo().await;
        let offset = armed("offset");
        assert!(!dispatch_in(&mut app, press(4.0, 0.0), &offset).await.edited_document(), "the press only holds the wall");
        let before = app.document_pack().await.expect("pack");
        let moved = dispatch_in(&mut app, hover(4.0, 1.5), &offset).await;
        assert!(moved.wrote(TypedOperationResultLane::WindowTransient) && !moved.edited_document(), "a move writes the window transient only");
        let after = app.document_pack().await.expect("pack");
        assert!(before.pack == after.pack && before.spr == after.spr, "a preview never changes document bytes");
        let scene = canvas_scene(&mut app, semio_s_artifact_bim_model_kit::editor::bim::modes::edit::windows::plan::BODY_KEY, &offset).await;
        let marks = scene.overlay_layers_json.expect("an overlay lane");
        assert!(marks.contains("preview:") && marks.contains("1.50 m"), "the parallel wall and its distance are painted over the plan");
        assert!(dispatch_in(&mut app, press(4.0, 1.5), &offset).await.edited_document(), "the closing click writes the offset wall");
        assert_eq!(app.snapshot().expect("snapshot").walls.len(), 5);
        history_verb(&mut app, "undo").await;
        assert_eq!(app.snapshot().expect("snapshot").walls.len(), 4, "one row undoes it");
    });
}

#[test]
fn the_shell_learns_of_a_gesture_exactly_while_it_runs() {
    on_a_big_stack(|| async {
        let cases: serde_json::Value = serde_json::from_str(include_str!("🗃️gesture-running.json")).expect("fixture");
        for case in cases.as_array().expect("cases") {
            let mut app = bim_app_with_demo().await;
            let wall = armed("wall");
            for step in case["steps"].as_array().expect("steps") {
                let words: Vec<&str> = step.as_str().expect("step").split(' ').collect();
                let point = |index: usize| words[index].parse::<f64>().expect("coordinate");
                let command = match words[0] {
                    "press" => press(point(1), point(2)),
                    "finish" => {
                        let (x, y) = at(point(1), point(2));
                        BimCommand::CanvasDoubleClick(semio_s_artifact_bim_model_bim::editor::bim::commands::canvas_double_click::CanvasDoubleClick { x, y, width: 800.0, height: 600.0, ..Default::default() })
                    }
                    _ => BimCommand::CanvasEscape(semio_s_artifact_bim_model_gestures::editor::bim::commands::canvas_escape::CanvasEscape {}),
                };
                dispatch_in(&mut app, command, &wall).await;
            }
            let scene = canvas_scene(&mut app, semio_s_artifact_bim_model_kit::editor::bim::modes::edit::windows::plan::BODY_KEY, &wall).await;
            let running = case["running"].as_bool().expect("running");
            assert_eq!(scene.overlay_layers_json.as_deref().is_some_and(|layers| layers.contains("\"gesture\":true")), running, "{case}");
            assert!(!scene.layers_json.contains("\"gesture\":true"), "the drawing lane never carries the flag: {case}");
        }
        let mut app = bim_app_with_demo().await;
        let windows = [("bim-world", semio_s_artifact_bim_model_kit::editor::bim::modes::edit::windows::world::WINDOW_KIND_ID)];
        let wall = ViewModel { active_utility_id: Some("wall".into()), ..view(Locale::En, &windows, Some("bim-world")) };
        let flagged = |scene: semio_plugin::World3dScene| scene.selection_json.contains("\"engagementGesture\":true");
        assert!(!flagged(world_scene(&mut app, &wall).await), "armed and idle");
        dispatch_in(&mut app, BimCommand::WorldPointerDown(semio_s_artifact_bim_model_gestures::editor::bim::commands::world_pointer_down::WorldPointerDown { position: vec![10.0, 10.0, 0.0], ..Default::default() }), &wall).await;
        assert!(flagged(world_scene(&mut app, &wall).await), "running");
        dispatch_in(&mut app, BimCommand::CanvasEscape(semio_s_artifact_bim_model_gestures::editor::bim::commands::canvas_escape::CanvasEscape {}), &wall).await;
        assert!(!flagged(world_scene(&mut app, &wall).await), "cancelled");
        let window = ViewModel { active_utility_id: Some("window".into()), ..view(Locale::En, &windows, Some("bim-world")) };
        let idle = world_scene(&mut app, &window).await;
        assert!(idle.selection_json.contains("\"engagementSurface\":true"), "window placement uses the visible surface");
        let door = ViewModel { active_utility_id: Some("door".into()), ..view(Locale::En, &windows, Some("bim-world")) };
        assert!(world_scene(&mut app, &door).await.selection_json.contains("\"engagementSurface\":true"), "door placement uses the visible surface");
        assert!(!world_scene(&mut app, &wall).await.selection_json.contains("engagementSurface"), "wall placement uses the working plane");
        assert!(idle.selection_json.contains("\"engagementCycle\":true") && !flagged(idle), "Tab cycles the end distances of a new opening before its first click");
    });
}

#[test]
fn the_plan_frames_an_opened_document_and_never_again_once_the_author_draws() {
    on_a_big_stack(|| async {
        let mut app = bim_app_with_demo().await;
        let plan = semio_s_artifact_bim_model_kit::editor::bim::modes::edit::windows::plan::BODY_KEY;
        let (select, wall) = (armed("select"), armed("wall"));
        assert!(canvas_scene(&mut app, plan, &select).await.framing.is_some(), "an opened document is framed");
        assert!(canvas_scene(&mut app, plan, &wall).await.framing.is_none(), "an active tool holds the view");
        dispatch_in(&mut app, press(10.0, 10.0), &wall).await;
        dispatch_in(&mut app, release(10.0, 10.0), &wall).await;
        dispatch_in(&mut app, press(14.0, 10.0), &wall).await;
        assert!(canvas_scene(&mut app, plan, &select).await.framing.is_none(), "putting the tool down does not move the view");
    });
}

#[test]
fn a_line_submitted_with_no_tool_active_is_refused_with_its_reason() {
    on_a_big_stack(|| async {
        let mut app = bim_app_with_demo().await;
        let refused = dispatch_scoped(&mut app, submitted("20, 20"), &armed("select")).await.expect_err("no tool hears the line");
        assert!(refused.contains(semio_s_artifact_bim_model_gestures::editor::bim::gestures::NONE_ACTIVE), "{refused}");
        assert_eq!(app.snapshot().expect("snapshot").walls.len(), 4);
    });
}

fn armed_in(kind: &str, utility: &str) -> ViewModel {
    ViewModel { active_utility_id: Some(utility.into()), ..view(Locale::En, &[(WINDOW, kind)], Some(WINDOW)) }
}

#[test]
fn the_section_frames_an_opened_document_and_holds_while_a_tool_is_armed() {
    on_a_big_stack(|| async {
        let mut app = bim_app_with_demo().await;
        use semio_s_artifact_bim_model_kit::editor::bim::modes::edit::windows::section;
        assert!(canvas_scene(&mut app, section::BODY_KEY, &armed_in(section::WINDOW_KIND_ID, "select")).await.framing.is_some());
        assert!(canvas_scene(&mut app, section::BODY_KEY, &armed_in(section::WINDOW_KIND_ID, "wall")).await.framing.is_none());
    });
}

#[test]
fn the_3d_window_frames_the_whole_model_and_stands_still_once_the_author_draws() {
    on_a_big_stack(|| async {
        let mut app = bim_app_with_demo().await;
        let kind = semio_s_artifact_bim_model_kit::editor::bim::modes::edit::windows::world::WINDOW_KIND_ID;
        let opened = world_scene(&mut app, &armed_in(kind, "select")).await;
        let fit = opened.fit_json.expect("a fit record");
        assert!(fit.contains("boundsMin") && fit.contains("boundsMax"), "the fit is that of the whole model, not of the meshes already loaded: {fit}");
        let armed = world_scene(&mut app, &armed_in(kind, "wall")).await;
        assert!(!armed.fit_json.expect("a fit record").contains("boundsMin"), "an armed tool holds the view");
        assert_eq!(armed.camera_json, opened.camera_json);
        let ground = |x: f64, y: f64| BimCommand::WorldPointerDown(semio_s_artifact_bim_model_gestures::editor::bim::commands::world_pointer_down::WorldPointerDown { position: vec![x, y, 0.0], ..Default::default() });
        dispatch_in(&mut app, ground(40.0, 40.0), &armed_in(kind, "wall")).await;
        dispatch_in(&mut app, ground(44.0, 40.0), &armed_in(kind, "wall")).await;
        assert_eq!(app.snapshot().expect("snapshot").walls.len(), 5);
        assert_eq!(world_scene(&mut app, &armed_in(kind, "select")).await.camera_json, opened.camera_json, "a wall far outside does not move the camera");
    });
}

#[test]
fn a_kept_3d_camera_that_misses_the_model_is_reframed_once_and_the_authors_own_is_kept() {
    on_a_big_stack(|| async {
        let windows = [("bim-world", semio_s_artifact_bim_model_kit::editor::bim::modes::edit::windows::world::WINDOW_KIND_ID)];
        let select = ViewModel { active_utility_id: Some("select".into()), ..view(Locale::En, &windows, Some("bim-world")) };
        let looking = |target: [f64; 3]| BimCommand::SetCamera(semio_s_artifact_bim_model_coordination::editor::bim::commands::set_camera::SetCamera { camera2d: None, camera3d: Some(store::Viewport3dOrbit { position: [target[0] + 10.0, target[1] - 10.0, 10.0], target, zoom: 1.0, up: None }) });
        let fits = |scene: semio_plugin::World3dScene| scene.fit_json.expect("a fit lane").contains("\"enabled\":true");
        let mut app = bim_app_with_demo().await;
        dispatch_in(&mut app, looking([500.0, 500.0, 0.0]), &select).await;
        assert!(fits(world_scene(&mut app, &select).await), "a kept camera beside the model is framed again");
        dispatch_in(&mut app, looking([4.0, 2.0, 1.0]), &select).await;
        assert!(!fits(world_scene(&mut app, &select).await), "the camera the host answers with stays");
        dispatch_in(&mut app, looking([600.0, 0.0, 0.0]), &select).await;
        assert!(!fits(world_scene(&mut app, &select).await), "the author's own pan away is never taken back");
        let mut app = bim_app_with_demo().await;
        dispatch_in(&mut app, looking([4.0, 2.0, 1.0]), &select).await;
        assert!(!fits(world_scene(&mut app, &select).await), "a kept camera that looks at the model is kept");
    });
}
