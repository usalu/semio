//! 🖱️ A hover flood of local interaction queries leaves every later command its snapshot reads: a pointer command completes within a bounded number of host turns on the route that carries the browser's real issued grant.

use crate::context::{close, dispatch, fem2d_mounted_app, settle_pending, view, Fem2dApp, FEM2D_TEST_INSTANCE};
use semio_framework_value::DslValue;
use semio_os_kernel::{LocalInteractionQueryReply, LocalInteractionQueryToken};
use semio_plugin::artifact_app_laws::{dispatch_fixture_action, fixture_identity, fixture_mounted_policy, fixture_renew_turn, retain_original_ownership_receipts, meta, settle_registered_typed_operation, OriginalFixtureCaller};
use semio_plugin::PluginApp as _;
use semio_s_artifact_fem_2d_editor::editor::fem2d::Fem2dCommand;
use semio_s_artifact_fem_2d_editor_commands::editor::fem2d::commands::add_node::AddNode;
use semio_s_artifact_fem_2d_editor_commands::editor::fem2d::commands::patch_node::PatchNode;

const HOVERS: u64 = 450;
const HOVER_TURNS: usize = 2;
const TURN_BOUND: usize = 1_500;

async fn pointer(app: &mut Fem2dApp, name: &str, payload: DslValue) -> semio_plugin::InvocationResult {
    let mut view = view(semio_s_artifact_fem_2d_editor_model_window::editor::fem2d::modes::edit::windows::model::WINDOW_KIND_ID);
    view.active_utility_id = Some("selectDirect".into());
    view.active_mode_id = Some("edit".into());
    let mut action = meta("local");
    action.view_state = Some(view.into());
    let mut invoked = dispatch_fixture_action(&mut app.0, name, Some(payload), &action, &mut fixture_identity(), app.1.cx(), fixture_mounted_policy().maintenance).await.expect("dispatch the pointer action");
    let settled = settle_registered_typed_operation(&mut app.0, FEM2D_TEST_INSTANCE, fixture_mounted_policy(), &mut fixture_identity(), app.1.cx()).await.expect("settle the pointer action");
    invoked.requested_effects.extend(settled.effects);
    invoked
}

fn turn(app: &mut Fem2dApp) {
    let policy = fixture_mounted_policy();
    let grant = app.1.cx().retained_grant();
    fixture_renew_turn(app.1.cx(), OriginalFixtureCaller::turn_fuel(), grant).expect("renew the host turn");
    app.0.maintenance_step(app.1.cx(), policy.maintenance).expect("maintain");
    let grant = app.1.cx().retained_grant();
    fixture_renew_turn(app.1.cx(), OriginalFixtureCaller::turn_fuel(), grant).expect("renew the host turn");
    ::semio_framework_async::poll::resolve_ready(app.0.advance_typed_operation_publication(&mut fixture_identity(), app.1.cx())).expect("the typed operation turn advances");
    retain_original_ownership_receipts(&mut app.0, policy, &mut Vec::new()).expect("the turn receipts are taken");
}

fn drain_replies(app: &mut Fem2dApp) -> bool {
    let mut closed = false;
    while let Some(reply) = app.0.take_local_interaction_query_reply() {
        match reply {
            LocalInteractionQueryReply::Page { page } => {
                let token = LocalInteractionQueryToken { request_id: page.request_id, query_generation: page.query_generation, identity: page.identity.clone(), ordinal: page.ordinal };
                app.0.acknowledge_local_interaction_query(&token);
            }
            LocalInteractionQueryReply::Closed { .. } => closed = true,
            LocalInteractionQueryReply::Started { .. } => {}
            LocalInteractionQueryReply::Rejected { code, .. } => panic!("the hover query was rejected: {code:?}"),
        }
    }
    closed
}

fn hover(app: &mut Fem2dApp, request: u64) -> bool {
    let admitted = app.0.begin_local_interaction_query(request, request + 1).is_none();
    for _ in 0..HOVER_TURNS {
        turn(app);
        drain_replies(app);
    }
    admitted
}

fn settle_hovers(app: &mut Fem2dApp) {
    for _ in 0..HOVER_TURNS {
        turn(app);
        drain_replies(app);
    }
}

