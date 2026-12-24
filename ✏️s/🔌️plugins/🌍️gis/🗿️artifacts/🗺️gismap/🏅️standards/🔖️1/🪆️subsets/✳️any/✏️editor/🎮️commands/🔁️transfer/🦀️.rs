//! 🔁️ Exchanges map features with GeoJSON, GPX, KML and CSV files through the Semio shell.

use crate::editor::gis2d::commands::features::{create_operation, GIS_MAP_FEATURE_COLLECTIONS};
use crate::editor::gis2d::GIS2D_PLAY_APP_ID;
use crate::standards::v1::subsets::any::io::exchange::{csv_in, csv_out, gpx_in, gpx_out, kml_in, kml_out};
use crate::standards::v1::subsets::any::io::export::serializers::artifacts::json::v_rfc8259::geojson as geojson_out;
use crate::standards::v1::subsets::any::io::import::deserializers::artifacts::json::v_rfc8259::geojson as geojson_in;
use crate::standards::v1::subsets::any::io::export::serializers::artifacts::dwg::v_ac1024::any as dwg_out;
use crate::standards::v1::subsets::any::io::export::serializers::artifacts::png::v1_2::any as png_out;
use crate::standards::v1::subsets::any::io::export::serializers::artifacts::svg::v1_1::any as svg_out;
use crate::standards::v1::subsets::any::schema::mutations::GisMapMutation;
use crate::{GisMapSnapshot, MapFeature};
use semio_framework_diagnostic::TextError;
use semio_framework_value::DslValue;
use semio_framework_value_derive::{FromValue, ToValue};
use semio_plugin::{ActionArgDef, ArtifactView, ConfigView, Effect, Emit, Fault, FaultCode, FaultOrigin, MediaClass, MediaForm, MediaType, NoConfig, NoConfigMutation, RequestId};
use semio_plugin::kernel::{ClipboardError, ClipboardFragment};
use semio_ui_locale::LocalizedLabel;
use std::collections::HashSet;

pub const IMPORT_ACTION: &str = "importMapFile";
pub const FILE_ACTION: &str = "importMapFileContent";
pub const EXPORT_ACTION: &str = "exportMapFile";
/// 📏️ The largest file one import reads.
pub const MAX_FILE_BYTES: u32 = 256 * 1024;
/// 🧮️ The most features one import adds as a single undoable step.
pub const MAX_IMPORT_FEATURES: usize = 1_000;
/// 🧱️ The most feature payload bytes one import publishes, half the one-item store bound.
pub const MAX_IMPORT_DATA_BYTES: usize = store::os_store::one_item::ARTIFACT_STORE_ONE_ITEM_MAXIMUM_BYTES / 2;
/// 📦️ The largest file one export downloads.
pub const MAX_EXPORT_BYTES: usize = store::os_store::one_item::ARTIFACT_STORE_ONE_ITEM_MAXIMUM_BYTES;
/// 📡️ The command wire bound of one complete file and its envelope.
pub const MAX_WIRE_BYTES: usize = 2 * MAX_FILE_BYTES as usize + 4_096;

/// 🗃️ One exchange format: argument value, file extensions, media type, reader and writer.
pub struct Format {
    pub id: &'static str,
    pub label: &'static str,
    pub extensions: &'static [&'static str],
    pub mime: &'static str,
    read: fn(&[u8]) -> Result<GisMapSnapshot, TextError>,
    write: fn(&GisMapSnapshot) -> Result<Vec<u8>, TextError>,
}

pub static FORMATS: [Format; 4] = [
    Format { id: "geojson", label: "GeoJSON", extensions: &["geojson", "json"], mime: "application/geo+json", read: geojson_in::deserialize_bytes, write: geojson_out::serialize_bytes },
    Format { id: "gpx", label: "GPX 1.1", extensions: &["gpx"], mime: "application/gpx+xml", read: gpx_in::deserialize_bytes, write: gpx_out::serialize_bytes },
    Format { id: "kml", label: "KML 2.2", extensions: &["kml"], mime: "application/vnd.google-earth.kml+xml", read: kml_in::deserialize_bytes, write: kml_out::serialize_bytes },
    Format { id: "csv", label: "CSV", extensions: &["csv"], mime: "text/csv", read: csv_in::deserialize_bytes, write: csv_out::serialize_bytes },
];

