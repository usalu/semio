//! 🚪️ Laws of leaving a tool and of what a tool takes from the selection: no tool rests in a state that waits only for
//! `start`, and a selected thing that does not fit the current step is left out with a hint.
//! @see [`super::super::is_dormant`], [`super::super::inject_selection`]

use super::*;

fn solid_and_line() -> CommitScene {
    let boxed = CadObject { id: "block".into(), label: CadObjectName::literal("block"), typology: "spatial.shape.primitive.box".into(), visible: true, locked: false, origin: [0.0; 3], orientation: Some([0.0, 0.0, 0.0, 1.0]), scale: None, mesh_url: None, extent: Some([4.0, 3.0, 2.0]), solid_handle: None, primitives: Vec::new(), styling: Default::default() };
    let line = wires::curve_object(wires::POLYLINE_TYPOLOGY, CadObjectName::literal("rail"), &wires::line_run(&[[0.0, 5.0, 0.0], [4.0, 5.0, 0.0]], false), &|_| "rail".to_string()).expect("curve");
    CommitScene::new(vec![boxed], None).with_created(&[line])
}

fn started(tool: &str, scene: &CommitScene) -> CadEngagementScratch {
    let mut session = start_session(tool, CadPaneId::Shape).expect("session");
    attach_scene(&mut session, std::sync::Arc::new(SceneIndex::build(scene)));
    let _ = apply_event(&mut session, "start", None);
    session
}

#[semio_framework_async_macros::async_test]
async fn a_selected_solid_is_no_curve_for_fillet_and_chamfer() {
    let scene = solid_and_line();
    for tool in ["edit.fillet", "edit.chamfer"] {
        let mut session = started(tool, &scene);
        let (state, context) = (session.state.clone(), session.context.clone());
        assert!(!inject_selection(&mut session, &scene, &["block".to_string()]), "{tool}");
        assert_eq!(session.state, state, "{tool} stays at its first step");
        assert_eq!(ignored_hint(&session, Locale::En).as_deref(), Some("Pick edges of the solid"), "{tool}");
        assert_eq!(ignored_hint(&session, Locale::De).as_deref(), Some("Wähle Kanten des Körpers"), "{tool}");
        session.context.0.remove("ignoredPicks");
        assert_eq!(session.context, context, "{tool} holds nothing of the solid");
        assert!(inject_selection(&mut session, &scene, &["rail".to_string()]), "{tool} takes a curve");
        assert_eq!(ignored_hint(&session, Locale::En), None, "{tool}");
    }
}

#[semio_framework_async_macros::async_test]
async fn a_tool_for_solids_leaves_a_curve_out() {
    let scene = solid_and_line();
    let mut session = started("solid.booleanUnion", &scene);
    assert!(inject_selection(&mut session, &scene, &["block".to_string(), "rail".to_string()]));
    assert_eq!(ignored_hint(&session, Locale::En).as_deref(), Some("The selected object does not fit this step"));
}

/// 💤️ Over every tool: after `cancel` it is either still in a working step or dormant, and a started tool never is.
#[semio_framework_async_macros::async_test]
async fn a_started_tool_is_never_dormant_and_a_resting_one_is() {
    let scene = solid_and_line();
    for entry in catalog() {
        let fresh = start_session(&entry.id, CadPaneId::Shape).expect("session");
        let waits_for_start = keyed_transitions(&fresh).iter().all(|transition| transition.event_kind == "start") && !keyed_transitions(&fresh).is_empty();
        assert_eq!(is_dormant(&fresh), waits_for_start, "{}", entry.id);
        assert!(!is_dormant(&started(&entry.id, &scene)), "{}", entry.id);
    }
    assert!(is_transition_event("cancel"));
    assert!(!is_transition_event("edit.fillet"), "a tool id is no transition");
}

/// 🎨️ An object still selected from the first group when the second one is taken does not join the second group.
#[test]
fn the_second_operand_group_never_holds_an_object_of_the_first() {
    let records = |ids: &[&str]| DslValue::Array(ids.iter().map(|id| DslValue::object([("id".to_string(), DslValue::String((*id).to_string()))])).collect());
    for (tool, [first, second]) in [("solid.booleanDifference", ["baseObjects", "cutterObjects"]), ("solid.booleanIntersection", ["firstSet", "secondSet"])] {
        let mut session = start_session(tool, CadPaneId::Shape).expect("session");
        session.context.0.insert(first.to_string(), records(&["box"]));
        session.context.0.insert(second.to_string(), records(&["box", "ball"]));
        assert_eq!(operand_groups(&session), Some([vec!["box".to_string()], vec!["ball".to_string()]]), "{tool}");
    }
    assert_eq!(operand_groups(&start_session("solid.booleanUnion", CadPaneId::Shape).expect("session")), None);
}
