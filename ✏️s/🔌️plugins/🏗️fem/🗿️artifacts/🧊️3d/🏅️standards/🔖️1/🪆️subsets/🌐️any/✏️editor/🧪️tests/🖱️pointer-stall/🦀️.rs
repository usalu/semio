//! 🖱️ A hover flood of local interaction queries leaves every later command its snapshot reads: an edit completes within a bounded number of host turns on the route that carries the browser's real issued grant.

use crate::context::{close, dispatch, fem3d_app, Fem3dApp};
use semio_os_kernel::{LocalInteractionQueryReply, LocalInteractionQueryToken};
use semio_plugin::artifact_app_laws::{fixture_identity, fixture_mounted_policy, fixture_renew_turn, retain_original_ownership_receipts, OriginalFixtureCaller};
use semio_plugin::PluginApp as _;
use semio_s_artifact_fem_3d_editor::editor::fem3d::Fem3dCommand;
use semio_s_artifact_fem_3d_editor_commands::editor::fem3d::commands::add_node::AddNode;

const HOVERS: u64 = 450;
const TURN_BOUND: usize = 1_500;

fn turn(app: &mut Fem3dApp) {
    let policy = fixture_mounted_policy();
    let grant = app.1.cx().retained_grant();
    fixture_renew_turn(app.1.cx(), OriginalFixtureCaller::turn_fuel(), grant).expect("renew the host turn");
    app.0.maintenance_step(app.1.cx(), policy.maintenance).expect("maintain");
    let grant = app.1.cx().retained_grant();
    fixture_renew_turn(app.1.cx(), OriginalFixtureCaller::turn_fuel(), grant).expect("renew the host turn");
    ::semio_framework_async::poll::resolve_ready(app.0.advance_typed_operation_publication(&mut fixture_identity(), app.1.cx())).expect("the typed operation turn advances");
    retain_original_ownership_receipts(&mut app.0, policy, &mut Vec::new()).expect("the turn receipts are taken");
}

fn drain_replies(app: &mut Fem3dApp) -> bool {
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

fn hover(app: &mut Fem3dApp, request: u64) {
    for _ in 0..8_192 {
        if app.0.begin_local_interaction_query(request, request + 1).is_none() {
            return;
        }
        turn(app);
        drain_replies(app);
    }
    panic!("the previous hover query never closed");
}

fn settle_hovers(app: &mut Fem3dApp) {
    for _ in 0..64 {
        turn(app);
        drain_replies(app);
    }
}

/// 🖱️ LAW: hundreds of hover queries (each holds the document, config and interaction snapshot reads and returns them to be retired) never leave the next edit waiting more than a bounded number of host turns, because a command that finds the read issuer short of headroom retires returned reads at the turn's own grant and not one item per turn.
#[semio_framework_async_macros::async_test]
async fn a_hover_flood_never_starves_the_next_command_of_its_snapshot_reads() {
    let mut app = fem3d_app();
    let fuel = semio_plugin::artifact_app_laws::arm_host_turn_fuel(50_000_000);
    let _grant = semio_plugin::artifact_app_laws::arm_host_turn_grant(semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT.preparation);
    for request in 0..HOVERS {
        hover(&mut app, request);
    }
    settle_hovers(&mut app);
    let _lifetime = semio_plugin::artifact_app_laws::arm_host_lifetime(app.1.cx());
    let before = fuel.turns();
    dispatch(&mut app, Fem3dCommand::AddNode(AddNode { x: 1.0, y: 2.0, z: 3.0 })).await;
    let edit_turns = fuel.turns() - before;
    eprintln!("after {HOVERS} hovers: edit {edit_turns} turns");
    close(&mut app);
    assert!(edit_turns <= TURN_BOUND, "the edit took {edit_turns} host turns after {HOVERS} hovers");
}
