//! 📤️ Opens mesh and document files in the terrain editor and downloads the terrain as one.

use crate::editor::gis3d::commands::import_elevation;
use crate::editor::gis3d::{Gis3dCommand, Gis3dPlayApp};
use crate::mutations::change_exaggeration::ChangeExaggeration;
use crate::mutations::change_imported_features::ChangeImportedFeatures;
use crate::mutations::{GisTerrainMutation, ReplaceElevationSource};
use crate::schema::snapshot::{ELEVATION_MAX_SIDE, GisTerrainSnapshot};
use semio_framework::{InteractiveJobClassification, ToolExecutionContract, ToolFactoryKey, ToolJobFactory};
use semio_framework_job::{OriginalTurnFailure, StepContext};
use semio_framework_value::DslValue;
use semio_plugin::retained_command::{ArtifactCommandInputs, ArtifactCommandWork, ArtifactCommandWorkStep, ArtifactRetainedCommandJob, ArtifactRetainedCommandPayload};
use semio_plugin::{ArtifactOwnedToolJobFactory, ArtifactToolPublicationContract, ArtifactToolPublicationLane, ArtifactView, ConfigView, EditorApp, Effect, Emit, Fault, FaultCode, FaultOrigin, NoConfig, NoConfigMutation, RequestId};
use semio_s_artifact_gis_gisterrain_inferences::standards::v1::subsets::any::io::exchange::{self, ExchangeError, Notice, SurfaceSampler};
use semio_ui_locale::LocalizedLabel;

pub const REQUEST_ACTION: &str = "importTerrain";
pub const FILE_ACTION: &str = "importTerrainFile";
pub const EXPORT_ACTION: &str = "exportTerrainFile";
pub const MAX_PAYLOAD_BYTES: usize = exchange::MESH_FILE_MAXIMUM_BYTES as usize / 3 * 4 + 256;
/// 📡️ The wire bound of the terrain file job: the largest elevation payload, above an ASCII Grid with its line breaks escaped
/// and any mesh data URL.
pub(crate) const MAX_WIRE_BYTES: usize = import_elevation::MAX_PAYLOAD_BYTES + 8_192;
const _: () = assert!(MAX_WIRE_BYTES > MAX_PAYLOAD_BYTES && MAX_WIRE_BYTES > 2 * import_elevation::MAX_FILE_BYTES as usize);
const MAX_OUTPUT_BYTES: usize = 16 * 1024 * 1024;
const IMPORT_STAGE: &str = "terrain-mesh-import";
const EXPORT_STAGE: &str = "terrain-mesh-export";

type App = EditorApp<Gis3dPlayApp>;
type Step = ArtifactCommandWorkStep<App>;

#[derive(Clone, Debug, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "import-terrain")]
pub struct ImportTerrain {}

#[derive(Clone, Debug, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "import-terrain-file")]
pub struct ImportTerrainFile {
    pub name: String,
    pub payload: String,
}

#[derive(Clone, Debug, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "export-terrain-file")]
pub struct ExportTerrainFile {
    pub format: String,
}

/// 🫳️ The extensions a drop routes to this import; `.json` drops belong to GeoJSON.
pub const DROP_EXTENSIONS: [&str; 9] = [".gltf", ".glb", ".obj", ".stl", ".ply", ".las", ".dwg", ".dxf", ".txt"];

/// 🎛️ The export format picker.
pub fn format_args() -> Vec<semio_plugin::ActionArgDef> {
    let options = exchange::EXPORT_FORMATS.map(|format| {
        let [en, de] = match format {
            "png" => ["PNG Picture", "PNG-Bild"].map(str::to_owned),
            "heightmap-png" => ["PNG Heightmap (16 bit)", "PNG-Höhenbild (16 Bit)"].map(str::to_owned),
            "geotiff" => ["GeoTIFF (float32, WGS84)", "GeoTIFF (Float32, WGS84)"].map(str::to_owned),
            _ => [format.to_ascii_uppercase(), format.to_ascii_uppercase()],
        };
        semio_plugin::ActionArgOption::new(format, LocalizedLabel::native(&en, &de))
    });
    vec![semio_plugin::ActionArgDef::select("format", LocalizedLabel::native("Format", "Format"), options.into()).required().default_value(&"glb")]
}

