//! 🛤️ Layout's rows of the typed conversion graph: the hub dialects it exchanges with and the file formats that keep more
//! than the route through a hub. Layout pages are y-down in points; every edge keeps that convention.
//!
//! @see https://www.w3.org/TR/SVG11/coords.html
use std::borrow::Cow;
use std::sync::OnceLock;

use semio_framework_artifact_reference::{Dialect, StandardId, SubsetId};
use semio_framework_diagnostic::{Diagnostic, FaultCode, FaultScope, Severity, TextSpan};
use semio_framework_value::{ValueError, ValueRefusalKind};
use semio_os_kernel::io::io_mechanism::{deserializer_entry, serializer_entry, ArchiveChildren, Deserializer, IoEntry, IoRunControl, Serializer};
use semio_framework::io_schema::{IoError, IoFidelity, IoOutcome, IoPayload, IoResult};
use semio_s_artifact_layout_layout_model::snapshot::LayoutSnapshot;
use semio_s_artifact_layout_layout_model::{apply_page_override, Frame, Page};

use crate::export::serializers::artifacts::semio::v1 as export;
use crate::import::deserializers::artifacts::semio::v1 as import;
use crate::interchange::{export_document, import_document, loss, InterchangeDiagnostic, LayoutImportSourcePlan};

pub const LAYOUT: Dialect = Dialect { artifact_kind: "s.layout.layout", standard: StandardId("1"), subset: SubsetId("*") };
pub const DRAWING: Dialect = hub("drawing");
pub const DOCUMENT: Dialect = hub("document");
pub const IMAGE: Dialect = hub("image");
pub const PRESENTATION: Dialect = hub("presentation");
const JSON: Dialect = format("s.stdio.json", "rfc8259");
const PDF: Dialect = format("s.stdio.pdf", "1.7");
const STEP: Dialect = format("s.stdio.step", "ap214");
const IDML: Dialect = format("s.stdio.idml", "8.0");
const ZIP: Dialect = format("s.stdio.zip", "2.0");

const fn hub(subset: &'static str) -> Dialect {
    Dialect { artifact_kind: "s.stdio.semio", standard: StandardId("v1"), subset: SubsetId(subset) }
}

const fn format(artifact_kind: &'static str, standard: &'static str) -> Dialect {
    Dialect { artifact_kind, standard: StandardId(standard), subset: SubsetId("*") }
}

/// ⚠️ One typed loss as an edge diagnostic: its stable code and what it concerns.
pub(crate) fn warning(loss: InterchangeDiagnostic) -> Diagnostic {
    Diagnostic { code: FaultCode::new(loss.code), severity: Severity::Warning, span: TextSpan::at(1, 1), message: loss.subject.unwrap_or(loss.message), expected: None, scope: FaultScope::default() }
}

pub(crate) fn outcome<T>(value: T, losses: Vec<InterchangeDiagnostic>) -> IoOutcome<T> {
    IoOutcome { value, diagnostics: losses.into_iter().map(warning).collect() }
}

pub(crate) fn refusal(message: String) -> IoError {
    let kind = if message.ends_with(".cancelled") { ValueRefusalKind::Canceled } else { ValueRefusalKind::InvalidValue };
    IoError::from_value_error(ValueError::new(kind, message))
}

pub(crate) fn checkpoint(control: &mut IoRunControl<'_, '_>) -> Result<(), IoError> {
    control.checkpoint().map_err(IoError::from_value_error)
}

pub(crate) fn bytes(payload: &IoPayload) -> &[u8] {
    match payload {
        IoPayload::Text(text) => text.as_bytes(),
        IoPayload::Binary(bytes) => bytes,
    }
}

/// 📦️ The hub snapshot a payload carries as its binary pack.
pub(crate) fn unpack<S: pack::snapshot::ArtifactPack>(payload: &IoPayload) -> Result<S, IoError> {
    S::decode_pack(bytes(payload)).map_err(|error| refusal(error.to_string()))
}

pub(crate) fn pack<S: pack::snapshot::ArtifactPack>(value: &S) -> IoPayload {
    IoPayload::Binary(value.encode_pack())
}

/// 🧱️ The frames a page shows in paint order: the parent page's with this page's overrides, then its own; hidden frames and
/// hidden layers are left out.
pub(crate) fn shown_frames<'a>(doc: &'a LayoutSnapshot, page: &'a Page) -> Vec<Cow<'a, Frame>> {
    let parent = page.parent_page_id.as_ref().and_then(|id| doc.parent_pages.iter().find(|parent| &parent.id == id));
    let inherited = parent.into_iter().flat_map(|parent| &parent.frames).map(|frame| match page.overrides.iter().find(|change| change.object_id == frame.id()) {
        Some(change) => {
            let mut frame = frame.clone();
            apply_page_override(&mut frame, change);
            Cow::Owned(frame)
        }
        None => Cow::Borrowed(frame),
    });
    let layers = || page.layers.iter().chain(parent.into_iter().flat_map(|parent| &parent.layers));
    inherited.chain(page.frames.iter().map(Cow::Borrowed)).filter(|frame| frame.visible() && layers().find(|layer| layer.id == frame.layer_id()).is_none_or(|layer| layer.visible)).collect()
}

