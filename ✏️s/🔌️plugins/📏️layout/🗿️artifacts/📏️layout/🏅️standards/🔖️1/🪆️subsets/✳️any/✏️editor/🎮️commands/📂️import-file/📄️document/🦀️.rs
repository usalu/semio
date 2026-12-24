//! 📄️ Opens a document file as one edit: whole documents replace the open one, page formats append pages and drawing formats become vector cards.

use crate::config::{LayoutConfig, LayoutConfigMutation};
use crate::faults::{IMPORT_CANCELLED, IMPORT_REFUSED, IMPORT_TOO_LARGE};
use crate::{canvas_drop, cards};
use pack::snapshot::ArtifactPack;
use semio_framework_artifact_reference::{ArtifactDialect, ArtifactRef};
use semio_os_kernel::os_store::artifact_child::ArtifactChild;
use semio_plugin::app::{ChildEmitGenesis, ChildEmitPreparation};
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault};
use semio_s_artifact_draw_drawing_model::snapshot::DrawingSnapshot;
use semio_s_artifact_draw_drawing_mutations::DrawingMutation;
use semio_s_artifact_layout_layout_io::interchange::{import_document, lift_vector_scene, InterchangeProgress, LayoutImportSourcePlan, PendingDrawingSource};
use semio_s_artifact_layout_layout_model::snapshot::LayoutSnapshot;
use semio_s_artifact_layout_layout_model::{Frame, LayoutDrawingBirthSource, LayoutDrawingMember};
use semio_s_artifact_layout_layout_mutations::LayoutMutation;
use semio_s_artifact_layout_layout_mutations_content::{create_character_style::CreateCharacterStyle, create_link::CreateLink, create_page::CreatePage, create_paragraph_style::CreateParagraphStyle, create_story::CreateStory, replace_document::ReplaceDocument, set_page_background_drawing::SetPageBackgroundDrawing, update_character_style::UpdateCharacterStyle};
use semio_s_artifact_stdio_semio_drawing::io::SemioDrawingFormat;

/// 🧭️ What opening a format does to the open document.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DocumentRoute {
    Replace(&'static str),
    Append(&'static str),
    Drawing(&'static str, SemioDrawingFormat),
}

/// 🗂️ One document format the import command reads.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DocumentFormat {
    pub extension: &'static str,
    pub mime: &'static str,
    pub route: DocumentRoute,
}

/// 🗂️ Every document format, in the order the picker offers them.
pub const DOCUMENT_FORMATS: &[DocumentFormat] = &[
    DocumentFormat { extension: "json", mime: "application/json", route: DocumentRoute::Replace("json") },
    DocumentFormat { extension: "idml", mime: "application/vnd.adobe.indesign-idml-package", route: DocumentRoute::Replace("idml") },
    DocumentFormat { extension: "zip", mime: "application/zip", route: DocumentRoute::Replace("zip") },
    DocumentFormat { extension: "pdf", mime: "application/pdf", route: DocumentRoute::Append("pdf") },
    DocumentFormat { extension: "step", mime: "model/step", route: DocumentRoute::Append("step") },
    DocumentFormat { extension: "stp", mime: "model/step", route: DocumentRoute::Append("step") },
    DocumentFormat { extension: "dxf", mime: "image/vnd.dxf", route: DocumentRoute::Drawing("dxf", SemioDrawingFormat::Dxf) },
    DocumentFormat { extension: "dwg", mime: "image/vnd.dwg", route: DocumentRoute::Drawing("dwg", SemioDrawingFormat::Dwg) },
];

/// 🔎️ The document format of a file, by its extension, or else by a media type no card reads.
pub fn format_of(name: &str, mime: &str) -> Option<&'static DocumentFormat> {
    let extension = name.rsplit_once('.').map(|(_, extension)| extension.to_ascii_lowercase());
    DOCUMENT_FORMATS
        .iter()
        .find(|format| Some(format.extension) == extension.as_deref())
        .or_else(|| DOCUMENT_FORMATS.iter().find(|format| format.mime == mime && cards::for_media(mime, name).is_none()))
}

/// 📬️ The edit of an opened file and the codes of what it changed or left out.
pub struct Opened {
    pub emit: Emit<LayoutMutation, LayoutConfigMutation>,
    pub diagnostics: Vec<String>,
}

fn refused(cause: impl std::fmt::Display) -> Fault {
    let cause = cause.to_string();
    let notice = if cause.ends_with(".cancelled") {
        IMPORT_CANCELLED
    } else if cause.ends_with("-limit") {
        IMPORT_TOO_LARGE
    } else {
        IMPORT_REFUSED
    };
    notice.fault()
}

