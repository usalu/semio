//! 🪟️ Every window and panel surface of a Demo layout instance reaches its first render under the host's per-turn interactive grant.

use semio_plugin::PluginApp;
use semio_s_artifact_layout_layout_editor::unit_tests::context::{self, layout_app};
use semio_s_artifact_layout_layout_editor_commands::modes::edit::windows::blueprint::LAYOUT_PLAY_BODY_BLUEPRINT;
use semio_s_artifact_layout_layout_editor_commands::modes::edit::windows::preview::LAYOUT_PLAY_BODY_PREVIEW;
use semio_s_artifact_layout_layout_editor_panels::catalogue::LAYOUT_PLAY_BODY_CATALOGUE;
use semio_s_artifact_layout_layout_editor_panels::document::LAYOUT_PLAY_BODY_ARTIFACT;
use semio_s_artifact_layout_layout_editor_panels::inspection::LAYOUT_PLAY_BODY_INSPECTION;
use semio_s_artifact_layout_layout_editor_panels::preflight::LAYOUT_PLAY_BODY_PREFLIGHT;
use semio_plugin::artifact_app_laws::{arm_host_turn_grant, fixture_renew_turn, FixtureUiArena, OriginalFixtureCaller};
use semio_plugin::{MountedOwnerPolicyV1, FRAMEWORK_HISTORY_BODY_KEY};

/// 🔢️ Host turns one body may need under the interactive grant; the Demo Blueprint measured 13 485 turns before the render loop spent a turn's grant, 4 605 after it, and 88 once paragraph steps, record admission and render-work retirement are batched by real work.
const TURN_BOUND: usize = 128;

/// ⏱️ Host turns one body needs to publish its first render when each turn renders it exactly once, as the reactor does.
async fn turns_to_first_render(app: &mut context::LayoutApp, body_key: &str) -> usize {
    let view = context::body_view(body_key);
    let context::LayoutApp(app, scope) = app;
    let _grant = arm_host_turn_grant(MountedOwnerPolicyV1::INTERACTIVE_COMPONENT.preparation);
    let _arena = FixtureUiArena::admit();
    let cx = scope.cx();
    let (fuel, grant) = (OriginalFixtureCaller::turn_fuel(), cx.original_turn_ceiling().0);
    for turn in 1..=TURN_BOUND {
        fixture_renew_turn(cx, fuel, grant).expect("host turn renews");
        if Box::pin(app.render(body_key, None, &view, cx)).await.expect("render turn").is_some() {
            for _ in 0..TURN_BOUND {
                fixture_renew_turn(cx, fuel, grant).expect("host turn renews");
                if app.close_render_work_request(cx).expect("render release turn") == Some(true) {
                    return turn;
                }
            }
            panic!("{body_key} render release never completed");
        }
    }
    panic!("{body_key} published no render within {TURN_BOUND} host turns");
}

/// ⚖️ LAW: every window and panel body of a layout instance showing the Demo example renders within a bounded number of host turns.
#[semio_framework_async_macros::async_test]
async fn every_surface_of_the_demo_instance_renders_within_a_bounded_number_of_turns() {
    let mut app = layout_app().await;
    for body_key in [LAYOUT_PLAY_BODY_BLUEPRINT, LAYOUT_PLAY_BODY_PREVIEW, LAYOUT_PLAY_BODY_ARTIFACT, LAYOUT_PLAY_BODY_CATALOGUE, LAYOUT_PLAY_BODY_PREFLIGHT, LAYOUT_PLAY_BODY_INSPECTION, FRAMEWORK_HISTORY_BODY_KEY] {
        turns_to_first_render(&mut app, body_key).await;
    }
    app.close_fixture();
}
