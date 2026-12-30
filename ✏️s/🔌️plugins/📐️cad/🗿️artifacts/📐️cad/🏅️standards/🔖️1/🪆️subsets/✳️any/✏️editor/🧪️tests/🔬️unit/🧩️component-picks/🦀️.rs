//! 🧩️ Laws of picking below the object: a face, edge or vertex id stays the selection the world window draws, resolves to
//! its measures, and is the component the pane's mesh draws. See [`super`].

use super::*;
use super::context::*;
#[cfg(test)] use semio_s_artifact_cad_cad_modes as edit;
use semio_s_artifact_cad_cad_interaction::operands::Element;
use semio_s_artifact_cad_cad_interaction::CommitScene;
use semio_s_artifact_cad_cad_play::{CadComposedPane, CadComposedPanes};

fn cuboid() -> CadObject {
    CadObject { id: "box-a".into(), origin: [0.0; 3], extent: Some([2.0, 3.0, 4.0]), ..make_object_for_typology("spatial.shape.primitive.box", 0, CadPaneId::Shape) }
}

fn view(objects: Vec<CadObject>, ids: &[&str]) -> CadPlayView {
    let empty = std::sync::Arc::new(CadComposedPane::default());
    let shape = std::sync::Arc::new(CadComposedPane::of_objects(objects));
    let interaction = CadInteractionSnapshot { ids: ids.iter().map(|id| (*id).to_string()).collect(), ..CadInteractionSnapshot::default() };
    CadPlayView { document: default_document(), panes: CadComposedPanes::from_panes([shape, empty.clone(), empty.clone(), empty]), runtime: Default::default(), children: ChildContentView::EMPTY, interaction, axes: None }
}

/// ⚖️ LAW: the faces, edges and vertices of a 2 by 3 by 4 box measure what a cuboid measures.
#[test]
fn the_components_of_a_box_measure_a_cuboid() {
    let scene = CommitScene::new(vec![cuboid()], None);
    let all = |element: &str| (0..).map_while(|at| scene.component(&format!("box-a.{element}.{at}")).map(|component| (component.element, component.facts()))).collect::<Vec<_>>();
    let faces = all("face");
    assert_eq!(faces.len(), 6);
    assert!((faces.iter().filter_map(|(_, facts)| facts.area).sum::<f64>() - 52.0).abs() < 1e-3);
    let edges = all("edge");
    assert_eq!(edges.len(), 12);
    assert!((edges.iter().filter_map(|(_, facts)| facts.length).sum::<f64>() - 36.0).abs() < 1e-3);
    assert!(edges.iter().all(|(element, facts)| *element == Element::Edge && facts.radius.is_none()), "a straight edge has no radius");
    assert_eq!(all("vertex").len(), 8);
    assert!(scene.component("box-a").is_none(), "an object id names no component");
}

/// ⚖️ LAW: the selection lane keeps the component ids of the pane's objects as they are and drops another pane's.
#[test]
fn a_selected_component_stays_in_the_selection_lane() {
    let view = view(vec![cuboid()], &["box-a.edge.3", "elsewhere.edge.0"]);
    let lane = semio_framework_pack_json::parse(&edit::world_selection_json(&view, CadPaneId::Shape, &view.panes.pane(CadPaneId::Shape).objects, None, CadDislocateOptions::default()), semio_framework_pack_json::JsonMemberPolicy::Reject).expect("selection lane");
    assert_eq!(lane["ids"], semio_framework_pack_json::parse(r#"["box-a.edge.3"]"#, semio_framework_pack_json::JsonMemberPolicy::Reject).expect("ids"));
}

/// ⚖️ LAW: a mesh without persistent labels publishes none, so the window names its components by the positions the
/// component resolver reads.
#[test]
fn an_unlabelled_mesh_publishes_no_component_references() {
    let roster = edit::world_meshes_json(&[cuboid()], None);
    assert!(!roster.contains("\"componentReferences\":{\""), "{roster}");
}
