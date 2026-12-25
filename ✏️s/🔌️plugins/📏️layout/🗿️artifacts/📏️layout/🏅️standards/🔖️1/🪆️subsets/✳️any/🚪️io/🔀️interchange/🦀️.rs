//! 🔀️ Layout interchange owns semantic mapping; canonical stdio codecs own file syntax.
use semio_s_artifact_layout_layout_model::{snapshot::LayoutSnapshot, Frame, GridSettings, Layer, LayoutBounds, LayoutRect, Page, PageColumns, PageMargins, Spread, TextStory, LAYOUT_DOCUMENT_SCHEMA};
#[path = "📕️pdf/🦀️.rs"] pub(crate) mod pdf;
pub use pdf::PDF_LAYOUT_TEXT_TAG;
#[path = "📐️step/🦀️.rs"] pub(crate) mod step;
#[path = "📦️idml/🦀️.rs"] pub(crate) mod idml;
#[path = "🗜️package/🦀️.rs"] mod package;

/// 📦️ Cold syntax analysis retains every drawing source beside an unpublished parent draft.
#[derive(Debug,PartialEq)]
pub struct PendingDrawingSource{pub source:semio_s_artifact_layout_layout_model::LayoutDrawingBirthSource,pub scene:semio_framework_io_ports::VectorScene}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum LayoutExternalDrawingFormat{Svg,Dxf,Dwg}
#[derive(Debug,PartialEq)]
pub enum LayoutImportSourcePlan{Document{document:LayoutSnapshot,drawing_sources:Vec<PendingDrawingSource>},External{format:LayoutExternalDrawingFormat,source:Vec<u8>,name:String}}


