//! 📥️ CAD play app commands — the shell file round-trip: native/spatial import and the three export flavours.

use semio_s_artifact_cad_cad_config::{CadConfig, CadConfigMutation};
use semio_s_artifact_cad_cad_transform::cad_import_object_emit;
use semio_s_artifact_cad_cad_kit::CadDispatchCtx;
use semio_s_artifact_cad_cad_kit::{cad_solid_export_effect, cad_spatial_export_effect, export_solid_for_pane, export_solid_modelspace, export_spatial_json, publish_engagement, reset_document_effect, CadInteractionSnapshot, CadPlayView};
use semio_s_artifact_cad_cad_modes::{windows::config::cad_pane_from_view, windows::config::runtime_of};
use semio_s_artifact_cad_cad_mutations::CadMutation;
use semio_s_artifact_cad_cad_io::import_admission::{admit_cad_import, decode_cad_import, CadImportDecoded, CadImportFormat, CadImportRefusal};
use semio_s_artifact_cad_cad_io::{unwrap_spatial_load_payload, CadSolidExport};
use semio_s_artifact_cad_cad_model::{snapshot::cad_export_formats, snapshot::cad_format_of_id, snapshot::CadExportFidelity, snapshot::CadPaneId, snapshot::CadSnapshot, snapshot::CAD_TESSELLATION_TOLERANCE};
use semio_ui_locale::{LocalizedLabel, Terminology, Locale};
use semio_framework_value::DslValue;
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault, FaultCode, FaultOrigin};
use semio_framework_value_derive::{FromValue, ToValue};

//#region 🔖️ImportCadFile
pub mod import_cad_file {
    use super::*;

    #[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "import-cad-file")]
    pub struct ImportCadFile {
        pub name: String,
        pub payload: String,
    }

    /// 📥️ The ONE emission of every CAD import route — the inline command below and the paged picker job both end here: a single object file (STEP, OBJ, STL, GLB) lands as ONE `insert-element` transaction on the composed model child
    /// of the pane (the shape pane without an addressed window, design §20.15); a whole spatial scene or drawing replaces
    /// the document through the host's `LoadDocument`, and the flag says so. Selecting the imported object is the host's follow-up
    /// `interactionSelect` — selection is framework-owned.
    pub fn import_value_emit(format: CadImportFormat, payload: &DslValue, pane: CadPaneId, doc: &ArtifactView<'_, CadSnapshot>) -> Result<(Emit<CadMutation, CadConfigMutation>, bool), Fault> {
        match decode_cad_import(format, payload).map_err(|refusal| refusal.fault())? {
            CadImportDecoded::Object(imported) => {
                let emit = cad_import_object_emit(doc, pane, "importCadFile", imported)?;
                if emit.child_preparations.is_empty() {
                    return Err(Fault::new(FaultOrigin::App, FaultCode::new("cad.import.object-refused"), "the addressed pane composes no model child or already holds the object's id"));
                }
                Ok((emit, false))
            }
            CadImportDecoded::Document(value) => {
                let unwrapped = unwrap_spatial_load_payload(&value).unwrap_or(value);
                if matches!(unwrapped.get("schema").and_then(DslValue::as_str), Some("spatial.modelspace" | "spatial.model")) {
                    return Err(Fault::new(FaultOrigin::App, FaultCode::new(CadImportRefusal::UNREADABLE_CODE), "This spatial document needs an archive-capable import route to preserve its model and topology."));
                }
                let scene = <CadSnapshot as semio_framework_value::FromValue>::from_value(unwrapped).ok();
                let scene = scene.ok_or_else(|| CadImportRefusal::Unreadable(format).fault())?;
                Ok((Emit { effects: vec![reset_document_effect(&scene)], ..Default::default() }, true))
            }
        }
    }

