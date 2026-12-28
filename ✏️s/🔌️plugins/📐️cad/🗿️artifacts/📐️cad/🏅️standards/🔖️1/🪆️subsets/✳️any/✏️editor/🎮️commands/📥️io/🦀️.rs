//! 📥️ CAD play app commands — the shell file round-trip: native/spatial import and the three export flavours.

use semio_s_artifact_cad_cad_config::{CadConfig, CadConfigMutation};
use semio_s_artifact_cad_cad_transform::cad_import_objects_emit;
use semio_s_artifact_cad_cad_kit::CadDispatchCtx;
use semio_s_artifact_cad_cad_kit::{cad_pane_camera_runtime, cad_solid_export_effect, cad_spatial_export_effect, collect_styled_pane_solids, export_spatial_json, publish_engagement, reset_document_effect, CadInteractionSnapshot, CadPlayView};
use semio_s_artifact_cad_cad_modes::{windows::config::cad_pane_from_view, windows::config::runtime_of};
use semio_s_artifact_cad_cad_mutations::CadMutation;
use semio_s_artifact_cad_cad_io::import_admission::{admit_cad_import, cad_import_losses, decode_cad_import, CadImportDecoded, CadImportFormat, CadImportRefusal};
use semio_s_artifact_cad_cad_io::{unwrap_spatial_load_payload, CadImportedObject, CadExportJob, CadExportStep, CadSolidExport};
use semio_s_artifact_cad_cad_model::{snapshot::cad_export_formats, snapshot::CadCamera, snapshot::cad_format_of_id, snapshot::CadExportFidelity, snapshot::CadPaneId, snapshot::CadSnapshot, snapshot::CAD_TESSELLATION_TOLERANCE};
use semio_ui_locale::{LocalizedLabel, Terminology, Locale};
use semio_s_artifact_cad_cad_model::geometry::CadStyling;
use semio_framework_value::DslValue;
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault, FaultCode, FaultOrigin, IconRenderExportItem};
use semio_framework_value_derive::{FromValue, ToValue};

#[path = "🏢️step-profile/🦀️.rs"]
mod step_profile;

#[path = "🗺️modelspace/🦀️.rs"]
pub mod modelspace;

//#region 🔖️ImportCadFile
pub mod import_cad_file {
    use super::*;

    #[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "import-cad-file")]
    pub struct ImportCadFile {
        pub name: String,
        pub payload: String,
    }

    /// 📥️ The ONE emission of every CAD import route — the inline command below and the paged picker job both end here: the objects of a geometry file land as ONE transaction on the composed model child
    /// of the pane (the shape pane without an addressed window, design §20.15), everything a model space file holds where the file places it; a whole CAD scene replaces
    /// the document through the host's `LoadDocument`, and the flag says so. Selecting the imported object is the host's follow-up
    /// `interactionSelect` — selection is framework-owned.
    pub fn import_value_emit(format: CadImportFormat, payload: &DslValue, pane: CadPaneId, doc: &ArtifactView<'_, CadSnapshot>, contributions_json: &str, axes: Option<(Locale, Terminology)>) -> Result<(Emit<CadMutation, CadConfigMutation>, bool), Fault> {
        match decode_cad_import(format, payload).map_err(|refusal| refusal.fault())? {
            CadImportDecoded::Objects(imported) => import_objects_emit(format, imported, pane, doc, contributions_json, axes).map(|emit| (emit, false)),
            CadImportDecoded::Document(value) => {
                let unwrapped = unwrap_spatial_load_payload(&value).unwrap_or(value);
                match unwrapped.get("schema").and_then(DslValue::as_str) {
                    Some("spatial.modelspace") => {
                        let (mut emit, leftovers) = modelspace::modelspace_import(&unwrapped, doc)?;
                        if let Some(message) = axes.and_then(|(locale, terminology)| leftovers.notice(locale, terminology)) {
                            emit.effects.push(semio_framework::kernel::Effect::Notify { message });
                        }
                        return Ok((emit, false));
                    }
                    Some("spatial.model") => return Err(Fault::new(FaultOrigin::App, FaultCode::new(CadImportRefusal::UNREADABLE_CODE), "A single spatial model carries no model space: import a spatial model space file.").with_param("format", "spatial JSON")),
                    _ => {}
                }
                let scene = <CadSnapshot as semio_framework_value::FromValue>::from_value(unwrapped).ok();
                let scene = scene.ok_or_else(|| CadImportRefusal::Unreadable(format).fault())?;
                Ok((Emit { effects: vec![reset_document_effect(&scene)], ..Default::default() }, true))
            }
        }
    }