/// 📂️ Reads `data_url` as `format`; `proceed` is asked at every checkpoint and cancels with `false`.
pub fn open(format: &DocumentFormat, name: &str, data_url: &str, at: Option<(f64, f64)>, doc: &ArtifactView<'_, LayoutSnapshot>, cfg: &ConfigView<'_, LayoutConfig>, proceed: &dyn Fn() -> bool) -> Result<Opened, Fault> {
    let (_, body) = data_url.split_once(";base64,").ok_or_else(|| IMPORT_REFUSED.fault())?;
    let bytes = semio_framework_io_base64::base64_standard_decode(body).map_err(|_| IMPORT_REFUSED.fault())?;
    let stem = name.rsplit_once('.').map_or(name, |(stem, _)| stem);
    let (key, drawing) = match format.route {
        DocumentRoute::Replace(key) | DocumentRoute::Append(key) => (key, None),
        DocumentRoute::Drawing(key, decoder) => (key, Some(decoder)),
    };
    let imported = import_document(key, &bytes, stem, &mut |_: InterchangeProgress| proceed()).map_err(refused)?;
    let mut diagnostics: Vec<String> = imported.diagnostics.into_iter().map(|diagnostic| diagnostic.code).collect();
    match (imported.value, drawing) {
        (LayoutImportSourcePlan::External { source, .. }, Some(decoder)) => {
            let (emit, adjusted) = place_drawing(decoder, &source, name, at, doc, cfg)?;
            diagnostics = vec!["layout.import.drawing-as-picture".into()];
            if adjusted {
                diagnostics.push("layout.import.drawing-adjusted".into());
            }
            Ok(Opened { emit, diagnostics })
        }
        (LayoutImportSourcePlan::Document { document, drawing_sources }, None) => {
            let emit = match format.route {
                DocumentRoute::Replace(_) => replace(document)?,
                _ => append(document, drawing_sources, stem, doc, proceed)?,
            };
            Ok(Opened { emit, diagnostics })
        }
        _ => Err(IMPORT_REFUSED.fault()),
    }
}

fn replace(document: LayoutSnapshot) -> Result<Emit<LayoutMutation, LayoutConfigMutation>, Fault> {
    semio_s_artifact_layout_layout_model::validation::validate_document(&document).map_err(refused)?;
    Ok(Emit::mutations(vec![LayoutMutation::ReplaceDocument(ReplaceDocument { document })]))
}

fn place_drawing(decoder: SemioDrawingFormat, source: &[u8], name: &str, at: Option<(f64, f64)>, doc: &ArtifactView<'_, LayoutSnapshot>, cfg: &ConfigView<'_, LayoutConfig>) -> Result<(Emit<LayoutMutation, LayoutConfigMutation>, bool), Fault> {
    let decoded = semio_s_artifact_stdio_semio_drawing_import::decode_drawing(source, decoder).map_err(refused)?;
    let svg = semio_s_artifact_stdio_semio_drawing_export::encode_drawing(&decoded.value, SemioDrawingFormat::Svg).map_err(refused)?;
    if svg.len() > crate::import_file::MAX_FILE_BYTES as usize {
        return Err(IMPORT_TOO_LARGE.fault());
    }
    let data_url = format!("data:image/svg+xml;base64,{}", semio_framework_io_base64::base64_standard_encode(svg));
    Ok((canvas_drop::place_file(name, &data_url, at, doc, cfg)?, !decoded.notices.is_empty()))
}