    /// 📥️ The inline command: a small file whose name and text or data-URL payload ride in the command itself — what an agent or a script sends. The chooser never uses it: a picked file travels the paged original-media route and ends in [`import_value_emit`] too.
    pub fn handle(payload: &ImportCadFile, doc: &ArtifactView<'_, CadSnapshot>, cfg: &ConfigView<'_, CadConfig>, ctx: &mut CadDispatchCtx) -> Result<Emit<CadMutation, CadConfigMutation>, Fault> {
        let mut runtime = runtime_of(cfg, &ctx.window_transient);
        let format = admit_cad_import(&payload.name, payload.payload.len()).map_err(|refusal| refusal.fault())?;
        let pane = ctx.view_state.as_ref().and_then(|view| cad_pane_from_view(view).ok()).unwrap_or(CadPaneId::Shape);
        let (emit, replaced) = import_value_emit(format, &DslValue::String(payload.payload.clone()), pane, doc)?;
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
        Ok(Emit::effect(cad_spatial_export_effect(&export, "cad.selected.spatial.json")))
    }
}
//#endregion 🔖️SaveSelected

//#region 🔖️SaveInPlay
pub mod save_in_play {
    use super::*;

    #[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "save-in-play")]
    pub struct SaveInPlay {}

    pub fn handle(_payload: &SaveInPlay, doc: &ArtifactView<'_, CadSnapshot>, cfg: &ConfigView<'_, CadConfig>, ctx: &mut CadDispatchCtx) -> Result<Emit<CadMutation, CadConfigMutation>, Fault> {
        let view = CadPlayView::of(doc.snapshot, &doc.children, runtime_of(cfg, &ctx.window_transient), CadInteractionSnapshot::default());
        let effect = match export_solid_modelspace(&view, "step") {
            Some(export) => cad_solid_export_effect(export),
            None => cad_spatial_export_effect(&export_spatial_json(&view, &doc.children, "modelspace", None)?, "cad.modelspace.spatial.json"),
        };
        Ok(Emit::effect(effect))
    }
}
//#endregion 🔖️SaveInPlay

//#region 🔖️ExportNotices
/// 📣️ What the written file does not keep of the model, in the viewer's language: triangulation, picture-only output and curves left out.
pub fn export_notices(export: &CadSolidExport, label_en: &str, label_de: &str, terminology: Terminology, locale: Locale) -> Vec<String> {
    let mut notices = Vec::new();
    let mut say = |en: String, de: String| notices.push(LocalizedLabel::native(&en, &de).resolve(terminology, locale).to_string());
    match export.fidelity {
        CadExportFidelity::Exact => {}
        CadExportFidelity::Tessellated => say(
            format!("{label_en}: exact surfaces were written as triangles within {CAD_TESSELLATION_TOLERANCE} model units."),
            format!("{label_de}: Exakte Flächen wurden als Dreiecke mit höchstens {CAD_TESSELLATION_TOLERANCE} Modelleinheiten Abweichung geschrieben."),
        ),
        CadExportFidelity::Picture => say(format!("{label_en}: the file is a picture of the model and holds no geometry."), format!("{label_de}: Die Datei ist ein Bild des Modells und enthält keine Geometrie.")),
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

    pub fn handle(payload: &SaveCurrent, doc: &ArtifactView<'_, CadSnapshot>, cfg: &ConfigView<'_, CadConfig>, ctx: &mut CadDispatchCtx) -> Result<Emit<CadMutation, CadConfigMutation>, Fault> {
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
        if format.id == "json" {
            let export = export_spatial_json(&view, &doc.children, "current", Some(pane))?;
            return Ok(Emit::effect(cad_spatial_export_effect(&export, &format!("cad-{}.spatial.json", pane.model_definition_id().replace('.', "-")))));
        }
        let export = export_solid_for_pane(&view, pane, format.id).ok_or_else(|| Fault::new(FaultOrigin::App, FaultCode::new("cad.export.empty-pane"), "The current pane has no solid to export."))?;
        let mut effects = Vec::new();
        if let Some(view_state) = ctx.view_state.as_ref() {
            effects.extend(export_notices(&export, format.label_en, format.label_de, view_state.terminology, view_state.locale).into_iter().map(|message| semio_framework::kernel::Effect::Notify { message }));
        }
        effects.insert(0, cad_solid_export_effect(export));
        Ok(Emit { effects, ..Default::default() })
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
