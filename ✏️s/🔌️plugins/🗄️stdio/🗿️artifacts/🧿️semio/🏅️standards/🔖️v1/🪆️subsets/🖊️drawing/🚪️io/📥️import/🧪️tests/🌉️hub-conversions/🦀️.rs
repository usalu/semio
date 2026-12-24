use crate::deserializers::artifacts::semio::v1::{document::document_to_drawing, graph::graph_to_drawing, presentation::presentation_to_drawing};
use semio_s_artifact_stdio_semio_base::schema::geometry::SemioPoint2;
use semio_s_artifact_stdio_semio_document::schema::snapshot::{DocBlock, DocRun, SemioDocumentSnapshot};
use semio_s_artifact_stdio_semio_drawing::schema::snapshot::{DrawNode, SemioDrawingSnapshot};
use semio_s_artifact_stdio_semio_graph_snapshot::schema::snapshot::{GraphEdgeId, GraphNodeId, SemioGraphEdge, SemioGraphNode, SemioGraphSnapshot};
use semio_s_artifact_stdio_semio_presentation::schema::snapshot::{SemioPresentationSnapshot, Slide, SlideFrame, SlideShape};

fn words(drawing: &SemioDrawingSnapshot, layer: usize) -> Vec<(String, f64, f64)> {
    fn walk(node: &DrawNode, out: &mut Vec<(String, f64, f64)>) {
        match node {
            DrawNode::Text { value, at, .. } => out.push((value.clone(), at.x, at.y)),
            DrawNode::Group { children, .. } => children.iter().for_each(|child| walk(child, out)),
            _ => {}
        }
    }
    let mut out = Vec::new();
    walk(&drawing.layers[layer].root, &mut out);
    out
}

fn paragraph(text: &str) -> DocBlock {
    DocBlock::Paragraph { style_id: None, runs: vec![DocRun { text: text.into(), style: Default::default() }] }
}

#[test]
fn a_page_break_starts_the_next_page_and_long_text_wraps() {
    let document = SemioDocumentSnapshot { schema: "stdio.semio.document".into(), styles: Vec::new(), images: Vec::new(), blocks: vec![paragraph(&"word ".repeat(60)), DocBlock::PageBreak, paragraph("second")] };
    let drawing = document_to_drawing(&document).value;
    assert_eq!(drawing.layers.len(), 2);
    assert_eq!((drawing.canvas.width, drawing.canvas.height), (595.0, 1684.0));
    assert!(words(&drawing, 0).len() > 1);
    assert_eq!(words(&drawing, 1)[0].0, "second");
}

#[test]
fn every_slide_is_one_page_and_emu_become_points() {
    let shape = SlideShape::TextBox { frame: SlideFrame { origin: SemioPoint2 { x: 127_000.0, y: 254_000.0 }, width: 9_144_000.0, height: 1_270_000.0 }, blocks: vec![paragraph("title")] };
    let slide = |id: &str| Slide { id: id.into(), layout_id: None, shapes: vec![shape.clone()], notes: Vec::new() };
    let presentation = SemioPresentationSnapshot { schema: "stdio.semio.presentation".into(), masters: Vec::new(), layouts: Vec::new(), slides: vec![slide("a"), slide("b")] };
    let drawing = presentation_to_drawing(&presentation).value;
    assert_eq!(drawing.layers.len(), 2);
    assert_eq!(words(&drawing, 0), vec![("title".to_string(), 10.0, 38.0)]);
}

#[test]
fn an_unplaced_graph_is_laid_out_in_columns_the_same_way_every_time() {
    let node = |id: &str| SemioGraphNode { id: GraphNodeId { value: id.into() }, kind: String::new(), label: String::new(), position: Default::default(), width: 0.0, height: 0.0, ports: Vec::new(), properties: Vec::new() };
    let edge = |from: &str, to: &str| SemioGraphEdge { id: GraphEdgeId { value: format!("{from}{to}") }, source: GraphNodeId { value: from.into() }, target: GraphNodeId { value: to.into() }, kind: String::new(), label: String::new(), source_port: None, target_port: None, properties: Vec::new() };
    let graph = SemioGraphSnapshot { schema: "stdio.semio.graph".into(), nodes: vec![node("a"), node("b"), node("c")], edges: vec![edge("a", "b"), edge("b", "c"), edge("c", "a")] };
    let first = graph_to_drawing(&graph);
    assert_eq!(first.value, graph_to_drawing(&graph).value);
    assert!(first.notices.iter().any(|notice| notice.code.as_str() == "convert.layoutComputed"));
    let labels = words(&first.value, 0);
    assert!(labels[0].1 < labels[1].1 && labels[1].1 < labels[2].1, "{labels:?}");
}
