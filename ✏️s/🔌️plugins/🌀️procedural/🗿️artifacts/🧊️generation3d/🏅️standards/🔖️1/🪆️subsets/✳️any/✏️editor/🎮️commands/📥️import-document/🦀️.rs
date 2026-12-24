//! 📥️ Generation3d play app commands command — `import-document`: the verb the shell dispatches with the
//! file picked by `📂️import-document-request`. The host's chunked inbound lane is reassembled by the
//! framework before this action runs (`semio_framework::kernel::ImportStaging`, admitted in the SDK's
//! `dispatch_action`), so the action decodes ONE whole `{ name, payload }` and stages nothing itself.
//!
//! 🐛️ Until ticket 26/09/09/PROCEDURAL-3D-END-TO-END's io-surface lane the nine import leaves were
//! round-trip tested and unreachable from any command, menu or button
//! (`📓️audit-user-journey-gaps-2026-09-13.md` §6, P0 #1).
//!
//! 🧬️ Importing REPLACES the whole document, and it does so the way `🎨️set-active-example` does: as the artifact's
//! load effect (`reset_generation3d_document_effect`, an `Effect::LoadDocument` outside undo history). A natural-file
//! import is the load/genesis path, never a mutation row diffed between the old and the imported document.
//!
//! 📷️ The camera and the selected generation ride the CONFIG lane (`config_load_mutations`), exactly as an example switch
//! does: one concrete config leaf per field the loaded document changes.
//!
//! ⏳️ Progress and cancellation belong to the transfer: the shell reports chunk progress and cancels
//! between chunks as a Tasks-window task (`dispatchOpenedFiles`, `🛠️ShellHelpers/🟦️.tsx`), and a
//! cancelled pick's unfinished run gives its framework staging slot to the next pick.
//!
//! @see ../../../🚪️io/🦀️.rs — `document_io::import_document_bytes`, the composition point this calls.
//! @see ../🎨️set/🦀️.rs — the same whole-document replacement, from a bundled example.
#![allow(clippy::result_large_err)]

use semio_s_artifact_procedural_3d_editor_commands::set_active_example::config_load_mutations;
use semio_s_artifact_procedural_3d_editor_config::Generation3dConfig;
use semio_s_artifact_procedural_3d_editor_config::Generation3dConfigMutation;
use semio_s_artifact_procedural_3d_io::document_io;
use semio_s_artifact_procedural_3d_mutations::Generation3dMutation;

use semio_s_artifact_procedural_3d_model::snapshot::Generation3dSnapshot;
use semio_os_flow::FlowEvalSession;
use semio_plugin::{ArtifactView, ConfigView, Effect, Emit, Fault, FaultCode, FaultOrigin, ViewModel};
use semio_framework_value_derive::{FromValue, ToValue};

//#region 📏️Bounds
/// 🎒️ Real bound for one Artifact-lane edit: the 8 built-in example DSLs top out around 1.6 KB of text
/// (`📚️examples/*/🖼️assets/*/🗣️.dsl.semio`), and `setActiveExample`'s full-fixture replacement is the
/// single largest Artifact mutation any of the 27 tools ever emits — 64 KiB stays a real ceiling, not a
/// rubber stamp, for every example plus ordinary interactive graph edits.
pub const GENERATION3D_ARTIFACT_STORE_MAXIMUM_BYTES: usize = 65_536;

/// 📏️ Largest payload ONE import may carry.
///
/// 🧾️ Derived, never a literal: an imported file is planted in the graph as an `InputNote`'s text
/// (`mesh_bridge::import_document`), so the whole payload has to fit ONE Artifact-lane edit —
/// `GENERATION3D_ARTIFACT_STORE_MAXIMUM_BYTES`. A payload past it is refused by name before anything
/// is decoded, rather than by the store after the graph was rebuilt.
pub const GENERATION3D_IMPORT_TOTAL_BYTES: usize = GENERATION3D_ARTIFACT_STORE_MAXIMUM_BYTES;

/// 🏷️ The stable code of the one size refusal (`🧫️fixtures/🚪️io/🗿️artifact-surface.json` `faultCodes.capacity`).
pub const GENERATION3D_IMPORT_CAPACITY_CODE: &str = "generation3d-import-capacity";
//#endregion 📏️Bounds

#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "import-document")]
#[value(rename_all = "camelCase")]
pub struct ImportDocument {
    pub name: String,
    pub payload: String,
    pub widget_id: Option<String>,
    pub channel: Option<String>,
    pub texture_id: Option<String>,

}

fn import_fault(code: &str, message: impl Into<String>) -> Fault {
    Fault::new(FaultOrigin::App, FaultCode::new(code), message.into())
}

