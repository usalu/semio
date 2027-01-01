//! 🧪️ Group ownership, atomic failure and the one-transaction law of document-axis keyboard movement.
#[allow(unused_imports)] use semio_s_artifact_draw_drawing_editor_tool::{drawing_rebound_points, drawing_tool_emit, point_selection_effect, DrawingSession, DrawingTool};
#[allow(unused_imports)] use semio_s_artifact_draw_drawing_editor_interaction::points;
#[allow(unused_imports)] use semio_s_artifact_draw_drawing_transform::drag_layers::mutation::drag_layers;
#[allow(unused_imports)] use semio_s_artifact_draw_drawing_transform::drag_path_points::mutation::{drag_path_points, DrawingPathPointTarget};
#[allow(unused_imports)] use semio_s_artifact_draw_drawing_mutations::DrawingMutation;
#[allow(unused_imports)] use semio_s_artifact_draw_drawing_model::DrawingLayerNode;
#[allow(unused_imports)] use semio_s_artifact_draw_drawing_model::snapshot::DrawingSnapshot;
#[allow(unused_imports)] use semio_plugin::{ArtifactView,ConfigView,Emit,Fault,NoConfig,NoConfigMutation};
#[allow(unused_imports)] use std::collections::{BTreeMap,BTreeSet};
#[allow(unused_imports)] use semio_s_artifact_draw_drawing_editor_commands::nudge_selection::*;

/// ⌨️ The emission of one right-nudge verb of `session`'s selection by `delta`.
fn plan(document:&DrawingSnapshot,session:&mut DrawingSession,delta:[f64;2])->Result<Emit<DrawingMutation,NoConfigMutation>,Fault> {
    let history=semio_plugin::HistoryView::empty();
    nudge(&ArtifactView::with_operation(document,&history,semio_s_artifact_draw_drawing_editor::identity_test::operation()),session,"nudgeSelectionRight",delta,None,None)
}

fn document()->DrawingSnapshot {
    let mut child=semio_s_artifact_draw_drawing_model::create_layer_by_kind(semio_s_artifact_draw_drawing_model::identity::DrawingIdentity::admit((("shape:rect")).to_string().into()).expect("nonempty authored identity"), "shape:rect");
    semio_s_artifact_draw_drawing_model::layer_base_mut(&mut child).id="child".into();
    let mut group=semio_s_artifact_draw_drawing_model::create_layer_by_kind(semio_s_artifact_draw_drawing_model::identity::DrawingIdentity::admit((("group")).to_string().into()).expect("nonempty authored identity"), "group");
    if let DrawingLayerNode::Group(group)=&mut group {
        group.base.id="parent".into();group.base.transform.rotation=std::f64::consts::FRAC_PI_2;group.base.transform.scale_x=2.0;group.base.transform.scale_y=4.0;group.children=vec![child].into();
    }
    DrawingSnapshot {layers:vec![group].into(),..Default::default()}
}

#[test]
fn selected_ancestor_owns_descendant_movement_once() {
    for ids in [vec!["child"],vec!["parent","child"]] {
        let before=document();let mut after=before.clone();
        let mut session=DrawingSession::default();session.interaction.ids=ids.iter().map(|id|(*id).into()).collect();
        let emit=plan(&before,&mut session,[10.0,-5.0]).unwrap();assert_eq!(emit.artifact_mutations.len(),1);
        for mutation in emit.artifact_mutations {semio_s_artifact_draw_drawing_mutations::text::apply_drawing_mutation(&mut after,&mutation).unwrap();}
        let original=semio_s_artifact_draw_drawing_scene::preparation::testkit::scene_nodes(&before)[0].transform;
        let moved=semio_s_artifact_draw_drawing_scene::preparation::testkit::scene_nodes(&after)[0].transform;
        assert!((moved[4]-original[4]-10.0).abs()<1e-10 && (moved[5]-original[5]+5.0).abs()<1e-10);
        for i in 0..4 {assert!((moved[i]-original[i]).abs()<1e-10);}
        if ids.len()==2 {assert_eq!(semio_s_artifact_draw_drawing_model::find_drawing_layer(&after,"child"),semio_s_artifact_draw_drawing_model::find_drawing_layer(&before,"child"));}
    }
}