    /// 🧊️ The objects of a geometry file as ONE transaction on the composed model child of `pane`, with a notice for each loss in the viewer's language.
    pub fn import_objects_emit(format: CadImportFormat, mut imported: Vec<CadImportedObject>, pane: CadPaneId, doc: &ArtifactView<'_, CadSnapshot>, contributions_json: &str, axes: Option<(Locale, Terminology)>) -> Result<Emit<CadMutation, CadConfigMutation>, Fault> {
        step_profile::classify_imported_objects(format, pane, contributions_json, &mut imported);
        let losses = cad_import_losses(format, &imported);
        let mut emit = cad_import_objects_emit(doc, pane, "importCadFile", imported)?;
        if emit.child_preparations.is_empty() {
            return Err(Fault::new(FaultOrigin::App, FaultCode::new("cad.import.object-refused"), "the addressed pane composes no model child or already holds the object's id"));
        }
        if let Some((locale, terminology)) = axes {
            emit.effects.extend(losses.into_iter().map(|(en, de)| semio_framework::kernel::Effect::Notify { message: LocalizedLabel::native(&en, &de).resolve(terminology, locale).to_string() }));
        }
        Ok(emit)
    }

    /// 📥️ The inline command: a small file whose name and text or data-URL payload ride in the command itself — what an agent or a script sends. The chooser never uses it: a picked file travels the paged original-media route and ends in [`import_value_emit`] too.
    pub fn handle(payload: &ImportCadFile, doc: &ArtifactView<'_, CadSnapshot>, cfg: &ConfigView<'_, CadConfig>, ctx: &mut CadDispatchCtx) -> Result<Emit<CadMutation, CadConfigMutation>, Fault> {
        let mut runtime = runtime_of(cfg, &ctx.window_transient);
        let format = admit_cad_import(&payload.name, payload.payload.len()).map_err(|refusal| refusal.fault())?;
        let pane = ctx.view_state.as_ref().and_then(|view| cad_pane_from_view(view).ok()).unwrap_or(CadPaneId::Shape);
        let axes = ctx.view_state.as_ref().map(|view| (view.locale, view.terminology));
        let (emit, replaced) = import_value_emit(format, &DslValue::String(payload.payload.clone()), pane, doc, &cfg.snapshot.contributions_json, axes)?;
        if replaced {
            runtime.engagement_session = None;
            publish_engagement(&runtime, ctx);
        }
        Ok(emit)
    }
}
//#endregion 🔖️ImportCadFile

//#region 🔖️SaveSelected
pub mod save_selected {
    use super::*;

    #[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "save-selected")]
    pub struct SaveSelected {}

    pub fn handle(_payload: &SaveSelected, doc: &ArtifactView<'_, CadSnapshot>, cfg: &ConfigView<'_, CadConfig>, ctx: &mut CadDispatchCtx) -> Result<Emit<CadMutation, CadConfigMutation>, Fault> {
        let pane = cad_pane_from_view(ctx.view_state.as_ref().ok_or_else(|| Fault::from("cad.window.invalid: selected export has no host view context"))?)?;
        let view = CadPlayView::of(doc.snapshot, &doc.children, runtime_of(cfg, &ctx.window_transient), ctx.interaction.clone());
        let export = export_spatial_json(&view, &doc.children, "selected", Some(pane))?;
        if export.get("models").and_then(semio_framework_value::DslValue::as_array).is_none_or(|models| models.is_empty()) {
            return Err(Fault::new(FaultOrigin::App, FaultCode::new("cad.export.empty-selection"), "nothing in the addressed pane is selected"));
        }
        Ok(Emit::effect(cad_spatial_export_effect(&export, "cad.selected.spatial.json")))
    }
}
//#endregion 🔖️SaveSelected

//#region 🔖️StagedExport
/// 🎬️ A geometry export decided but not yet written: its solids, and whom to tell what the file does not keep.
pub struct CadStagedExport {
    job: CadExportJob,
    notices: Option<(&'static str, &'static str, Terminology, Locale)>,
    drawing: Option<(String, CadCamera)>,
}