/// 🚨️ Why a terrain file command was refused.
#[derive(Debug)]
pub enum MediaFault {
    Payload,
    Format,
    Exchange(ExchangeError),
    Collection,
}

impl MediaFault {
    fn details(&self) -> (&'static str, &'static str, &'static str) {
        match self {
            Self::Payload => ("gis.terrain.file.payload", "Choose one complete terrain file of 4 MiB or smaller.", "Wähle eine vollständige Geländedatei mit höchstens 4 MiB."),
            Self::Format | Self::Exchange(ExchangeError::Format(_)) => ("gis.terrain.file.format", "This file format is not supported.", "Dieses Dateiformat wird nicht unterstützt."),
            Self::Collection => ("gis.terrain.file.geojson", "This is a GeoJSON file. Use Import GeoJSON Overlays.", "Dies ist eine GeoJSON-Datei. Verwende GeoJSON-Overlays importieren."),
            Self::Exchange(ExchangeError::Unreadable(_)) => ("gis.terrain.file.unreadable", "The file cannot be read.", "Die Datei kann nicht gelesen werden."),
            Self::Exchange(ExchangeError::NoElevation(_)) => ("gis.terrain.file.no-elevation", "Create or import an elevation grid first.", "Erstelle oder importiere zuerst ein Höhenraster."),
            Self::Exchange(ExchangeError::NoSurface) => ("gis.terrain.file.no-surface", "The file holds no surface or points.", "Die Datei enthält keine Fläche und keine Punkte."),
            Self::Exchange(ExchangeError::Degenerate) => ("gis.terrain.file.degenerate", "The surface has no horizontal extent.", "Die Oberfläche hat keine horizontale Ausdehnung."),
            Self::Exchange(ExchangeError::Extent) => ("gis.terrain.file.extent", "The surface does not fit into WGS84 longitude and latitude.", "Die Oberfläche passt nicht in WGS84-Längen- und Breitengrade."),
            Self::Exchange(ExchangeError::Heights) => ("gis.terrain.file.heights", "A height is not a number or too large.", "Eine Höhe ist keine Zahl oder zu groß."),
        }
    }

    pub fn fault(self) -> Fault {
        let (code, en, _) = self.details();
        let fault = Fault::new(FaultOrigin::App, FaultCode::new(code), en);
        match self {
            Self::Exchange(error) => fault.with_param("detail", error.to_string()),
            _ => fault,
        }
    }
}

/// 🔔️ Registers the bilingual terrain file faults with the editor.
pub(crate) fn fault_notices() -> &'static [(&'static str, LocalizedLabel)] {
    static NOTICES: std::sync::LazyLock<Vec<(&'static str, LocalizedLabel)>> = std::sync::LazyLock::new(|| {
        let exchange = [ExchangeError::Unreadable(String::new()), ExchangeError::NoElevation(String::new()), ExchangeError::NoSurface, ExchangeError::Degenerate, ExchangeError::Extent, ExchangeError::Heights];
        [MediaFault::Payload, MediaFault::Format, MediaFault::Collection].into_iter().chain(exchange.map(MediaFault::Exchange)).map(|fault| {
            let (code, en, de) = fault.details();
            (code, LocalizedLabel::native(en, de))
        }).collect()
    });
    NOTICES.as_slice()
}

