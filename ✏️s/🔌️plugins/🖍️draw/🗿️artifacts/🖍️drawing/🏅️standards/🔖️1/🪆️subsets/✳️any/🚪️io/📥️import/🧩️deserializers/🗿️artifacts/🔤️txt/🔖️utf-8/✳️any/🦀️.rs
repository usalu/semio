//! 🚪️ Drawing from plain text: every non-empty line becomes one editable text layer, in reading order.
use crate::lift::{lift, Imported, Losses};
use semio_s_artifact_draw_drawing_model::snapshot::DrawingSnapshot;
use semio_os_kernel::io::io_mechanism::Deserializer;
use {semio_framework_artifact_reference::Dialect,semio_framework::io_schema::IoFidelity,semio_framework::io_schema::IoOutcome,semio_framework::io_schema::IoPayload,semio_framework::io_schema::IoResult};
use {semio_framework_artifact_reference::StandardId,semio_framework_artifact_reference::SubsetId};
use semio_s_artifact_stdio_semio_base::schema::geometry::{SemioPoint2, SemioTransform};
use semio_s_artifact_stdio_semio_drawing::schema::snapshot::{DrawCanvas, DrawLayer, DrawNode, SemioDrawingSnapshot, STDIO_SEMIODRAWING_DOCUMENT_SCHEMA};

pub const TXT_DIALECT: Dialect = Dialect { artifact_kind: "s.stdio.txt", standard: StandardId("utf-8"), subset: SubsetId::ANY };

const SIZE: f64 = 16.0;
const LINE: f64 = 20.0;

/// 📥️ The drawing of the lines of `text`, with the identity `id`.
pub fn drawing_from_text(text: &str, id: &str) -> Imported {
    let text = text.strip_prefix('\u{feff}').unwrap_or(text);
    let children: Vec<DrawNode> = text.lines().enumerate().filter(|(_, line)| !line.is_empty()).map(|(index, line)| DrawNode::Text { value: line.into(), at: SemioPoint2 { x: SIZE, y: LINE * (index + 1) as f64 }, style: None, metadata: None }).collect();
    let widest = text.lines().map(|line| line.chars().count()).max().unwrap_or(0);
    let canvas = DrawCanvas { width: (widest as f64 * SIZE * 0.6 + 2.0 * SIZE).max(1024.0), height: (text.lines().count() as f64 * LINE + 2.0 * SIZE).max(1024.0), background: None };
    let layers = vec![DrawLayer { id: "text".into(), name: "text".into(), visible: true, root: DrawNode::Group { transform: SemioTransform::identity(), children } }];
    lift(&SemioDrawingSnapshot { schema: STDIO_SEMIODRAWING_DOCUMENT_SCHEMA.into(), canvas, styles: Vec::new(), layers }, id, Losses::default())
}

pub struct TxtIntoDraw;

impl Deserializer<DrawingSnapshot> for TxtIntoDraw {
    const FROM: Dialect = TXT_DIALECT;
    const FIDELITY: IoFidelity = IoFidelity::Semantic;
    async fn deserialize(payload: &IoPayload, control: &mut semio_os_kernel::io::io_mechanism::IoRunControl<'_, '_>) -> IoResult<DrawingSnapshot> {
        let bytes: &[u8] = match payload { IoPayload::Text(text) => text.as_bytes(), IoPayload::Binary(bytes) => bytes };
        let text = std::str::from_utf8(bytes).map_err(|error| crate::refused(error.to_string()))?;
        let id = crate::identity(bytes, control)?;
        let imported = drawing_from_text(text, &id);
        Ok(IoOutcome { diagnostics: imported.losses.diagnostics(), value: imported.snapshot })
    }
}