fn export_file(format: &str, doc: &LayoutSnapshot, control: &mut IoRunControl<'_, '_>) -> IoResult<Vec<u8>> {
    let result = export_document(format, doc, &mut |_| control.checkpoint().is_ok()).map_err(refusal)?;
    let mut losses = result.diagnostics;
    if format == "pdf" {
        let inherited = doc.pages.iter().filter(|page| page.parent_page_id.as_ref().is_some_and(|id| doc.parent_pages.iter().any(|parent| &parent.id == id && !parent.frames.is_empty())));
        losses.extend(inherited.map(|page| loss("layout.export.parent-frames-dropped", Some(&page.id))));
    }
    Ok(outcome(result.value, losses))
}

fn import_file(format: &str, payload: &IoPayload, control: &mut IoRunControl<'_, '_>) -> IoResult<LayoutSnapshot> {
    let result = import_document(format, bytes(payload), "Layout", &mut |_| control.checkpoint().is_ok()).map_err(refusal)?;
    let LayoutImportSourcePlan::Document { document, drawing_sources } = result.value else { return Err(refusal("layout.import.preparation-required".into())) };
    let mut losses = result.diagnostics;
    losses.extend(drawing_sources.iter().map(|pending| match &pending.source {
        semio_s_artifact_layout_layout_model::LayoutDrawingBirthSource::Page { page_id } => loss("layout.import.drawing-sources-dropped", Some(page_id)),
        _ => loss("layout.import.drawing-sources-dropped", None),
    }));
    Ok(outcome(document, losses))
}

macro_rules! file_export {
    ($name:ident, $format:literal, $into:expr, $fidelity:ident, $payload:expr) => {
        pub struct $name;
        impl Serializer<LayoutSnapshot> for $name {
            const INTO: Dialect = $into;
            const FIDELITY: IoFidelity = IoFidelity::$fidelity;
            async fn serialize(from: &LayoutSnapshot, _children: &ArchiveChildren, control: &mut IoRunControl<'_, '_>) -> IoResult<IoPayload> {
                let written = export_file($format, from, control)?;
                let value = ($payload)(written.value)?;
                Ok(IoOutcome { value, diagnostics: written.diagnostics })
            }
        }
    };
}

macro_rules! file_import {
    ($name:ident, $format:literal, $from:expr, $fidelity:ident) => {
        pub struct $name;
        impl Deserializer<LayoutSnapshot> for $name {
            const FROM: Dialect = $from;
            const FIDELITY: IoFidelity = IoFidelity::$fidelity;
            async fn deserialize(payload: &IoPayload, control: &mut IoRunControl<'_, '_>) -> IoResult<LayoutSnapshot> {
                import_file($format, payload, control)
            }
        }
    };
}

fn text(written: Vec<u8>) -> Result<IoPayload, IoError> {
    String::from_utf8(written).map(IoPayload::Text).map_err(|error| refusal(error.to_string()))
}

fn binary(written: Vec<u8>) -> Result<IoPayload, IoError> {
    Ok(IoPayload::Binary(written))
}

file_export!(LayoutIntoJson, "json", JSON, Exact, text);
file_export!(LayoutIntoPdf, "pdf", PDF, Lossy, binary);
file_export!(LayoutIntoStep, "step", STEP, Lossy, text);
file_export!(LayoutIntoIdml, "idml", IDML, Lossy, binary);
file_import!(JsonIntoLayout, "json", JSON, Exact);
file_import!(PdfIntoLayout, "pdf", PDF, Lossy);
file_import!(StepIntoLayout, "step", STEP, Lossy);
file_import!(IdmlIntoLayout, "idml", IDML, Lossy);
file_import!(PackageIntoLayout, "zip", ZIP, Semantic);

/// 🧾️ Every edge between layout and another dialect.
pub fn entries() -> &'static [IoEntry] {
    static ENTRIES: OnceLock<Vec<IoEntry>> = OnceLock::new();
    ENTRIES.get_or_init(|| {
        vec![
            serializer_entry::<LayoutSnapshot, export::drawing::LayoutIntoDrawing>(LAYOUT),
            deserializer_entry::<LayoutSnapshot, import::drawing::DrawingIntoLayout>(LAYOUT),
            serializer_entry::<LayoutSnapshot, export::document::LayoutIntoDocument>(LAYOUT),
            deserializer_entry::<LayoutSnapshot, import::document::DocumentIntoLayout>(LAYOUT),
            deserializer_entry::<LayoutSnapshot, import::image::ImageIntoLayout>(LAYOUT),
            serializer_entry::<LayoutSnapshot, export::presentation::LayoutIntoPresentation>(LAYOUT),
            serializer_entry::<LayoutSnapshot, LayoutIntoJson>(LAYOUT),
            deserializer_entry::<LayoutSnapshot, JsonIntoLayout>(LAYOUT),
            serializer_entry::<LayoutSnapshot, LayoutIntoPdf>(LAYOUT),
            deserializer_entry::<LayoutSnapshot, PdfIntoLayout>(LAYOUT),
            serializer_entry::<LayoutSnapshot, LayoutIntoStep>(LAYOUT),
            deserializer_entry::<LayoutSnapshot, StepIntoLayout>(LAYOUT),
            serializer_entry::<LayoutSnapshot, LayoutIntoIdml>(LAYOUT),
            deserializer_entry::<LayoutSnapshot, IdmlIntoLayout>(LAYOUT),
            deserializer_entry::<LayoutSnapshot, PackageIntoLayout>(LAYOUT),
        ]
    })
}
