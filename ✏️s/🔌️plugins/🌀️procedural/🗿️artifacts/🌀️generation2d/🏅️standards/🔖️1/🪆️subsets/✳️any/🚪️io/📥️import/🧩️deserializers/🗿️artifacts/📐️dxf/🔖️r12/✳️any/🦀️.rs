//! 🪄️ generation2d ← dxf — parsed by stdio dxf, placed on a page by `s.stdio.semio/v1/drawing`'s import leaf.

use semio_framework_diagnostic::notice::Noticed;
use semio_s_artifact_stdio_semio_drawing::schema::geometry::DrawingAxis;
use semio_s_artifact_stdio_semio_drawing::schema::snapshot::DrawNode;
use semio_s_artifact_stdio_semio_drawing::schema::snapshot::SemioDrawingSnapshot;

/// 🧊️ The drawing of the file and what it cannot carry.
pub fn decode_bytes(bytes: &[u8]) -> Result<Noticed<SemioDrawingSnapshot>, String> {
    let document = semio_s_artifact_stdio_dxf::standards::v_r12::subsets::any::io::text::snapshot::parse_dxf_document(&String::from_utf8_lossy(bytes))?;
    let drawing = semio_s_artifact_stdio_semio_drawing_import::deserializers::artifacts::dxf::v_r12::any::drawing_from_dxf(&document, DrawingAxis::Page);
    let drawn: usize = drawing.layers.iter().map(|layer| count(&layer.root) - 1).sum();
    let mut notices = Vec::new();
    if drawn < document.entities.len() {
        crate::import::drawing::note(&mut notices, "dxf-entities-left-out", "Block references and unsupported DXF entities are left out.", "Blockreferenzen und nicht unterstützte DXF-Elemente werden weggelassen.");
    }
    Ok(Noticed { value: drawing, notices })
}

fn count(node: &DrawNode) -> usize {
    match node {
        DrawNode::Group { children, .. } => 1 + children.iter().map(count).sum::<usize>(),
        _ => 1,
    }
}