fn payload(x: f64, y: f64) -> DslValue {
    DslValue::from(&serde_json::json!({ "x": x, "y": y, "width": 800.0, "height": 600.0, "samples": [[x, y]] }))
}

/// 🖱️ LAW: hundreds of hover queries (each holds the document, config and interaction snapshot reads and returns them to be retired) never leave the next pointer command or edit waiting more than a bounded number of host turns, because a command that finds the read issuer short of headroom retires returned reads at the turn's own grant and not one item per turn.
#[semio_framework_async_macros::async_test]
async fn a_hover_flood_never_starves_the_next_command_of_its_snapshot_reads() {
    let mut app = fem2d_mounted_app();
    let fuel = semio_plugin::artifact_app_laws::arm_host_turn_fuel(50_000_000);
    let _grant = semio_plugin::artifact_app_laws::arm_host_turn_grant(semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT.preparation);
    for request in 0..HOVERS {
        hover(&mut app, request);
    }
    settle_hovers(&mut app);
    let _lifetime = semio_plugin::artifact_app_laws::arm_host_lifetime(app.1.cx());
    let before = fuel.turns();
    let moved = pointer(&mut app, "canvasPointerMove", payload(120.0, 80.0)).await;
    let pointer_turns = fuel.turns() - before;
    drop(moved);
    let before = fuel.turns();
    dispatch(&mut app, Fem2dCommand::AddNode(AddNode { x: 1.0, y: 2.0 })).await;
    let edit_turns = fuel.turns() - before;
    settle_pending(&mut app).await.expect("the edit settles");
    eprintln!("after {HOVERS} hovers: pointer {pointer_turns} turns, edit {edit_turns} turns");
    close(&mut app);
    assert!(pointer_turns <= TURN_BOUND, "the pointer command took {pointer_turns} host turns after {HOVERS} hovers");
    assert!(edit_turns <= TURN_BOUND, "the edit took {edit_turns} host turns after {HOVERS} hovers");
}

fn click_payload(x: f64, y: f64) -> DslValue {
    DslValue::from(&serde_json::json!({ "x": x, "y": y, "width": 800.0, "height": 600.0, "button": 0, "shift": false, "ctrl": false, "meta": false, "alt": false }))
}

fn release_payload(x: f64, y: f64) -> DslValue {
    DslValue::from(&serde_json::json!({ "x": x, "y": y, "width": 800.0, "height": 600.0, "shift": false, "ctrl": false, "meta": false, "alt": false }))
}

const CLICKS: usize = 6;

/// 🖱️ LAW: after a history of direct-select clicks the next inspector edit is admitted within a bounded number of host turns, whatever the tool follow still has to fold of that history.
#[semio_framework_async_macros::async_test]
async fn a_click_history_never_starves_the_next_edit() {
    let mut app = fem2d_mounted_app();
    let fuel = semio_plugin::artifact_app_laws::arm_host_turn_fuel(50_000_000);
    let _grant = semio_plugin::artifact_app_laws::arm_host_turn_grant(semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT.preparation);
    let _lifetime = semio_plugin::artifact_app_laws::arm_host_lifetime(app.1.cx());
    for click in 0..CLICKS {
        let (x, y) = if click % 2 == 0 { (520.0, 387.0) } else { (439.0, 427.0) };
        let _ = pointer(&mut app, "canvasPointerMove", payload(x, y)).await;
        let _ = pointer(&mut app, "canvasPointerDown", click_payload(x, y)).await;
        let _ = pointer(&mut app, "canvasPointerUp", release_payload(x, y)).await;
    }
    let before = fuel.turns();
    dispatch(&mut app, Fem2dCommand::PatchNode(PatchNode { id: "n1".into(), field: "x".into(), value: "5.5".into() })).await;
    let edit_turns = fuel.turns() - before;
    settle_pending(&mut app).await.expect("the edit settles");
    eprintln!("after {CLICKS} clicks: edit {edit_turns} turns");
    close(&mut app);
    assert!(edit_turns <= TURN_BOUND, "the edit took {edit_turns} host turns after {CLICKS} clicks");
}