/// 🗣️ One notification per notice in the viewer's language.
pub(crate) fn notify(notices: &[Notice], view: Option<&semio_plugin::ViewModel>) -> Vec<Effect> {
    let german = view.is_some_and(|view| LocalizedLabel::native("en", "de").resolve(view.terminology, view.locale) == "de");
    notices.iter().map(|notice| Effect::Notify { message: notice.text(german) }).collect()
}

/// 🎥️ The follow-up of a surface import: the fit view action of the importing window, framing the whole new grid.
pub(crate) fn frame_terrain() -> Effect {
    Effect::DispatchAction { req: RequestId(0x54464954), action: "fitTerrainView".into(), args: None, delay_ms: 0 }
}

/// 📄️ The publication of a terrain document import, framed when it brought a surface.
fn document_publication(mutations: Vec<GisTerrainMutation>) -> Emit<GisTerrainMutation, NoConfigMutation> {
    let surface = mutations.iter().any(|mutation| matches!(mutation, GisTerrainMutation::ReplaceElevationSource(replaced) if replaced.new_elevation_source.is_some()));
    let mut emit = Emit::mutations(mutations);
    emit.effects.extend(surface.then(frame_terrain));
    emit
}

pub fn handle(_: &ImportTerrain, _: &ArtifactView<'_, GisTerrainSnapshot>, _: &ConfigView<'_, NoConfig>) -> Result<Emit<GisTerrainMutation, NoConfigMutation>, Fault> {
    Ok(Emit::effect(Effect::RequestFileOpen {
        req: RequestId(0x54455252), accept: exchange::IMPORT_EXTENSIONS.join(","), read_as: Some("dataUrl".into()),
        import_action: FILE_ACTION.into(), args: None, multiple: false, max_file_bytes: Some(exchange::MESH_FILE_MAXIMUM_BYTES),
    }))
}

impl ImportTerrainFile {
    /// 📦️ Moves the bounded, complete picker or drop callback into the retained command.
    pub fn receive(args: &mut Option<DslValue>) -> Result<Self, Fault> {
        let refuse = || MediaFault::Payload.fault();
        let Some(DslValue::Object(fields)) = args else { return Err(refuse()) };
        if fields.iter().any(|(name, value)| (name == "chunkCount" && value.as_f64() != Some(1.0)) || (name == "chunk" && value.as_f64() != Some(0.0))) {
            return Err(refuse());
        }
        let mut take = |key: &str| fields.iter_mut().find(|(name, _)| name == key).and_then(|(_, value)| match value {
            DslValue::String(text) => Some(std::mem::take(text)),
            _ => None,
        });
        let name = take("name").unwrap_or_default();
        let payload = take("payload").filter(|payload| !payload.is_empty() && payload.len() <= MAX_PAYLOAD_BYTES).ok_or_else(refuse)?;
        Ok(Self { name, payload })
    }

    /// 🧩️ The format id and bytes of the data URL this file arrived as.
    fn decode(&self) -> Result<(&'static str, Vec<u8>), MediaFault> {
        let (head, body) = self.payload.strip_prefix("data:").and_then(|url| url.split_once(',')).ok_or(MediaFault::Payload)?;
        let bytes = if head.ends_with(";base64") { base64_codec::base64_standard_decode(body).map_err(|_| MediaFault::Payload)? } else { return Err(MediaFault::Payload) };
        let extension = exchange::extension_of(&self.name);
        let format = if extension.is_empty() {
            match head.split(';').next() {
                Some("model/gltf-binary") => "glb",
                Some("model/gltf+json") => "gltf",
                Some("model/stl") => "stl",
                Some("model/obj") => "obj",
                _ => return Err(MediaFault::Format),
            }
        } else {
            exchange::IMPORT_EXTENSIONS.iter().map(|accepted| &accepted[1..]).find(|accepted| *accepted == extension).ok_or(MediaFault::Format)?
        };
        Ok((format, bytes))
    }
}