/// 🧭️ What an export command decided: an emit ready now, or solids still to be written turn by turn.
pub enum CadExportPlan {
    Ready(Emit<CadMutation, CadConfigMutation>),
    Staged(CadStagedExport),
}

impl CadStagedExport {
    /// 👣️ One turn of the writer: `Ok(None)` while work remains, then the download and its notices.
    pub fn step(&mut self) -> Result<Option<Emit<CadMutation, CadConfigMutation>>, Fault> {
        match self.job.step() {
            CadExportStep::Working { .. } => Ok(None),
            CadExportStep::Empty => Err(empty_export()),
            CadExportStep::Complete(mut export) => {
                let download = match &self.drawing {
                    Some((stem, camera)) => {
                        let glb = match &export.data {
                            DslValue::String(glb) if glb.len() <= DRAWING_SOURCE_MAXIMUM_BYTES => glb,
                            _ => return Err(Fault::new(FaultOrigin::App, FaultCode::new("cad.export.drawing-too-large"), "the model is too large for one line drawing")),
                        };
                        let filename = format!("{stem}.svg");
                        let effect = semio_framework::kernel::Effect::IconRenderExport { items: vec![IconRenderExportItem { filename: filename.clone(), request: cad_drawing_request(glb, camera) }] };
                        export.filename = filename;
                        export.fidelity = CadExportFidelity::Drawing;
                        Some(effect)
                    }
                    None => None,
                };
                let notices = self.notices.map(|(en, de, terminology, locale)| export_notices(&export, en, de, terminology, locale)).unwrap_or_default();
                let mut effects = vec![download.unwrap_or_else(|| cad_solid_export_effect(export))];
                effects.extend(notices.into_iter().map(|message| semio_framework::kernel::Effect::Notify { message }));
                Ok(Some(Emit { effects, ..Default::default() }))
            }
        }
    }
}

/// 📏️ The most base64 bytes of model the host's drawing route is handed; it keeps 16 MiB of inline source.
const DRAWING_SOURCE_MAXIMUM_BYTES: usize = 16 * 1024 * 1024;

/// 🖊️ The host request drawing `glb` (base64, the pane's solids) as the window camera sees them: visible edges solid, hidden edges beside them, framed to fit. The host stands the Y-up container back into the model's Z-up.
pub fn cad_drawing_request(glb: &str, camera: &CadCamera) -> DslValue {
    let view: [f64; 3] = std::array::from_fn(|axis| camera.target[axis] - camera.position[axis]);
    let up = if view[0].abs() + view[1].abs() <= 1e-9 * view[2].abs() { "[0,1,0]" } else { "[0,0,1]" };
    let vector = |[x, y, z]: [f64; 3]| format!("[{x},{y},{z}]");
    let request = format!(
        r##"{{"assetUrl":"data:model/gltf-binary;base64,{glb}","format":"svg","width":1600,"height":1200,"camera":{{"position":{},"target":{},"zoom":{},"fov":{},"up":{up},"projection":"orthographic"}},"fit":{{"enabled":true,"padding":0.05}},"drawing":{{"background":false,"fill":false,"visibleLines":true,"hiddenLines":true,"outlineLines":true,"visibleColor":"#000000","hiddenColor":"#777777","outlineColor":"#000000","visibleWidth":1,"hiddenWidth":0.5,"outlineWidth":1.5}}}}"##,
        vector(camera.position),
        vector(camera.target),
        if camera.zoom > 0.0 { camera.zoom } else { 1.0 },
        camera.fov.clamp(1.0, 179.0),
    );
    semio_framework_pack_json::parse(&request, semio_framework_pack_json::JsonMemberPolicy::Reject).map_or(DslValue::Null, |value| semio_framework_pack_json::to_dsl_value(&value))
}

/// 🗂️ `solids` with each layer id replaced by the layer's name, which is what a written file carries.
fn named_layers<H>(mut solids: Vec<(H, CadStyling)>, document: &CadSnapshot) -> Vec<(H, CadStyling)> {
    for (_, styling) in &mut solids {
        if let Some(layer) = styling.layer.as_ref().and_then(|id| document.layers.iter().find(|layer| &layer.id == id)) {
            styling.layer = Some(layer.name.clone());
        }
    }
    solids
}