#[test]
fn nudge_rejects_unavailable_targets_without_mutating_source() {
    for mode in ["locked","hidden","singular","missing"] {
        let mut before=document();
        let base=semio_s_artifact_draw_drawing_model::layer_base_mut(&mut before.layers[0]);
        match mode {"locked"=>base.locked=true,"hidden"=>base.visible=false,"singular"=>base.transform.scale_x=0.0,_=>{}}
        let saved=before.clone();let mut session=DrawingSession::default();
        session.interaction.ids=vec![if mode=="missing" {"missing"} else {"child"}.into()];
        assert!(plan(&before,&mut session,[1.0,0.0]).is_err(),"{mode}");assert_eq!(before,saved);
    }
}

#[test]
fn every_tool_moves_the_selected_layers_and_node_editing_without_points_moves_nothing() {
    let source=document();let mut session=DrawingSession::default();session.interaction.ids=vec!["child".into()];
    for utility in ["pen","trace","shapeRect","pencil"] {
        session.active_utility_id=utility.into();assert_eq!(plan(&source,&mut session,[1.0,0.0]).unwrap().artifact_mutations.len(),1,"{utility}");
    }
    session.active_utility_id="editNodes".into();assert!(plan(&source,&mut session,[1.0,0.0]).unwrap().artifact_mutations.is_empty());
}

#[test]
fn stale_point_reference_rejects_the_entire_selection() {
    let segments=vec![semio_s_artifact_draw_drawing_model::PathSegment::Move {to:[0.0,0.0]},semio_s_artifact_draw_drawing_model::PathSegment::Line {to:[10.0,0.0]}];
    let mut paths=Vec::new();
    for id in ["first","second"] {let mut path=semio_s_artifact_draw_drawing_model::create_drawing_path_layer(semio_s_artifact_draw_drawing_model::identity::DrawingIdentity::admit(((id)).to_string().into()).expect("nonempty authored identity"), id,segments.clone().into());semio_s_artifact_draw_drawing_model::layer_base_mut(&mut path).id=id.into();paths.push(path);}
    let source=DrawingSnapshot {layers:paths.into(),..Default::default()};let saved=source.clone();
    let mut session=semio_s_artifact_draw_drawing_editor::identity_test::session("editNodes","");session.interaction.ids=vec!["first".into(),"second".into()];
    let geometry=points::geometry_id(&segments).unwrap();
    session.interaction.points=vec![points::point_id("first",&geometry,1,semio_s_artifact_draw_drawing_geometry::editing::PathPoint::Anchor).unwrap(),points::point_id("second",&"0".repeat(64),1,semio_s_artifact_draw_drawing_geometry::editing::PathPoint::Anchor).unwrap()];
    assert!(plan(&source,&mut session,[1.0,0.0]).is_err());assert_eq!(source,saved);
}

#[test]
fn one_nudge_is_one_tool_transaction_of_one_relative_leaf() {
    let source=document();
    let mut session=semio_s_artifact_draw_drawing_editor::identity_test::session("selectDirect","nudge-seed");session.interaction.ids=vec!["parent".into(),"child".into()];
    let first=plan(&source,&mut session,[10.0,-5.0]).unwrap();
    assert_eq!(first.artifact_mutations,vec![drag_layers(vec!["parent".into()].into(),10.0,-5.0)],"the ancestor owns its descendant's movement");
    let transaction=first.transaction.clone().expect("a nudge commits as one tool transaction");
    assert_eq!(transaction.tool,"s.draw.drawing@1/*#editor#nudgeSelectionRight");

    let second=plan(&source,&mut session,[10.0,-5.0]).unwrap();
    assert_ne!(second.transaction.expect("a second nudge is its own transaction").id,transaction.id);
    let label=<DrawingMutation as protocol::SemanticMutation<DrawingSnapshot>>::label(&first.artifact_mutations[0]);
    assert_eq!(label.resolve(semio_ui_locale::Terminology::Native,semio_ui_locale::Locale::En),"Drag 1 layer by (10, -5)");
    assert_eq!(label.resolve(semio_ui_locale::Terminology::Native,semio_ui_locale::Locale::De),"1 Ebene um (10; -5) ziehen");
}