/// 🔀️ The edits that turn the current terrain into the imported one.
fn replacement(current: &GisTerrainSnapshot, imported: GisTerrainSnapshot) -> Vec<GisTerrainMutation> {
    let mut mutations = Vec::new();
    if imported.exaggeration != current.exaggeration {
        mutations.push(GisTerrainMutation::ChangeExaggeration(ChangeExaggeration { new_exaggeration: imported.exaggeration }));
    }
    if !match (&imported.imported_map, &current.imported_map) {
        (Some(next), Some(previous)) => previous.same(next),
        (next, previous) => next.is_none() && previous.is_none(),
    } {
        mutations.push(GisTerrainMutation::ChangeImportedFeatures(ChangeImportedFeatures { new_imported_map: imported.imported_map }));
    }
    if imported.elevation_source != current.elevation_source {
        mutations.push(GisTerrainMutation::ReplaceElevationSource(ReplaceElevationSource { new_elevation_source: imported.elevation_source }));
    }
    mutations
}

fn document_import(format: &str, bytes: &[u8], current: &GisTerrainSnapshot) -> Result<Vec<GisTerrainMutation>, MediaFault> {
    if format == "json" && std::str::from_utf8(bytes).is_ok_and(|text| text.contains("\"FeatureCollection\"")) {
        return Err(MediaFault::Collection);
    }
    let (imported, _) = exchange::import_snapshot(format, bytes, current).map_err(MediaFault::Exchange)?;
    Ok(replacement(current, imported))
}

fn finish_import(sampler: SurfaceSampler, current: &GisTerrainSnapshot, mut notices_out: impl FnMut(Vec<Notice>)) -> Result<Vec<GisTerrainMutation>, MediaFault> {
    let (source, notices) = sampler.finish().map_err(MediaFault::Exchange)?;
    notices_out(notices);
    Ok(replacement(current, GisTerrainSnapshot { elevation_source: Some(source), ..current.clone() }))
}

pub fn handle_file(file: &ImportTerrainFile, doc: &ArtifactView<'_, GisTerrainSnapshot>, _: &ConfigView<'_, NoConfig>) -> Result<Emit<GisTerrainMutation, NoConfigMutation>, Fault> {
    let (format, bytes) = file.decode().map_err(MediaFault::fault)?;
    if matches!(format, "json" | "txt") {
        return document_import(format, &bytes, doc.snapshot).map(document_publication).map_err(MediaFault::fault);
    }
    let mut notices = Vec::new();
    let sampler = exchange::decode_surface(format, &bytes).and_then(|surface| SurfaceSampler::new(surface, doc.snapshot)).map_err(|error| MediaFault::Exchange(error).fault())?;
    let mutations = finish_import(sampler, doc.snapshot, |found| notices = found).map_err(MediaFault::fault)?;
    let mut emit = Emit::mutations(mutations);
    emit.effects = notify(&notices, None);
    emit.effects.push(frame_terrain());
    Ok(emit)
}

fn download(snapshot: &GisTerrainSnapshot, format: &str, view: Option<&semio_plugin::ViewModel>) -> Result<Emit<GisTerrainMutation, NoConfigMutation>, Fault> {
    let file = exchange::export_file(snapshot, format).map_err(|error| MediaFault::Exchange(error).fault())?;
    let mut emit = Emit::effect(Effect::DownloadMediaExport {
        filename: file.name, mime_type: file.mime.into(), data: base64_codec::base64_standard_encode(&file.bytes), encoding: Some("base64".into()),
    });
    emit.effects.extend(notify(&file.notices, view));
    Ok(emit)
}

pub fn handle_export(command: &ExportTerrainFile, doc: &ArtifactView<'_, GisTerrainSnapshot>, _: &ConfigView<'_, NoConfig>) -> Result<Emit<GisTerrainMutation, NoConfigMutation>, Fault> {
    download(doc.snapshot, &command.format, None)
}

/// 📥️ The file command's module, as `app_commands!` addresses it.
pub mod file {
    pub use super::{handle_file as handle, ImportTerrainFile};
}