/// 🖼️ One picture or drawing format the map is written to and never read from.
pub struct Picture {
    pub id: &'static str,
    pub label: &'static str,
    pub mime: &'static str,
    binary: bool,
    write: fn(&GisMapSnapshot) -> Result<Vec<u8>, TextError>,
}

pub static PICTURES: [Picture; 4] = [
    Picture { id: "svg", label: "SVG 1.1", mime: "image/svg+xml", binary: false, write: svg_out::serialize_bytes },
    Picture { id: "png", label: "PNG", mime: "image/png", binary: true, write: png_out::serialize_bytes },
    Picture { id: "pdf", label: "PDF 1.4", mime: "application/pdf", binary: true, write: pdf_bytes },
    Picture { id: "dwg", label: "DWG (AC1024)", mime: "image/vnd.dwg", binary: true, write: dwg_out::serialize_bytes },
];

fn pdf_bytes(document: &GisMapSnapshot) -> Result<Vec<u8>, TextError> {
    semio_s_artifact_stdio_semio_drawing_pdf_export::encode_drawing_pdf(&svg_out::page_drawing(document), "1.4").map_err(|error| TextError::new(semio_framework_value::ValueRefusalKind::InvalidValue, format!("gismap→pdf: {error}"), semio_framework_diagnostic::TextSpan::at(1, 1)))
}

/// 🎯️ One export choice: a format of [`FORMATS`] or of [`PICTURES`].
#[derive(Clone, Copy)]
pub struct Target {
    pub id: &'static str,
    pub label: &'static str,
    pub mime: &'static str,
    pub binary: bool,
    write: fn(&GisMapSnapshot) -> Result<Vec<u8>, TextError>,
}

/// 🗂️ Every export choice, exchange formats first.
pub fn targets() -> impl Iterator<Item = Target> {
    let exchange = FORMATS.iter().map(|format| Target { id: format.id, label: format.label, mime: format.mime, binary: false, write: format.write });
    exchange.chain(PICTURES.iter().map(|picture| Target { id: picture.id, label: picture.label, mime: picture.mime, binary: picture.binary, write: picture.write }))
}

fn target(id: &str) -> Result<Target, Fault> {
    targets().find(|target| target.id == id).ok_or_else(|| Refusal::Export(format!("format \"{id}\"")).fault())
}

/// 🛬️ The file drop port of the file import: every extension of [`FORMATS`], read as text.
pub fn file_drop_arguments() -> Vec<ActionArgDef> {
    let extensions: Vec<String> = FORMATS.iter().flat_map(|format| format.extensions.iter().map(|extension| format!(".{extension}"))).collect();
    ActionArgDef::file_drop_text(&extensions.iter().map(String::as_str).collect::<Vec<_>>(), MAX_FILE_BYTES)
}

/// 🚫️ A refused file exchange.
#[derive(Clone, Debug)]
pub enum Refusal {
    File,
    Format(String),
    Invalid(String),
    Empty(String),
    Features(String),
    Export(String),
}

impl Refusal {
    fn details(&self) -> (&'static str, &'static str, &'static str) {
        match self {
            Self::File => ("gis.map.import.file", "Choose one complete map file of 256 KiB or smaller.", "Wähle eine vollständige Kartendatei mit höchstens 256 KiB."),
            Self::Format(_) => ("gis.map.import.format", "Choose a GeoJSON, GPX, KML or CSV file: {detail}", "Wähle eine GeoJSON-, GPX-, KML- oder CSV-Datei: {detail}"),
            Self::Invalid(_) => ("gis.map.import.invalid", "The file cannot be imported: {detail}", "Die Datei kann nicht importiert werden: {detail}"),
            Self::Empty(_) => ("gis.map.import.empty", "The file holds no map features: {detail}", "Die Datei enthält keine Kartenobjekte: {detail}"),
            Self::Features(_) => ("gis.map.import.features", "The file is above the limit of one import: {detail}", "Die Datei überschreitet die Grenze eines Imports: {detail}"),
            Self::Export(_) => ("gis.map.export.invalid", "The map cannot be exported: {detail}", "Die Karte kann nicht exportiert werden: {detail}"),
        }
    }

    pub fn fault(self) -> Fault {
        let (code, english, _) = self.details();
        match self {
            Self::File => Fault::new(FaultOrigin::App, FaultCode::new(code), english),
            Self::Format(detail) | Self::Invalid(detail) | Self::Empty(detail) | Self::Features(detail) | Self::Export(detail) => Fault::new(FaultOrigin::App, FaultCode::new(code), english.replace("{detail}", &detail)).with_param("detail", detail),
        }
    }
}