/// 📥️ The largest file an import reads.
pub const MAX_INTERCHANGE_BYTES: usize = 8 << 20;
/// 📚️ The content a document may carry through interchange: story text, previews and card content together.
pub const MAX_INTERCHANGE_CONTENT_BYTES: usize = 1 << 30;
/// 📤️ The largest file an export writes.
pub const MAX_INTERCHANGE_OUTPUT_BYTES: usize = 256 << 20;
pub const MAX_INTERCHANGE_PAGES: usize = 512;
pub const MAX_INTERCHANGE_ITEMS: usize = 524_288;
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InterchangeDiagnostic { pub code: String, pub message: String, pub subject: Option<String> }
#[derive(Clone, Debug, PartialEq)]
pub struct InterchangeResult<T> { pub value: T, pub fidelity: &'static str, pub diagnostics: Vec<InterchangeDiagnostic> }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct InterchangeProgress { pub completed: usize, pub total: usize }
pub type InterchangeControl<'a> = dyn FnMut(InterchangeProgress) -> bool + 'a;
fn checkpoint(control: &mut InterchangeControl<'_>, completed: usize, total: usize) -> Result<(), String> {
    if control(InterchangeProgress { completed, total }) { Ok(()) } else { Err("layout.interchange.cancelled".into()) }
}
pub(crate) fn diagnostic(code: &str, message: &str) -> InterchangeDiagnostic { InterchangeDiagnostic { code: code.into(), message: message.into(), subject: None } }
/// ⚠️ What an export could not carry: a stable code and the link or frame it concerns, worded by whoever shows it.
pub(crate) fn loss(code: &str, subject: Option<&str>) -> InterchangeDiagnostic { InterchangeDiagnostic { code: code.into(), message: String::new(), subject: subject.map(str::to_string) } }
fn check_dimensions(width: f64, height: f64) -> Result<(), String> {
    if width.is_finite() && height.is_finite() && width > 0.0 && height > 0.0 && width <= 1e7 && height <= 1e7 { Ok(()) } else { Err("layout.interchange.page-dimensions".into()) }
}
fn document(name: &str) -> LayoutSnapshot {
    LayoutSnapshot { schema: LAYOUT_DOCUMENT_SCHEMA.into(), name: name.into(), grid: GridSettings { baseline_grid: 12.0, baseline_offset: 0.0, snap_to_baseline: false }, paragraph_styles: Vec::new(), character_styles: Vec::new(), stories: Vec::new(), links: Vec::new(), parent_pages: Vec::new(), spreads: Vec::new(), pages: Vec::new(), print_target: None, data_fields: None, background_drawing: None, referenced_model: None }
}
fn page(id: String, width: f64, height: f64) -> Page {
    let layer_id = format!("layer-{id}");
    Page { groups: Vec::new(), background_drawing:None,name: id.clone(), id, spread_id: "spread-1".into(), parent_page_id: None, width, height, margins: PageMargins { top: 0.0, right: 0.0, bottom: 0.0, left: 0.0 }, columns: PageColumns { count: 1, gutter: 0.0 }, guides: Vec::new(), layer_ids: vec![layer_id.clone()], layers: vec![Layer { id: layer_id, name: "Content".into(), visible: true, locked: false, object_ids: Vec::new() }], frames: Vec::new(), overrides: Vec::new() }
}
fn finish_document(doc: &mut LayoutSnapshot) {
    doc.spreads = vec![Spread { id: "spread-1".into(), name: "Spread 1".into(), page_ids: doc.pages.iter().map(|page| page.id.clone()).collect() }];
}
fn text_frame(doc: &mut LayoutSnapshot, page: &mut Page, content: String) {
    if content.is_empty() { return; }
    let story_id = format!("story-{}", page.id);
    let frame_id = format!("text-{}", page.id);
    doc.stories.push(TextStory { id: story_id.clone(), content, style_runs: Vec::new() });
    page.layers[0].object_ids.push(frame_id.clone());
    page.frames.push(Frame::Text { id: frame_id, layer_id: page.layer_ids[0].clone(), bounds: LayoutBounds { x: 0.0, y: 0.0, width: page.width, height: page.height, rotation: 0.0 }, story_id, thread_next: None, columns: 1, inset: LayoutRect { x: 0.0, y: 0.0, width: 0.0, height: 0.0 }, wrap_mode: "none".into(), locked: None, visible: None, vertical_align: None });
}
fn admit_document(doc: &LayoutSnapshot) -> Result<(), String> {
    if doc.pages.len() > MAX_INTERCHANGE_PAGES || doc.pages.iter().map(|page| page.frames.len()).sum::<usize>() > MAX_INTERCHANGE_ITEMS { return Err("layout.interchange.item-limit".into()); }
    let bytes=doc.stories.iter().map(|story|story.content.len()).chain(doc.links.iter().map(|link|link.proxy_data_url.as_ref().map_or(0,String::len))).try_fold(0usize,|total,length|total.checked_add(length)).ok_or("layout.interchange.byte-limit")?;
    if bytes>MAX_INTERCHANGE_CONTENT_BYTES{return Err("layout.interchange.byte-limit".into());}
    for page in &doc.pages { check_dimensions(page.width, page.height)?; }
    Ok(())
}
pub fn import_document(format: &str, bytes: &[u8], name: &str, control: &mut InterchangeControl<'_>) -> Result<InterchangeResult<LayoutImportSourcePlan>, String> {
    if bytes.len() > MAX_INTERCHANGE_BYTES { return Err("layout.interchange.byte-limit".into()); }
    checkpoint(control, 0, bytes.len())?;
    if matches!(format,"svg"|"dxf"|"dwg"){use crate::import::deserializers::artifacts as leaves;let value=match format{"svg"=>leaves::svg::v1_1::any::analyze_source(bytes,name,control),"dxf"=>leaves::dxf::v_r12::any::analyze_source(bytes,name,control),_=>leaves::dwg::v_ac1024::any::analyze_source(bytes,name,control)}?;checkpoint(control,bytes.len(),bytes.len())?;return Ok(InterchangeResult{value,fidelity:"external-source-plan",diagnostics:vec![diagnostic("layout.import.preparation-required","Original external drawing source requires genuine target identity and retained parser/mapping preparation before publication.")]})}
    let mut drawing_sources=Vec::new();
    use crate::import::deserializers::artifacts as leaves;
    let result = match format {
        "pdf" => leaves::pdf::v1_7::any::import(bytes, name, control,&mut drawing_sources),
        "step" | "stp" => leaves::step::v_ap214::any::import(bytes, name, control,&mut drawing_sources),
        "idml" => leaves::idml::v8_0::any::import(bytes, name, control),
        "json" => leaves::json::v_rfc8259::any::import(bytes),
        "zip" => package::import(bytes, control),
        _ => Err(format!("layout.interchange.unknown-format:{format}")),
    }?;
    admit_document(&result.value)?;
    checkpoint(control, bytes.len(), bytes.len())?;
    Ok(InterchangeResult{value:LayoutImportSourcePlan::Document{document:result.value,drawing_sources},fidelity:result.fidelity,diagnostics:result.diagnostics})
}
/// 🖍️ A page drawing written in `format`; the writer's own adjustments follow the trace warning.
pub(crate) fn projection(doc: &LayoutSnapshot, format: &str) -> Result<InterchangeResult<Vec<u8>>, String> {
    let written = crate::layout_snapshot_to_format_reporting(doc, format, &Default::default())?;
    let mut diagnostics = vec![loss("layout.export.trace", None)];
    diagnostics.extend(written.notices.into_iter().map(|notice| InterchangeDiagnostic { code: notice.code.as_str().into(), message: notice.text.en, subject: None }));
    Ok(InterchangeResult { value: written.value, fidelity: "projection", diagnostics })
}
/// ⚠️ Everything an export of `doc` to `format` shows differently or leaves out, one entry per link or card frame.
pub fn export_losses(doc: &LayoutSnapshot, format: &str) -> Vec<InterchangeDiagnostic> {
    use semio_s_artifact_layout_layout_model::snapshot::page_projection::{linked_picture, placeholder_links};
    let mut losses = crate::card_scene::card_diagnostics(doc, format);
    if matches!(format, "svg" | "png" | "dxf" | "dwg" | "step" | "stp") {
        losses.extend(placeholder_links(doc).iter().map(|link| loss("layout.export.image-placeholder", Some(link))));
    }
    if matches!(format, "svg" | "png" | "dxf" | "dwg") {
        losses.extend(doc.pages.iter().filter(|page| page.layers.len() > 1).map(|page| loss("layout.export.layers-flattened", Some(&page.id))));
    }
    if format == "idml" {
        losses.extend(doc.pages.iter().filter(|page| page.groups.iter().any(|group| !idml::expressible(page, &group.id))).map(|page| loss("layout.export.groups-labelled", Some(&page.id))));
    }
    if matches!(format, "dxf" | "dwg" | "step" | "stp") {
        let shown = |id: &str| doc.parent_pages.iter().flat_map(|parent| &parent.frames).chain(doc.pages.iter().flat_map(|page| &page.frames)).any(|frame| matches!(frame, semio_s_artifact_layout_layout_model::Frame::Image { link_id, .. } if link_id == id));
        losses.extend(doc.links.iter().filter(|link| linked_picture(Some(link)).is_some() && shown(&link.id)).map(|link| loss("layout.export.image-dropped", Some(&link.id))));
    }
    losses
}
pub fn export_document(format: &str, doc: &LayoutSnapshot, control: &mut InterchangeControl<'_>) -> Result<InterchangeResult<Vec<u8>>, String> {
    admit_document(doc)?;
    checkpoint(control, 0, doc.pages.len())?;
    use crate::export::serializers::artifacts as leaves;
    let mut result = match format {
        "pdf" => leaves::pdf::v1_7::any::export(doc, control),
        "step" | "stp" => leaves::step::v_ap214::any::export(doc, control),
        "idml" => leaves::idml::v8_0::any::export(doc, control),
        "json" => leaves::json::v_rfc8259::any::export(doc),
        "svg" => leaves::svg::v1_1::any::export(doc),
        "png" => leaves::png::v1_2::any::export(doc),
        "dxf" => leaves::dxf::v_r12::any::export(doc),
        "dwg" => leaves::dwg::v_ac1024::any::export(doc),
        _ => Err(format!("layout.interchange.unknown-format:{format}")),
    }?;
    result.diagnostics.extend(export_losses(doc, format));
    if result.value.len() > MAX_INTERCHANGE_OUTPUT_BYTES { return Err("layout.interchange.byte-limit".into()); }
    checkpoint(control, doc.pages.len(), doc.pages.len())?;
    Ok(result)
}
#[path = "🧵️export/🦀️.rs"]
mod export_session;
pub use export_session::{InterchangeExportAdvance,InterchangeExportSession};

#[path="🪆️drawing/🦀️.rs"]
mod drawing;
pub use drawing::{lift_vector_scene,DrawingBirthPreparation};

#[path="🗣️sentences/🦀️.rs"]
pub mod sentences;

#[path="📥️publish/🦀️.rs"]
mod publish;
pub use publish::{import_for_publication,ImportedDocument,ImportedDrawing};