/// 📤️ The export command's module, as `app_commands!` addresses it.
pub mod export {
    pub use super::{handle_export as handle, ExportTerrainFile};
}

const READING: &[u8] = r#"{"en":"Reading the file","de":"Die Datei wird gelesen"}"#.as_bytes();
const WRITING: &[u8] = r#"{"en":"Writing the file","de":"Die Datei wird geschrieben"}"#.as_bytes();

macro_rules! previews {
    ($($percent:literal),*) => {
        [$(concat!(r#"{"en":"Sampling the surface: "#, $percent, r#" %","de":"Die Oberfläche wird abgetastet: "#, $percent, r#" %"}"#).as_bytes()),*]
    };
}
const SAMPLING: [&[u8]; 11] = previews!("0", "10", "20", "30", "40", "50", "60", "70", "80", "90", "100");

/// 🏭️ One cancellable import or export turn sequence.
#[derive(Default)]
pub(crate) struct Work {
    export: bool,
    sampler: Option<Box<SurfaceSampler>>,
}

impl Work {
    pub(crate) fn for_action(action: &str) -> Self {
        Self { export: action == EXPORT_ACTION, sampler: None }
    }
}

impl ArtifactCommandWork<App> for Work {
    fn tool_id(&self) -> &'static str {
        if self.export { EXPORT_ACTION } else { FILE_ACTION }
    }

    fn extent(&self, command: &Gis3dCommand, _: &GisTerrainSnapshot, _: &protocol::InteractionState, _: Option<&semio_plugin::app::ArtifactOwnedToolJobContext<App>>) -> Option<usize> {
        (command.command_id() == self.tool_id()).then_some(1)
    }

    fn begin_close(&mut self) {
        self.sampler = None;
    }

    fn terminal_frame_release_bytes(&self) -> Option<usize> {
        Some(std::mem::size_of::<Self>())
    }

    fn step(&mut self, input: &ArtifactCommandInputs<'_, App>, cx: &mut StepContext<'_>) -> Result<Step, OriginalTurnFailure> {
        let view = input.context.and_then(|context| context.view_state.as_deref());
        match input.command {
            Gis3dCommand::ExportTerrainFile(command) => {
                if cx.is_cancelled() || cx.should_yield() {
                    return Ok(Step::Pending { stage: EXPORT_STAGE, preview: WRITING });
                }
                let emit = download(input.snapshot, &command.format, view)?;
                cx.consume_fuel(1);
                Ok(Step::Complete(emit))
            }
            Gis3dCommand::ImportTerrainFile(file) => {
                if cx.is_cancelled() || cx.should_yield() {
                    return Ok(Step::Pending { stage: IMPORT_STAGE, preview: READING });
                }
                let Some(sampler) = self.sampler.as_mut() else {
                    let (format, bytes) = file.decode().map_err(MediaFault::fault)?;
                    cx.consume_fuel(1);
                    if matches!(format, "json" | "txt") {
                        return Ok(Step::Complete(document_publication(document_import(format, &bytes, input.snapshot).map_err(MediaFault::fault)?)));
                    }
                    let sampler = exchange::decode_surface(format, &bytes).and_then(|surface| SurfaceSampler::new(surface, input.snapshot)).map_err(|error| MediaFault::Exchange(error).fault())?;
                    self.sampler = Some(Box::new(sampler));
                    return Ok(Step::Progress { stage: IMPORT_STAGE, preview: SAMPLING[0] });
                };
                let budget = cx.fuel_remaining().saturating_sub(ELEVATION_MAX_SIDE as u64 + 1);
                if budget == 0 {
                    return Ok(Step::Pending { stage: IMPORT_STAGE, preview: SAMPLING[0] });
                }
                cx.consume_fuel(sampler.step(budget as usize) as u64);
                let (read, total) = sampler.progress();
                if !sampler.is_done() {
                    return Ok(Step::Progress { stage: IMPORT_STAGE, preview: SAMPLING[10 * read / total.max(1)] });
                }
                let sampler = self.sampler.take().map(|sampler| *sampler).ok_or_else(|| semio_framework_value::ValueError::invariant("terrain import lost its sampler"))?;
                let mut notices = Vec::new();
                let mutations = finish_import(sampler, input.snapshot, |found| notices = found).map_err(MediaFault::fault)?;
                let mut emit = Emit::mutations(mutations);
                emit.effects = notify(&notices, view);
                emit.effects.push(frame_terrain());
                Ok(Step::Complete(emit))
            }
            _ => Err(semio_framework_value::ValueError::invariant("terrain file work received another command").into()),
        }
    }
}

/// 🏭️ The job of every large terrain file: mesh and document import, ASCII Grid import and export.
pub(crate) struct TerrainFileJobFactory([ToolFactoryKey; 3]);

impl TerrainFileJobFactory {
    pub(crate) fn new(controller: &str) -> Self {
        Self([FILE_ACTION, EXPORT_ACTION, import_elevation::FILE_ACTION].map(|action| ToolFactoryKey::new(controller, action)))
    }

    pub(crate) fn proofs() -> Vec<semio_plugin::ArtifactBoundedFirstStepProof> {
        Self::bounded_first_step_tool_proofs()
    }

    semio_plugin::bounded_first_step_tool_proofs! {
        owner: App,
        owner_file: "✏️s/🔌️plugins/🌍️gis/🗿️artifacts/🏔️gisterrain/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🦀️.rs",
        controller: "s.gis.gisterrain@1/*#editor",
        artifact_schema: "gis.terrain",
        factory: "TerrainFileJobFactory",
        factory_type: TerrainFileJobFactory,
        contract: ToolExecutionContract::resumable(MAX_WIRE_BYTES, 32, 4096, MAX_OUTPUT_BYTES, 7_500, 64, 1),
        tools: ["importTerrainFile", "exportTerrainFile", "importElevationGridFile"]
    }
}

impl ToolJobFactory for TerrainFileJobFactory {
    type Payload = ArtifactRetainedCommandPayload<App>;
    type Job = ArtifactRetainedCommandJob<App>;

    fn keys(&self) -> &[ToolFactoryKey] {
        &self.0
    }

    fn payload_schema_id(&self) -> &str {
        "gis.terrain.file.tool-command.v1"
    }

    fn classification(&self) -> InteractiveJobClassification {
        InteractiveJobClassification::Migrated
    }

    fn execution_contract(&self) -> ToolExecutionContract {
        ToolExecutionContract::resumable(MAX_WIRE_BYTES, 32, 4096, MAX_OUTPUT_BYTES, 7_500, 64, 1)
    }

    semio_plugin::retained_command::retained_command_factory_admission!(maximum_raw_bytes: MAX_WIRE_BYTES, checkpoint_resume: false);
}

impl ArtifactOwnedToolJobFactory for TerrainFileJobFactory {
    type Owner = App;

    const TOOL_IDS: &'static [&'static str] = &[FILE_ACTION, EXPORT_ACTION, import_elevation::FILE_ACTION];
    const DOCUMENT_SCHEMA: &'static str = crate::GIS_3D_TERRAIN_SCHEMA;
    const PUBLICATION_CONTRACTS: &'static [ArtifactToolPublicationContract] = &[
        ArtifactToolPublicationContract { tool_id: FILE_ACTION, lanes: &[ArtifactToolPublicationLane::Artifact] },
        ArtifactToolPublicationContract { tool_id: EXPORT_ACTION, lanes: &[ArtifactToolPublicationLane::HostOnly] },
        ArtifactToolPublicationContract { tool_id: import_elevation::FILE_ACTION, lanes: &[ArtifactToolPublicationLane::Artifact] },
    ];
}
