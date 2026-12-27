//! 🧪️ Keyboard deletion uses original point indices and one atomic mutation group.
#[allow(unused_imports)] use semio_s_artifact_draw_drawing_editor_interaction::points;
#[allow(unused_imports)] use semio_s_artifact_draw_drawing_model::DrawingLayerNode;
#[allow(unused_imports)] use semio_s_artifact_draw_drawing_model::snapshot::DrawingSnapshot;
#[allow(unused_imports)] use semio_s_artifact_draw_drawing_mutations::DrawingMutation;
#[allow(unused_imports)] use semio_plugin::{ArtifactView,ConfigView,Emit,Fault,NoConfig,NoConfigMutation};
#[allow(unused_imports)] use std::collections::{BTreeMap,BTreeSet};
#[allow(unused_imports)] use semio_s_artifact_draw_drawing_editor_commands::delete_selection::*;
#[allow(unused_imports)] use semio_s_artifact_draw_drawing_editor_interaction::drawing_active_utility;
use semio_s_artifact_draw_drawing_geometry::editing::PathPoint;

fn plan(document:&DrawingSnapshot,utility:&str,ids:&[String],point_ids:&[String])->Result<Emit<DrawingMutation,NoConfigMutation>,Fault> {
    semio_s_artifact_draw_drawing_editor_commands::delete_selection::plan(document,utility,ids,point_ids,&semio_s_artifact_draw_drawing_editor_interaction::terminology::DrawingPlayLabels::NATIVE_EN)
}

fn paths()->DrawingSnapshot {
    let layers=["first","second"].iter().map(|id| {
        let mut path=semio_s_artifact_draw_drawing_model::create_drawing_path_layer(semio_s_artifact_draw_drawing_model::identity::DrawingIdentity::admit(((id)).to_string().into()).expect("nonempty authored identity"), id,vec![semio_s_artifact_draw_drawing_model::PathSegment::Move {to:[0.0,0.0]},semio_s_artifact_draw_drawing_model::PathSegment::Line {to:[10.0,0.0]},semio_s_artifact_draw_drawing_model::PathSegment::Line {to:[10.0,10.0]}].into());
        semio_s_artifact_draw_drawing_model::layer_base_mut(&mut path).id=(*id).into();path
    }).collect();
    DrawingSnapshot {id:"delete-selection-test".into(),layers,..Default::default()}
}

fn point(document:&DrawingSnapshot,id:&str,index:usize)->String {
    let DrawingLayerNode::Path(path)=semio_s_artifact_draw_drawing_model::find_drawing_layer(document,id).unwrap() else {unreachable!()};
    points::point_id(id,&points::geometry_id(&path.segments).unwrap(),index,PathPoint::Anchor).unwrap()
}

#[test]
fn multi_path_deletion_preserves_style_and_is_reversible() {
    use protocol::{ColdMutation, Mutation};
    let before=paths();let ids=vec!["first".into(),"second".into()];
    let selected=vec![point(&before,"first",0),point(&before,"first",1),point(&before,"second",1)];
    let emit=plan(&before,"editNodes",&ids,&selected).unwrap();
    assert_eq!(emit.artifact_mutations.len(),2);assert_eq!(emit.effects.len(),2);
    let mut after=before.clone();let mut inverses=Vec::new();
    for mutation in &emit.artifact_mutations {inverses.push(mutation.inverse(&after).expect("valid retained mutation inverse fixture"));semio_s_artifact_draw_drawing_mutations::text::apply_drawing_mutation(&mut after,mutation).unwrap();}
    for (layer,original) in after.layers.iter().zip(&before.layers) {assert_eq!(semio_s_artifact_draw_drawing_model::layer_base(layer),semio_s_artifact_draw_drawing_model::layer_base(original));}
    let DrawingLayerNode::Path(first)=&after.layers[0] else {unreachable!()};
    assert_eq!(first.segments,vec![semio_s_artifact_draw_drawing_model::PathSegment::Move {to:[10.0,10.0]}].into());
    for group in inverses.into_iter().rev() {for mutation in group {semio_s_artifact_draw_drawing_mutations::text::apply_drawing_mutation(&mut after,&mutation).unwrap();}}
    assert_eq!(after,before);
}

#[test]
fn removing_every_anchor_removes_the_empty_path() {
    let before=paths();let selected=(0..3).map(|index|point(&before,"first",index)).collect::<Vec<_>>();
    let emit=plan(&before,"editNodes",&["first".into()],&selected).unwrap();
    assert!(matches!(&emit.artifact_mutations[0],DrawingMutation::DeleteLayer(_)));
}