/// 🔔️ The bilingual file exchange faults.
pub fn fault_notices() -> &'static [(&'static str, LocalizedLabel)] {
    static NOTICES: std::sync::LazyLock<[(&'static str, LocalizedLabel); 6]> = std::sync::LazyLock::new(|| {
        [Refusal::File, Refusal::Format(String::new()), Refusal::Invalid(String::new()), Refusal::Empty(String::new()), Refusal::Features(String::new()), Refusal::Export(String::new())].map(|refusal| {
            let (code, english, german) = refusal.details();
            (code, LocalizedLabel::native(english, german))
        })
    });
    NOTICES.as_slice()
}

fn renamed(feature: MapFeature, id: String) -> MapFeature {
    let data = match feature.data {
        DslValue::Object(entries) => DslValue::Object(entries.into_iter().map(|(key, value)| if key == "id" { (key, DslValue::String(id.clone())) } else { (key, value) }).collect()),
        other => other,
    };
    MapFeature { id, data }
}

/// 📥️ One `create-<noun>` per file feature, appended under ids no map feature holds, or why the file is refused.
pub fn import_operations(document: &GisMapSnapshot, name: &str, source: &str) -> Result<Vec<GisMapMutation>, Fault> {
    let extension = name.rsplit_once('.').map(|(_, extension)| extension.to_ascii_lowercase()).unwrap_or_default();
    let format = FORMATS.iter().find(|format| format.extensions.contains(&extension.as_str())).ok_or_else(|| Refusal::Format(name.to_string()).fault())?;
    let incoming = (format.read)(source.as_bytes()).map_err(|error| Refusal::Invalid(error.message).fault())?;
    let added = [incoming.positions, incoming.routes, incoming.regions];
    let count: usize = added.iter().map(Vec::len).sum();
    if count == 0 {
        return Err(Refusal::Empty(name.to_string()).fault());
    }
    if count > MAX_IMPORT_FEATURES {
        return Err(Refusal::Features(format!("{count} > {MAX_IMPORT_FEATURES}")).fault());
    }
    let bytes: usize = added.iter().flatten().map(|feature| semio_framework_pack_json::to_json_string(&feature.data).len()).sum();
    if bytes > MAX_IMPORT_DATA_BYTES {
        return Err(Refusal::Features(format!("{bytes} B > {MAX_IMPORT_DATA_BYTES} B")).fault());
    }
    let existing = [&document.positions, &document.routes, &document.regions];
    let mut taken: HashSet<String> = existing.iter().flat_map(|features| features.iter().map(|feature| feature.id.clone())).collect();
    let mut operations = Vec::with_capacity(count);
    for (((collection, ..), before), features) in GIS_MAP_FEATURE_COLLECTIONS.iter().zip(existing).zip(added) {
        for (offset, feature) in features.into_iter().enumerate() {
            let mut id = feature.id.clone();
            let mut suffix = 0;
            while !taken.insert(id.clone()) {
                suffix += 1;
                id = format!("{}#{suffix}", feature.id);
            }
            operations.extend(create_operation(collection, before.len() + offset, renamed(feature, id)));
        }
    }
    Ok(operations)
}

/// 📤️ The format and complete file text of the map in the format `id`.
pub fn export_file(document: &GisMapSnapshot, id: &str) -> Result<(&'static Format, String), Fault> {
    let format = FORMATS.iter().find(|format| format.id == id).ok_or_else(|| Refusal::Export(format!("format \"{id}\"")).fault())?;
    let (_, bytes) = export_bytes(document, id)?;
    String::from_utf8(bytes).map(|text| (format, text)).map_err(|error| Refusal::Export(error.to_string()).fault())
}

/// 📤️ The export choice `id` and the complete file bytes of the map in it.
pub fn export_bytes(document: &GisMapSnapshot, id: &str) -> Result<(Target, Vec<u8>), Fault> {
    let target = target(id)?;
    let bytes = (target.write)(document).map_err(|error| Refusal::Export(error.message).fault())?;
    if bytes.len() > MAX_EXPORT_BYTES {
        return Err(Refusal::Export(format!("{} B > {MAX_EXPORT_BYTES} B", bytes.len())).fault());
    }
    Ok((target, bytes))
}