#[test]
fn a_node_nudge_drags_the_selected_points_and_rebinds_them() {
    let segments=vec![semio_s_artifact_draw_drawing_model::PathSegment::Move {to:[0.0,0.0]},semio_s_artifact_draw_drawing_model::PathSegment::Line {to:[10.0,0.0]}];
    let mut path=semio_s_artifact_draw_drawing_model::create_drawing_path_layer(semio_s_artifact_draw_drawing_model::identity::DrawingIdentity::admit((("Path")).to_string().into()).expect("nonempty authored identity"), "Path",segments.clone().into());semio_s_artifact_draw_drawing_model::layer_base_mut(&mut path).id="path".into();
    let source=DrawingSnapshot {layers:vec![path].into(),..Default::default()};
    let geometry=points::geometry_id(&segments).unwrap();
    let mut session=semio_s_artifact_draw_drawing_editor::identity_test::session("editNodes","");session.interaction.ids=vec!["path".into()];
    session.interaction.points=vec![points::point_id("path",&geometry,1,semio_s_artifact_draw_drawing_geometry::editing::PathPoint::Anchor).unwrap()];
    let emit=plan(&source,&mut session,[1.0,0.0]).unwrap();
    assert_eq!(emit.artifact_mutations,vec![drag_path_points(vec![DrawingPathPointTarget {layer_id:"path".into(),index:1,point:semio_s_artifact_draw_drawing_geometry::editing::PathPoint::Anchor}].into(),1.0,0.0)]);
    assert!(emit.transaction.is_some());
    let mut moved=source.clone();semio_s_artifact_draw_drawing_mutations::text::apply_drawing_mutation(&mut moved,&emit.artifact_mutations[0]).unwrap();
    let DrawingLayerNode::Path(path)=&moved.layers[0] else {panic!("a path")};
    let rebound=points::point_id("path",&points::geometry_id(&path.segments).unwrap(),1,semio_s_artifact_draw_drawing_geometry::editing::PathPoint::Anchor).unwrap();
    assert!(emit.effects.contains(&point_selection_effect(&[rebound])),"the point selection follows the moved geometry");
}

/// ⌨️ Eight nudges planned back to back against the SAME stale base are relative leaves: applied in order to the live document they sum to 8 × step, so a rerun or a rebase never loses one.
#[test]
fn eight_back_to_back_nudges_move_the_selection_by_eight_steps() {
    let base=document();let mut live=base.clone();
    let mut session=semio_s_artifact_draw_drawing_editor::identity_test::session("selectDirect","nudge-seed");session.interaction.ids=vec!["parent".into()];
    let plans:Vec<_>=(0..8).map(|_|plan(&base,&mut session,[10.0,-5.0]).unwrap()).collect();
    for emit in plans {assert_eq!(emit.artifact_mutations.len(),1);for mutation in emit.artifact_mutations {semio_s_artifact_draw_drawing_mutations::text::apply_drawing_mutation(&mut live,&mutation).unwrap();}}
    let original=semio_s_artifact_draw_drawing_scene::preparation::testkit::scene_nodes(&base)[0].transform;
    let moved=semio_s_artifact_draw_drawing_scene::preparation::testkit::scene_nodes(&live)[0].transform;
    assert!((moved[4]-original[4]-80.0).abs()<1e-9 && (moved[5]-original[5]+40.0).abs()<1e-9,"final position is the original plus 8 steps: {moved:?} from {original:?}");
}

#[test]
fn a_held_press_writes_one_change_of_the_whole_distance() {
    let fixture:serde_json::Value=serde_json::from_str(include_str!("../🧫️fixtures/⏸️hold.json")).unwrap();
    let history=semio_plugin::HistoryView::empty();
    for case in fixture["cases"].as_array().unwrap() {
        let before=document();let mut after=before.clone();
        let mut session=DrawingSession::default();session.interaction.ids=vec!["parent".into()];session.active_utility_id="selectDirect".into();
        let mut written=0;
        for sent in case["sent"].as_array().unwrap() {
            let verb=sent[0].as_str().unwrap();
            let delta=fixture["deltas"][verb].as_array().unwrap();
            let view=ArtifactView::with_operation(&before,&history,semio_s_artifact_draw_drawing_editor::identity_test::operation());
            let emit=nudge(&view,&mut session,verb,[delta[0].as_f64().unwrap(),delta[1].as_f64().unwrap()],sent[1].as_str(),sent[2].as_u64().map(|times|times as u32)).unwrap();
            for mutation in &emit.artifact_mutations {written+=1;semio_s_artifact_draw_drawing_mutations::text::apply_drawing_mutation(&mut after,mutation).unwrap();}
        }
        assert!(session.held_nudge.is_none(),"{}",case["name"]);
        assert_eq!(written,usize::from(case["moved"]!=serde_json::json!([0,0])),"{}",case["name"]);
        let original=semio_s_artifact_draw_drawing_scene::preparation::testkit::scene_nodes(&before)[0].transform;
        let moved=semio_s_artifact_draw_drawing_scene::preparation::testkit::scene_nodes(&after)[0].transform;
        for (axis,at) in [(0,4),(1,5)] {assert!((moved[at]-original[at]-case["moved"][axis].as_f64().unwrap()).abs()<1e-10,"{}",case["name"]);}
    }
}