fn empty_export() -> Fault {
    Fault::new(FaultOrigin::App, FaultCode::new("cad.export.empty-pane"), "The current pane has no solid to export.")
}

/// 🚿️ Runs a plan to its end in one call — what a caller without turns (an agent's inline command, a test) does.
pub fn drain_export(plan: CadExportPlan) -> Result<Emit<CadMutation, CadConfigMutation>, Fault> {
    match plan {
        CadExportPlan::Ready(emit) => Ok(emit),
        CadExportPlan::Staged(mut staged) => loop {
            if let Some(emit) = staged.step()? {
                return Ok(emit);
            }
        },
    }
}
//#endregion 🔖️StagedExport

//#region 🔖️SaveInPlay
pub mod save_in_play {
    use super::*;

    #[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "save-in-play")]
    pub struct SaveInPlay {}

    /// 🧭️ The whole model space as STEP, or as spatial JSON when no object has a solid.
    pub fn plan(doc: &ArtifactView<'_, CadSnapshot>, cfg: &ConfigView<'_, CadConfig>, ctx: &mut CadDispatchCtx) -> Result<CadExportPlan, Fault> {
        let view = CadPlayView::of(doc.snapshot, &doc.children, runtime_of(cfg, &ctx.window_transient), CadInteractionSnapshot::default());
        let job = CadExportJob::collect(|kernel| CadPaneId::all().into_iter().flat_map(|pane| collect_styled_pane_solids(kernel, &view, pane)).collect(), "step", "cad.modelspace");
        Ok(match job {
            Some(job) => CadExportPlan::Staged(CadStagedExport { job, notices: None, drawing: None }),
            None => CadExportPlan::Ready(Emit::effect(cad_spatial_export_effect(&export_spatial_json(&view, &doc.children, "modelspace", None)?, "cad.modelspace.spatial.json"))),
        })
    }

    pub fn handle(_payload: &SaveInPlay, doc: &ArtifactView<'_, CadSnapshot>, cfg: &ConfigView<'_, CadConfig>, ctx: &mut CadDispatchCtx) -> Result<Emit<CadMutation, CadConfigMutation>, Fault> {
        drain_export(plan(doc, cfg, ctx)?)
    }
}
//#endregion 🔖️SaveInPlay

//#region 🔖️ExportNotices
/// 📏️ The extensions whose files state no length unit.
const UNITLESS_EXTENSIONS: [&str; 5] = ["obj", "stl", "ply", "dxf", "dwg"];

/// 📣️ What the written file does not keep of the model, in the viewer's language: triangulation, picture-only output, the unit and curves left out.
pub fn export_notices(export: &CadSolidExport, label_en: &str, label_de: &str, terminology: Terminology, locale: Locale) -> Vec<String> {
    let mut notices = Vec::new();
    let mut say = |en: String, de: String| notices.push(LocalizedLabel::native(&en, &de).resolve(terminology, locale).to_string());
    match export.fidelity {
        CadExportFidelity::Exact => {}
        CadExportFidelity::Tessellated => say(
            format!("{label_en}: exact surfaces were written as triangles within {CAD_TESSELLATION_TOLERANCE} m."),
            format!("{label_de}: Exakte Flächen wurden als Dreiecke mit höchstens {} m Abweichung geschrieben.", CAD_TESSELLATION_TOLERANCE.to_string().replace('.', ",")),
        ),
        CadExportFidelity::Drawing => say(format!("{label_en}: the file is a line drawing of this view and holds no solids."), format!("{label_de}: Die Datei ist eine Strichzeichnung dieser Ansicht und enthält keine Körper.")),
        CadExportFidelity::Picture => say(format!("{label_en}: the file is a picture of the model and holds no geometry."), format!("{label_de}: Die Datei ist ein Bild des Modells und enthält keine Geometrie.")),
    }
    if export.filename.rsplit_once('.').is_some_and(|(_, extension)| UNITLESS_EXTENSIONS.contains(&extension)) {
        say(format!("{label_en}: the file states no unit; its numbers are metres."), format!("{label_de}: Die Datei nennt keine Einheit; ihre Zahlen sind Meter."));
    }
    if export.filename.ends_with(".ifc") {
        say(format!("{label_en}: solids are written as building element proxies; typologies and properties are not."), format!("{label_de}: Körper werden als Bauteil-Platzhalter geschrieben; Typologien und Eigenschaften nicht."));
    }
    if export.omitted_curves > 0 {
        let count = export.omitted_curves;
        say(format!("{count} curve(s) are not in the file: {label_en} holds no curves. Export STEP to keep them."), format!("{count} Kurve(n) fehlen in der Datei: {label_de} enthält keine Kurven. STEP exportieren, um sie zu behalten."));
    }
    notices
}
//#endregion 🔖️ExportNotices