/// 📋️ The schema of a copied feature fragment: GeoJSON text of the copied features.
const CLIPBOARD_SCHEMA: &str = "gis.map.geojson";

/// 📋️ The media type of copied map features.
pub fn clipboard_media_type() -> MediaType {
    MediaType { class: MediaClass::TwoD, form: MediaForm::Vector }
}

/// 📤️ The features named by `ids` as one GeoJSON clipboard fragment.
pub fn copy_fragment(document: &GisMapSnapshot, ids: &[String]) -> Result<ClipboardFragment, ClipboardError> {
    let picked = |features: &[MapFeature]| features.iter().filter(|feature| ids.contains(&feature.id)).cloned().collect::<Vec<_>>();
    let selected = GisMapSnapshot { positions: picked(&document.positions), routes: picked(&document.routes), regions: picked(&document.regions), ..document.clone() };
    let count = selected.positions.len() + selected.routes.len() + selected.regions.len();
    if count == 0 {
        return Err(ClipboardError::EmptySelection);
    }
    let (format, text) = export_file(&selected, "geojson").map_err(ClipboardError::Refused)?;
    Ok(ClipboardFragment { schema: CLIPBOARD_SCHEMA.into(), media_type: clipboard_media_type(), dsl_text: text, pack_bytes: None, source_app: GIS2D_PLAY_APP_ID.into(), label: format!("{count} {}", format.label) })
}

/// 📥️ The creations pasting a GeoJSON fragment: the features of the fragment under ids no map feature holds.
pub fn paste_operations(document: &GisMapSnapshot, fragment: &ClipboardFragment) -> Result<Vec<GisMapMutation>, ClipboardError> {
    if fragment.media_type != clipboard_media_type() {
        return Err(ClipboardError::IncompatibleMediaType(fragment.media_type.clone()));
    }
    import_operations(document, "clipboard.geojson", &fragment.dsl_text).map_err(ClipboardError::Refused)
}

/// 📦️ A complete file as one download: text as it is, bytes as base64.
fn download_effect(target: &Target, bytes: Vec<u8>) -> Result<Effect, Fault> {
    let (data, encoding) = if target.binary {
        (semio_framework_value::base64_standard_encode(&bytes), Some("base64".into()))
    } else {
        (String::from_utf8(bytes).map_err(|error| Refusal::Export(error.to_string()).fault())?, None)
    };
    Ok(Effect::DownloadMediaExport { filename: format!("map.{}", target.id), mime_type: target.mime.into(), data, encoding })
}

pub mod import_map_file {
    use super::*;

    #[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "import-map-file")]
    pub struct ImportMapFile {}

    pub fn handle(_: &ImportMapFile, _: &ArtifactView<'_, GisMapSnapshot>, _: &ConfigView<'_, NoConfig>) -> Result<Emit<GisMapMutation, NoConfigMutation>, Fault> {
        let accept = FORMATS.iter().flat_map(|format| format.extensions.iter().map(|extension| format!(".{extension}"))).collect::<Vec<_>>().join(",");
        Ok(Emit::effect(Effect::RequestFileOpen { req: RequestId(0x47495332), accept, read_as: Some("text".into()), import_action: FILE_ACTION.into(), args: None, multiple: false, max_file_bytes: Some(MAX_FILE_BYTES) }))
    }
}

pub mod import_map_file_content {
    use super::*;

    #[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "import-map-file-content")]
    pub struct ImportMapFileContent {
        pub name: String,
        pub payload: String,
    }

    impl ImportMapFileContent {
        /// 📨️ Moves the file name and text out of one complete picker callback.
        pub fn receive(args: &mut Option<DslValue>) -> Result<Self, Fault> {
            let refused = || Refusal::File.fault();
            let Some(DslValue::Object(fields)) = args else { return Err(refused()) };
            let mut take = |key: &str| {
                let mut matches = fields.iter_mut().filter(|(name, _)| name == key);
                match (matches.next(), matches.next()) {
                    (Some((_, DslValue::String(value))), None) => Some(std::mem::take(value)),
                    _ => None,
                }
            };
            let (Some(name), Some(payload)) = (take("name"), take("payload")) else { return Err(refused()) };
            if payload.is_empty() || payload.len() > MAX_FILE_BYTES as usize {
                return Err(refused());
            }
            Ok(Self { name, payload })
        }
    }