#[test]
fn deletion_refuses_stale_or_locked_selection_atomically() {
    for invalid in ["stale","locked","hidden","missing"] {
        let mut before=paths();let mut selected=vec![point(&before,"first",1),point(&before,"second",1)];
        match invalid {
            "stale"=>selected[1]=points::point_id("second",&"0".repeat(64),1,PathPoint::Anchor).unwrap(),
            "locked"=>semio_s_artifact_draw_drawing_model::layer_base_mut(&mut before.layers[1]).locked=true,
            "hidden"=>semio_s_artifact_draw_drawing_model::layer_base_mut(&mut before.layers[1]).visible=false,
            _=>{before.layers.pop();},
        }
        let saved=before.clone();assert!(plan(&before,"editNodes",&["first".into(),"second".into()],&selected).is_err());assert_eq!(before,saved);
    }
}

#[test]
fn layer_deletion_normalizes_ancestors_and_respects_tool_context() {
    let mut before=paths();let child=before.layers.remove(0);let mut group=semio_s_artifact_draw_drawing_model::create_drawing_group_layer(semio_s_artifact_draw_drawing_model::identity::DrawingIdentity::admit((("Group")).to_string().into()).expect("nonempty authored identity"), "Group");
    if let DrawingLayerNode::Group(group)=&mut group {group.base.id="group".into();group.children.push(child);}
    before.layers.push(group);
    let ids=vec!["group".into(),"first".into(),"second".into()];
    let emit=plan(&before,"selectDirect",&ids,&[]).unwrap();assert_eq!(emit.artifact_mutations.len(),2);
    let mut after=before.clone();for mutation in emit.artifact_mutations {semio_s_artifact_draw_drawing_mutations::text::apply_drawing_mutation(&mut after,&mutation).unwrap();}assert!(after.layers.is_empty());
    for utility in ["editNodes","pen","shapeRect"] {assert!(plan(&before,utility,&ids,&[]).unwrap().artifact_mutations.is_empty());}
}

/// ⌫️ One flat `deleteSelection` verb follows the armed utility, as the keyboard and the command panel always did: node editing deletes the selected points, the select family deletes the selected layers, the drawing utilities delete nothing.
#[test]
fn delete_follows_the_armed_utility() {
    let before=paths();let ids:Vec<String>=vec!["first".into(),"second".into()];let selected=vec![point(&before,"first",1)];
    let nodes=plan(&before,"editNodes",&ids,&selected).unwrap();
    assert!(!nodes.artifact_mutations.is_empty()&&nodes.artifact_mutations.iter().all(|mutation|!matches!(mutation,DrawingMutation::DeleteLayer(_))),"editNodes deletes the selected anchor and keeps its path");
    for utility in ["selectDirect","selectMarquee","selectLasso","transformMove"] {
        let layers=plan(&before,utility,&ids,&selected).unwrap();
        assert_eq!(layers.artifact_mutations.len(),2,"{utility} deletes both selected layers");
        assert!(layers.artifact_mutations.iter().all(|mutation|matches!(mutation,DrawingMutation::DeleteLayer(_))));
    }
    for utility in ["pen","shapeRect","shapeEllipse","shapeLine","shapePolygon","trace"] {
        assert!(plan(&before,utility,&ids,&selected).unwrap().artifact_mutations.is_empty(),"{utility} deletes nothing, as before");
    }
}

/// 🪟️ Two canvas windows with different armed utilities: the command reads the utility of the window the call addresses (the view's `window_id`, else its focused window), so the same selection deletes points through one window's view and layers through the other's.
#[test]
fn two_windows_with_different_armed_utilities_delete_different_things() {
    use semio_plugin::ViewModel;
    let view=|addressed:&str|ViewModel {
        window_id:Some(addressed.into()),focused_window_id:Some(addressed.into()),
        active_utility_by_window_id:[("nodes".to_string(),Some("editNodes".to_string())),("select".to_string(),Some("selectDirect".to_string()))].into(),
        ..ViewModel::new(semio_ui_locale::Locale::En,semio_ui_locale::Terminology::Native)
    };
    let (nodes_view,select_view)=(view("nodes"),view("select"));
    assert_eq!(drawing_active_utility(&nodes_view),"editNodes");
    assert_eq!(drawing_active_utility(&select_view),"selectDirect");
    let focused_only=ViewModel {window_id:None,focused_window_id:Some("nodes".into()),..view("select")};
    assert_eq!(drawing_active_utility(&focused_only),"editNodes","a call without an addressed window follows the focused window");
    let before=paths();let ids:Vec<String>=vec!["first".into(),"second".into()];let selected=vec![point(&before,"first",1)];
    let through_nodes=plan(&before,drawing_active_utility(&nodes_view),&ids,&selected).unwrap();
    let through_select=plan(&before,drawing_active_utility(&select_view),&ids,&selected).unwrap();
    assert!(through_nodes.artifact_mutations.iter().all(|mutation|!matches!(mutation,DrawingMutation::DeleteLayer(_))));
    assert_eq!(through_select.artifact_mutations.len(),2);
    assert!(through_select.artifact_mutations.iter().all(|mutation|matches!(mutation,DrawingMutation::DeleteLayer(_))));
    for owned in [nodes_view,select_view,focused_only] {semio_s_artifact_draw_drawing_scene::preparation::testkit::scene_wallet().close_owned(owned);}
}