/// ➕️ Appends the imported pages to the last spread, with their stories, links and styles under new identities.
fn append(imported: LayoutSnapshot, drawings: Vec<PendingDrawingSource>, stem: &str, doc: &ArtifactView<'_, LayoutSnapshot>, proceed: &dyn Fn() -> bool) -> Result<Emit<LayoutMutation, LayoutConfigMutation>, Fault> {
    if imported.pages.is_empty() {
        return Err(IMPORT_REFUSED.fault());
    }
    let operation = doc.operation()?;
    let fresh = |kind: &str, old: &str| operation.entity_id(kind, &format!("import-{kind}-{old}"));
    let spread_id = doc.snapshot.spreads.last().map(|spread| spread.id.clone()).ok_or_else(|| IMPORT_REFUSED.fault())?;
    let mut mutations = Vec::new();
    for mut style in imported.paragraph_styles {
        style.id = fresh("paragraph-style", &style.id)?;
        mutations.push(LayoutMutation::CreateParagraphStyle(CreateParagraphStyle { style, index: None }));
    }
    for style in imported.character_styles {
        let id = fresh("character-style", &style.id)?;
        mutations.push(LayoutMutation::CreateCharacterStyle(CreateCharacterStyle { id: id.clone(), name: style.name.clone(), index: None }));
        mutations.push(LayoutMutation::UpdateCharacterStyle(UpdateCharacterStyle { id, name: style.name, font_family: style.font_family, font_size: style.font_size, font_weight: style.font_weight, italic: style.italic, color: style.color, tracking: style.tracking }));
    }
    for mut story in imported.stories {
        story.id = fresh("story", &story.id)?;
        for run in &mut story.style_runs {
            run.paragraph_style_id = run.paragraph_style_id.as_deref().map(|id| fresh("paragraph-style", id)).transpose()?;
            run.character_style_id = run.character_style_id.as_deref().map(|id| fresh("character-style", id)).transpose()?;
        }
        mutations.push(LayoutMutation::CreateStory(CreateStory { story, index: None }));
    }
    for mut link in imported.links {
        link.id = fresh("link", &link.id)?;
        mutations.push(LayoutMutation::CreateLink(CreateLink { link, index: None }));
    }
    let mut page_ids = std::collections::HashMap::new();
    for (number, mut page) in imported.pages.into_iter().enumerate() {
        if !proceed() {
            return Err(IMPORT_CANCELLED.fault());
        }
        let id = fresh("page", &page.id)?;
        page_ids.insert(std::mem::replace(&mut page.id, id.clone()), id);
        page.name = format!("{stem} {}", number + 1);
        page.spread_id = spread_id.clone();
        for layer_id in &mut page.layer_ids {
            *layer_id = fresh("layer", layer_id)?;
        }
        for layer in &mut page.layers {
            layer.id = fresh("layer", &layer.id)?;
            for object in &mut layer.object_ids {
                *object = fresh("frame", object)?;
            }
        }
        for frame in &mut page.frames {
            match frame {
                Frame::Rect { id, layer_id, .. } => {
                    *id = fresh("frame", id)?;
                    *layer_id = fresh("layer", layer_id)?;
                }
                Frame::Text { id, layer_id, story_id, thread_next, .. } => {
                    *id = fresh("frame", id)?;
                    *layer_id = fresh("layer", layer_id)?;
                    *story_id = fresh("story", story_id)?;
                    *thread_next = thread_next.as_deref().map(|next| fresh("frame", next)).transpose()?;
                }
                Frame::Image { id, layer_id, link_id, .. } => {
                    *id = fresh("frame", id)?;
                    *layer_id = fresh("layer", layer_id)?;
                    *link_id = fresh("link", link_id)?;
                }
                Frame::Card { id, layer_id, link_id, .. } => {
                    *id = fresh("frame", id)?;
                    *layer_id = fresh("layer", layer_id)?;
                    *link_id = link_id.as_deref().map(|link| fresh("link", link)).transpose()?;
                }
            }
        }
        mutations.push(LayoutMutation::CreatePage(CreatePage { page, index: None }));
    }
    let mut births = Vec::new();
    for PendingDrawingSource { source, scene } in drawings {
        let LayoutDrawingBirthSource::Page { page_id } = source else { return Err(IMPORT_REFUSED.fault()) };
        let page_id = page_ids.get(&page_id).cloned().ok_or_else(|| IMPORT_REFUSED.fault())?;
        let child_id = fresh("drawing", &page_id)?;
        let drawing: DrawingSnapshot = lift_vector_scene(scene, child_id.clone(), &mut |_| proceed()).map_err(refused)?;
        let target = ArtifactRef { artifact_id: child_id.clone(), dialect: ArtifactDialect { artifact_kind: "s.draw.drawing".into(), standard: "1".into(), subset: "*".into() } };
        let genesis = ChildEmitGenesis { reference: target.clone(), initial_pack: drawing.encode_pack() };
        let member = LayoutDrawingMember { handle: ArtifactChild::new(child_id.clone(), target) };
        mutations.push(LayoutMutation::SetPageBackgroundDrawing(SetPageBackgroundDrawing { page_id, drawing: Some(member) }));
        births.push(ChildEmitPreparation::with_genesis::<DrawingSnapshot, DrawingMutation>("pages", child_id, genesis, Vec::new()));
    }
    let mut emit = Emit::mutations(mutations);
    emit.child_preparations.extend(births);
    Ok(emit)
}