    pub fn handle(file: &ImportMapFileContent, doc: &ArtifactView<'_, GisMapSnapshot>, _: &ConfigView<'_, NoConfig>) -> Result<Emit<GisMapMutation, NoConfigMutation>, Fault> {
        import_operations(doc.snapshot, &file.name, &file.payload).map(Emit::mutations)
    }
}

pub mod export_map_file {
    use super::*;
    use crate::editor::gis2d::{Gis2dCommand, Gis2dPlayApp};
    use semio_framework_job::{InteractiveJobCloseStep, OriginalTurnFailure, StepContext};
    use semio_framework_value::{retirement::controlled::ControlledRetirement, RetainedCloneProgress, RetirementDemand, ValueError};
    use semio_plugin::app::{ArtifactDownloadOutput, ArtifactOutputChunks, EphemeralEmit};
    use semio_plugin::retained_command::{ArtifactCommandInputs, ArtifactCommandWork, ArtifactCommandWorkStep};
    use semio_plugin::EditorApp;

    type App = EditorApp<Gis2dPlayApp>;
    type Step = ArtifactCommandWorkStep<App>;

    const STAGE: &str = "gis-map-file-export";
    const PREVIEW: &[u8] = "{\"en\":\"Writing the map file\",\"de\":\"Kartendatei wird geschrieben\"}".as_bytes();

    #[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "export-map-file")]
    pub struct ExportMapFile {
        pub format: String,
    }

    pub fn handle(payload: &ExportMapFile, doc: &ArtifactView<'_, GisMapSnapshot>, _: &ConfigView<'_, NoConfig>) -> Result<Emit<GisMapMutation, NoConfigMutation>, Fault> {
        let (target, bytes) = export_bytes(doc.snapshot, &payload.format)?;
        download_effect(&target, bytes).map(Emit::effect)
    }

    #[derive(Default, semio_framework_value::RetireOwned)]
    struct Owners {
        chunks: Option<ArtifactOutputChunks>,
        document: Vec<u8>,
        offset: usize,
        page: Vec<u8>,
        pending_page: Option<Vec<u8>>,
    }

    /// 🧵️ Writes the file once, then hands it to the download queue one page per turn.
    pub struct Work {
        owners: ControlledRetirement<Owners>,
    }

    impl Default for Work {
        fn default() -> Self {
            Self { owners: ControlledRetirement::retain(Owners::default()) }
        }
    }

    fn status(pending: bool) -> Step {
        if pending { Step::Pending { stage: STAGE, preview: PREVIEW } } else { Step::Progress { stage: STAGE, preview: PREVIEW } }
    }