//#region 🔖️SaveCurrent
pub mod save_current {
    use super::*;

    #[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "save-current")]
    pub struct SaveCurrent {
        pub format: Option<String>,
    }

    /// 🧭️ The chosen format: spatial JSON as a full copy of the document at once, every geometry format the current pane turn by turn.
    pub fn plan(payload: &SaveCurrent, doc: &ArtifactView<'_, CadSnapshot>, cfg: &ConfigView<'_, CadConfig>, ctx: &mut CadDispatchCtx) -> Result<CadExportPlan, Fault> {
        if payload.format.as_deref() == Some("pdf") {
            return Err(Fault::new(FaultOrigin::App, FaultCode::new("cad.export.pdf-unavailable"), "PDF export is not available; export SVG and print it to PDF"));
        }
        let format = match payload.format.as_deref() {
            None => cad_export_formats().next(),
            Some(id) => cad_format_of_id(id).filter(|format| format.export.is_some()),
        };
        let format = format.ok_or_else(|| {
            let id = payload.format.as_deref().unwrap_or_default();
            Fault::new(FaultOrigin::App, FaultCode::new("cad.export.unknown-format"), format!("the export format {id:?} is not one of the offered CAD export formats")).with_param("format", id)
        })?;
        let pane = cad_pane_from_view(ctx.view_state.as_ref().ok_or_else(|| Fault::from("cad.window.invalid: current export has no host view context"))?)?;
        let view = CadPlayView::of(doc.snapshot, &doc.children, runtime_of(cfg, &ctx.window_transient), CadInteractionSnapshot::default());
        let stem = format!("cad-{}", pane.model_definition_id().replace('.', "-"));
        if format.id == "json" {
            let export = export_spatial_json(&view, &doc.children, "modelspace", None)?;
            return Ok(CadExportPlan::Ready(Emit::effect(cad_spatial_export_effect(&export, "cad.modelspace.spatial.json"))));
        }
        let drawing = (format.export == Some(CadExportFidelity::Drawing)).then(|| (stem.clone(), cad_pane_camera_runtime(&view.runtime, pane).clone()));
        let written = if drawing.is_some() { "glb" } else { format.id };
        let job = CadExportJob::collect(|kernel| named_layers(collect_styled_pane_solids(kernel, &view, pane), doc.snapshot), written, &stem).ok_or_else(empty_export)?;
        let notices = ctx.view_state.as_ref().map(|view_state| (format.label_en, format.label_de, view_state.terminology, view_state.locale));
        Ok(CadExportPlan::Staged(CadStagedExport { job, notices, drawing }))
    }

    pub fn handle(payload: &SaveCurrent, doc: &ArtifactView<'_, CadSnapshot>, cfg: &ConfigView<'_, CadConfig>, ctx: &mut CadDispatchCtx) -> Result<Emit<CadMutation, CadConfigMutation>, Fault> {
        drain_export(plan(payload, doc, cfg, ctx)?)
    }
}
//#endregion 🔖️SaveCurrent

//#region 🔖️LoadRawRequest
pub mod load_raw_request {
    use super::*;

    #[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "load-raw-request")]
    pub struct LoadRawRequest {}

    /// 📂️ The chooser is issued by the command's retained work (`CadImportPickerWork`): the paged original-media picker needs the operation's own document identity, which a synchronous reducer does not hold. A reducer that is asked for it refuses by name instead of opening an unbounded chooser.
    pub fn handle(_payload: &LoadRawRequest, _doc: &ArtifactView<'_, CadSnapshot>, _cfg: &ConfigView<'_, CadConfig>, _ctx: &mut CadDispatchCtx) -> Result<Emit<CadMutation, CadConfigMutation>, Fault> {
        Err(Fault::new(FaultOrigin::App, FaultCode::new("cad.import.picker-unissued"), "the CAD file chooser is issued by the retained loadRawRequest work, never by a synchronous reducer"))
    }
}
//#endregion 🔖️LoadRawRequest

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