#[test]
fn a_zero_net_node_nudge_clears_its_preview_without_a_transaction() {
    let segments=vec![semio_s_artifact_draw_drawing_model::PathSegment::Move {to:[0.0,0.0]},semio_s_artifact_draw_drawing_model::PathSegment::Line {to:[10.0,0.0]}];
    let mut path=semio_s_artifact_draw_drawing_model::create_drawing_path_layer(semio_s_artifact_draw_drawing_model::identity::DrawingIdentity::admit("Path".to_string().into()).unwrap(), "Path",segments.clone().into());
    semio_s_artifact_draw_drawing_model::layer_base_mut(&mut path).id="path".into();
    let source=DrawingSnapshot {layers:vec![path].into(),..Default::default()};
    let mut session=semio_s_artifact_draw_drawing_editor::identity_test::session("editNodes", "");
    session.interaction.ids=vec!["path".into()];
    session.interaction.points=vec![points::point_id("path", &points::geometry_id(&segments).unwrap(),1,semio_s_artifact_draw_drawing_geometry::editing::PathPoint::Anchor).unwrap()];
    let selected=session.interaction.points.clone();
    let history=semio_plugin::HistoryView::empty();
    let view=ArtifactView::with_operation(&source,&history,semio_s_artifact_draw_drawing_editor::identity_test::operation());
    nudge(&view,&mut session,"nudgeSelectionRight",[1.0,0.0],Some("step"),Some(1)).unwrap();
    nudge(&view,&mut session,"nudgeSelectionLeft",[-1.0,0.0],Some("step"),Some(1)).unwrap();
    let emit=nudge(&view,&mut session,"nudgeSelectionLeft",[-1.0,0.0],Some("commit"),None).unwrap();
    assert!(emit.artifact_mutations.is_empty());
    assert!(emit.transaction.is_none());
    assert!(emit.effects.is_empty());
    assert!(session.held_nudge.is_none());
    assert_eq!(session.interaction.points,selected);
}

#[test]
fn a_refused_held_commit_drops_its_local_preview_and_a_new_press_starts_fresh() {
    let fixture:serde_json::Value=serde_json::from_str(include_str!("../🧫️fixtures/⏸️hold.json")).unwrap();
    let history=semio_plugin::HistoryView::empty();
    for case in fixture["failure_cases"].as_array().unwrap() {
        let before=document();let mut changed=before.clone();
        let mut session=DrawingSession::default();session.interaction.ids=vec!["parent".into()];session.active_utility_id="selectDirect".into();
        let delta=[case["step"][0].as_f64().unwrap(),case["step"][1].as_f64().unwrap()];let verb=case["verb"].as_str().unwrap();
        let view=ArtifactView::with_operation(&before,&history,semio_s_artifact_draw_drawing_editor::identity_test::operation());
        nudge(&view,&mut session,verb,delta,Some("step"),Some(case["times"].as_u64().unwrap() as u32)).unwrap();
        assert!(session.held_nudge.is_some());
        let base=semio_s_artifact_draw_drawing_model::layer_base_mut(&mut changed.layers[0]);
        if case["locked"]==true {base.locked=true;}if case["visible"]==false {base.visible=false;}
        let saved=changed.clone();let rejected=ArtifactView::with_operation(&changed,&history,semio_s_artifact_draw_drawing_editor::identity_test::operation());
        assert!(nudge(&rejected,&mut session,verb,delta,Some("commit"),None).is_err(),"{}",case["name"]);
        assert!(session.held_nudge.is_none());assert_eq!(changed,saved);
        nudge(&view,&mut session,verb,delta,Some("step"),Some(1)).unwrap();
        let expected:[f64;2]=serde_json::from_value(case["freshTotal"].clone()).unwrap();assert_eq!(session.held_nudge.as_ref().unwrap().total,expected);
    }
}