    fn charge(cx: &mut StepContext<'_>, demand: RetirementDemand) -> Result<(), OriginalTurnFailure> {
        cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, retained_capacity_bytes: demand.capacity_bytes, released_bytes: demand.release_bytes })?;
        cx.consume_fuel(1);
        Ok(())
    }

    impl ArtifactCommandWork<App> for Work {
        fn tool_id(&self) -> &'static str {
            EXPORT_ACTION
        }

        fn extent(&self, command: &Gis2dCommand, _: &GisMapSnapshot, _: &protocol::InteractionState, _: Option<&semio_plugin::app::ArtifactOwnedToolJobContext<App>>) -> Option<usize> {
            (command.command_id() == EXPORT_ACTION).then_some(1)
        }

        fn receive_original_output_chunks(&mut self, chunks: &mut Option<ArtifactOutputChunks>, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
            let owners = self.owners.original_mut().ok_or_else(|| ValueError::invariant("map file export is closing"))?;
            if owners.chunks.is_some() {
                return Ok(true);
            }
            let demand = RetirementDemand { copy_bytes: size_of::<Option<ArtifactOutputChunks>>() * 2, depth: 1, ..Default::default() };
            if cx.is_cancelled() || cx.should_yield() || !cx.retained_work_can_enter(demand) {
                return Ok(false);
            }
            owners.chunks = Some(chunks.take().ok_or_else(|| ValueError::invariant("map file export lost its output queue"))?);
            charge(cx, demand)?;
            Ok(true)
        }

        fn step(&mut self, input: &ArtifactCommandInputs<'_, App>, cx: &mut StepContext<'_>) -> Result<Step, OriginalTurnFailure> {
            let Gis2dCommand::ExportMapFile(command) = input.command else { return Err(Fault::from("gis-map-file-export-command").into()) };
            let target = target(&command.format)?;
            let (filename, mime_type) = (format!("map.{}", target.id), target.mime);
            let owners = self.owners.original_mut().ok_or_else(|| ValueError::invariant("map file export is closing"))?;
            if cx.is_cancelled() || cx.should_yield() {
                return Ok(status(true));
            }
            let chunks = owners.chunks.as_ref().ok_or_else(|| ValueError::invariant("map file export requires its supplied queue"))?;
            if owners.pending_page.is_some() {
                return Ok(status(!chunks.push_original(&mut owners.pending_page, None, cx)?));
            }
            if owners.document.is_empty() && owners.offset == 0 {
                let (_, document) = export_bytes(input.snapshot, &command.format)?;
                let demand = RetirementDemand { capacity_bytes: document.capacity(), depth: 1, ..Default::default() };
                if !cx.retained_work_can_enter(demand) {
                    return Ok(status(true));
                }
                owners.document = document;
                charge(cx, demand)?;
                return Ok(status(false));
            }
            if owners.offset < owners.document.len() {
                let bytes = (owners.document.len() - owners.offset).min(ArtifactOutputChunks::CHUNK_BYTES);
                let demand = RetirementDemand { copy_bytes: bytes, capacity_bytes: ArtifactOutputChunks::CHUNK_BYTES, depth: 1, ..Default::default() };
                if !cx.retained_work_can_enter(demand) {
                    return Ok(status(true));
                }
                let mut page = Vec::with_capacity(ArtifactOutputChunks::CHUNK_BYTES);
                page.extend_from_slice(&owners.document[owners.offset..owners.offset + bytes]);
                owners.offset += bytes;
                if !target.binary && owners.document.len() <= ArtifactOutputChunks::CHUNK_BYTES {
                    owners.page = page;
                } else {
                    owners.pending_page = Some(page);
                }
                charge(cx, demand)?;
                return Ok(status(false));
            }
            if !owners.page.is_empty() {
                let demand = RetirementDemand { copy_bytes: size_of::<String>() + size_of::<Step>(), capacity_bytes: filename.len() + mime_type.len(), depth: 1, ..Default::default() };
                if !cx.retained_work_can_enter(demand) {
                    return Ok(status(true));
                }
                let data = String::from_utf8(std::mem::take(&mut owners.page)).map_err(|_| ValueError::invariant("map file writer produced invalid UTF-8"))?;
                charge(cx, demand)?;
                return Ok(Step::Complete(Emit::effect(Effect::DownloadMediaExport { filename, mime_type: mime_type.into(), data, encoding: None })));
            }
            if !chunks.is_sealed() {
                return Ok(status(!chunks.seal_original(cx)?));
            }
            let demand = RetirementDemand { copy_bytes: size_of::<ArtifactDownloadOutput>() + size_of::<Step>(), capacity_bytes: filename.len() + mime_type.len(), depth: 1, ..Default::default() };
            if !cx.retained_work_can_enter(demand) {
                return Ok(status(true));
            }
            let chunks = owners.chunks.take().ok_or_else(|| ValueError::invariant("map file download lost its sealed queue"))?;
            let download = ArtifactDownloadOutput::new(filename, mime_type, None, chunks)?;
            charge(cx, demand)?;
            Ok(Step::CompleteDownload { download, ephemeral: EphemeralEmit::default() })
        }

        fn close_step(&mut self, cx: &mut StepContext<'_>) -> Result<InteractiveJobCloseStep, OriginalTurnFailure> {
            let body = cx.retained_grant().maximum_copy_bytes;
            let demand = self.owners.next_demand(body)?;
            semio_framework_job::close_original_effect_step(cx, demand, |effect| self.owners.step(body, effect))
        }

        fn next_close_copy_byte_demand(&self) -> Result<usize, ValueError> { Ok(self.owners.next_demand(0)?.copy_bytes) }
        fn next_close_capacity_byte_demand(&self, size: usize) -> Result<usize, ValueError> { Ok(self.owners.next_demand(size)?.capacity_bytes) }
        fn next_close_release_byte_demand(&self) -> Result<usize, ValueError> { Ok(self.owners.next_demand(0)?.release_bytes) }
        fn next_close_depth_demand(&self) -> Result<usize, ValueError> { Ok(self.owners.next_demand(0)?.depth) }
        fn terminal_is_empty(&self) -> bool { self.owners.terminal_is_empty() }
        fn terminal_frame_release_bytes(&self) -> Option<usize> { self.terminal_is_empty().then_some(size_of::<Self>()) }
    }
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