/// 📏️ Admits one whole payload against [`GENERATION3D_IMPORT_TOTAL_BYTES`] — a refusal is typed and named,
/// never a truncation.
pub fn admit_payload(payload: &str) -> Result<(), Fault> {
    if payload.len() > GENERATION3D_IMPORT_TOTAL_BYTES {
        return Err(import_fault(GENERATION3D_IMPORT_CAPACITY_CODE, format!("an imported file of {} bytes exceeds one artifact-lane edit ({GENERATION3D_IMPORT_TOTAL_BYTES} bytes)", payload.len())));
    }
    Ok(())
}

/// 📥️ Admits the whole payload and replaces the document with what it holds.
pub fn emit(payload: &ImportDocument, doc: &ArtifactView<'_, Generation3dSnapshot>, cfg: &ConfigView<'_, Generation3dConfig>) -> Result<Emit<Generation3dMutation, Generation3dConfigMutation>, Fault> {
    emit_with_replacement_unserved(payload, doc, cfg, |_| Vec::new()).map(|(emit, _)| emit)
}

/// 🪟️ Describes the decoded replacement's unserved node kinds while the graph is still owned by the import.
pub fn emit_with_replacement_unserved(
    payload: &ImportDocument,
    doc: &ArtifactView<'_, Generation3dSnapshot>,
    cfg: &ConfigView<'_, Generation3dConfig>,
    unserved_of: impl FnOnce(&Generation3dSnapshot) -> Vec<String>,
) -> Result<(Emit<Generation3dMutation, Generation3dConfigMutation>, Option<Vec<String>>), Fault> {
    admit_payload(&payload.payload)?;
    match (&payload.widget_id, &payload.channel, &payload.texture_id) {
        (None, None, None) => apply_complete_payload(&payload.name, &payload.payload, cfg, unserved_of),
        (Some(widget), Some(channel), Some(texture)) => {
            let (id, channel, text) = semio_s_artifact_procedural_3d_set_widget_input::mesh_source_text(&doc.snapshot.host_snapshot, widget, channel).map_err(Fault::from)?;
            let edited = semio_s_artifact_procedural_3d_set_widget_input::import_mesh_texture(&text, texture, &payload.payload).map_err(Fault::from)?;
            let artifact_mutations = if edited == text { Vec::new() } else { vec![semio_s_artifact_procedural_3d_mut_widgets::change_widget_input::change_widget_input(&id, &channel, semio_s_artifact_procedural_3d_mut_widgets::change_widget_input::WidgetInputValue::Text(edited))] };
            Ok((Emit { artifact_mutations, ..Default::default() }, None))
        }
        _ => Err(Fault::from("Choose a complete texture target")),
    }
}

/// 📥️ Decodes one whole payload and replaces the document with what it holds.
///
/// 🚨️ Bytes that are not the format their name claims are a TYPED fault carrying why. They are never
/// an empty document reported as success — the exact failure mode ticket
/// 26/09/09/PROCEDURAL-3D-END-TO-END removed from the leaves themselves
/// (`📓️io-codecs-2026-09-09.md` §1), which a silent `Ok(Emit::default())` here would have
/// reintroduced one layer up.
fn apply_complete_payload(
    name: &str,
    payload: &str,
    cfg: &ConfigView<'_, Generation3dConfig>,
    unserved_of: impl FnOnce(&Generation3dSnapshot) -> Vec<String>,
) -> Result<(Emit<Generation3dMutation, Generation3dConfigMutation>, Option<Vec<String>>), Fault> {
    let imported = document_io::import_document(name, payload).map_err(|error| import_fault("generation3d.io.import", error.to_string()))?;
    let unserved = unserved_of(&imported);
    let effect = semio_s_artifact_procedural_3d_editor_commands::set_active_example::reset_generation3d_document_effect(&imported);
    let config_mutations = config_load_mutations(cfg.snapshot, &imported.host_snapshot.camera, imported.generation.selected_generation_id.clone());
    imported.retire_cold();
    Ok((Emit { effects: vec![effect], config_mutations, ..Default::default() }, Some(unserved)))
}

/// 🧵️ The session-free entry point: the import needs no evaluation session, only the document and its config.
pub fn handle(
    payload: &ImportDocument,
    doc: &ArtifactView<'_, Generation3dSnapshot>,
    cfg: &ConfigView<'_, Generation3dConfig>,
    _session: &mut FlowEvalSession,
) -> Result<Emit<Generation3dMutation, Generation3dConfigMutation>, Fault> {
    emit(payload, doc, cfg)
}

/// 📣️ Says in the viewer's language what the picked file held that the document did not take over.
pub fn notices(payload: &ImportDocument, view: Option<&ViewModel>) -> Vec<Effect> {
    let Some(view) = view.filter(|_| payload.widget_id.is_none()) else { return Vec::new() };
    let diagnostics = document_io::import_row_for_name(&payload.name).and_then(|row| document_io::import_diagnostics(row.id, &document_io::import_payload_bytes(&payload.payload)?));
    diagnostics.unwrap_or_default().into_iter().map(|diagnostic| Effect::Notify { message: diagnostic.label.resolve(view.terminology, view.locale).to_string() }).collect()
}

//#region 🧪️Tests
#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
//#endregion 🧪️Tests
