//! 📤️ Sequence play app commands — files in and out: `exportSequence` answers a `DownloadMediaExport`, `loadSequenceRequest` a `RequestFileOpen` the shell answers with
//! `importSequenceFile`, which replaces the sequence as one undoable edit of the flow child. Every loss is announced; the formats live in `🚪️io/🔀️exchange`.

use crate::editor::sequence::edit_rules;
use crate::editor::sequence::editor_vocabulary::{sequence_child_leaves_emit, sequence_fault, sequence_host_snapshot_from_children};
use crate::mutations::SequenceMutation;
use crate::standards::v1::subsets::any::io::exchange::{export_file, import_file, ExportedFile, Format, Loss};
use crate::{SequenceHostSnapshot, SequenceSnapshot, SequenceWorkingScene};
use semio_framework::kernel::Effect;
use semio_framework_value::DslValue;
use semio_framework_value_derive::{FromValue, ToValue};
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault, NoConfig, NoConfigMutation};
use semio_s_artifact_stdio_semio_flow::schema::mutations::{self as flow_mutations, SemioFlowMutation};

/// 📦️ The file-open request id the shell echoes back on `importSequenceFile`.
pub const SEQUENCE_FILE_OPEN_REQUEST: u64 = 1_302;
/// 📏️ The largest file the picker or a drop hands over.
pub const SEQUENCE_FILE_RAW_BYTES: u32 = 48 * 1024;
/// 🧮️ The largest payload string: the raw ceiling as a base64 data url.
pub const SEQUENCE_FILE_BYTES: usize = (SEQUENCE_FILE_RAW_BYTES as usize).div_ceil(3) * 4 + 256;
/// 🎒️ The most steps and the most edges an imported file may hold.
pub const SEQUENCE_FILE_MAXIMUM_ITEMS: usize = 256;
/// 📎️ The extensions a file picker or a drop may hand to the import.
pub const SEQUENCE_IMPORT_EXTENSIONS: [&str; 6] = [".csv", ".tsv", ".xlsx", ".md", ".json", ".txt"];

/// 📥️ The file the shell opened — raw text, or a `data:…;base64,…` url — as bytes.
pub fn opened_file_bytes(payload: &str) -> Result<Vec<u8>, Fault> {
    let Some(rest) = payload.strip_prefix("data:") else { return Ok(payload.as_bytes().to_vec()) };
    let (header, body) = rest.split_once(',').ok_or_else(|| sequence_fault("sequence.exchange.unreadable", "data url without a payload"))?;
    if header.ends_with(";base64") {
        base64_codec::base64_standard_decode(body.trim().as_bytes()).map_err(|error| sequence_fault("sequence.exchange.unreadable", error.to_string()))
    } else {
        Ok(body.as_bytes().to_vec())
    }
}

/// 📤️ The download of one exported file: text stays text, everything else travels as base64.
pub fn download_effect(file: ExportedFile) -> Effect {
    let (data, encoding) = match String::from_utf8(file.bytes) {
        Ok(text) => (text, None),
        Err(error) => (base64_codec::base64_standard_encode(error.as_bytes()), Some("base64".to_string())),
    };
    Effect::DownloadMediaExport { filename: file.name, mime_type: file.mime.to_string(), data, encoding }
}

/// 📢️ The notice naming what a conversion lost, in the view's language; both languages when no view is known.
pub fn loss_notice(losses: &[Loss], german: Option<bool>) -> Option<Effect> {
    let list = |de: bool| losses.iter().take(8).map(|loss| loss.message(de)).chain((losses.len() > 8).then(|| format!("+{}", losses.len() - 8))).collect::<Vec<_>>().join("; ");
    let message = match german {
        Some(de) => list(de),
        None => format!("{} / {}", list(false), list(true)),
    };
    (!losses.is_empty()).then_some(Effect::Notify { message })
}

/// 📤️ The effects of exporting `host` as `format`.
pub fn export_effects(host: &SequenceHostSnapshot, format: &str, german: Option<bool>) -> Result<Vec<Effect>, Fault> {
    let format = Format::from_extension(format.trim()).ok_or_else(|| sequence_fault("sequence.exchange.unreadable", format!("unsupported export format {format}")))?;
    let mut file = export_file(host, format).map_err(|error| sequence_fault("sequence.exchange.unreadable", error.to_string()))?;
    let notice = loss_notice(&std::mem::take(&mut file.losses), german);
    Ok(std::iter::once(download_effect(file)).chain(notice).collect())
}

/// 📂️ The file picker request.
pub fn open_effect() -> Effect {
    Effect::RequestFileOpen {
        max_file_bytes: Some(SEQUENCE_FILE_RAW_BYTES),
        req: semio_plugin::RequestId(SEQUENCE_FILE_OPEN_REQUEST),
        accept: SEQUENCE_IMPORT_EXTENSIONS.join(","),
        read_as: Some("dataUrl".into()),
        import_action: "importSequenceFile".into(),
        multiple: false,
        args: Some(DslValue::object([])),
    }
}

/// 🔁️ The flow leaves that turn `current` into the sequence the file holds, with what the file lost on the way.
pub fn import_leaves(current: &SequenceWorkingScene, name: &str, bytes: &[u8]) -> Result<(Vec<SemioFlowMutation>, Vec<Loss>), Fault> {
    if bytes.len() > SEQUENCE_FILE_RAW_BYTES as usize {
        return Err(sequence_fault("sequence.exchange.capacity", "file exceeds the import limit"));
    }
    let (host, losses) = import_file(name, bytes).map_err(|error| sequence_fault("sequence.exchange.unreadable", error.to_string()))?;
    if host.steps.len() > SEQUENCE_FILE_MAXIMUM_ITEMS || host.edges.len() > SEQUENCE_FILE_MAXIMUM_ITEMS {
        return Err(sequence_fault("sequence.exchange.capacity", "file holds too many steps or edges"));
    }
    let mut edit = edit_rules::SceneEdit::new(current.clone());
    let existing: Vec<String> = current.steps.iter().map(|step| step.id.clone()).collect();
    edit.remove_steps(&existing);
    let stray: Vec<String> = edit.scene.edges.iter().map(|edge| edge.id.clone()).collect();
    for id in &stray {
        edit.disconnect_edge(id);
    }
    for step in &host.steps {
        edit.insert_step(step.clone());
    }
    for edge in &host.edges {
        let node = crate::sequence_content_snapshot_from_working(&[], std::slice::from_ref(edge)).edges.remove(0);
        edit.leaves.push(SemioFlowMutation::InsertEdge(flow_mutations::insert_edge::InsertEdge::new(node)));
        edit.scene.edges.push(edge.clone());
    }
    Ok((edit.leaves, losses))
}

/// 🧩️ The one edit that imports `name` into `snapshot`.
pub fn import_emit(snapshot: &SequenceSnapshot, current: &SequenceWorkingScene, name: &str, bytes: &[u8], german: Option<bool>) -> Result<Emit<SequenceMutation, NoConfigMutation>, Fault> {
    let (leaves, losses) = import_leaves(current, name, bytes)?;
    let mut emit = sequence_child_leaves_emit(snapshot, leaves);
    emit.effects.extend(loss_notice(&losses, german));
    Ok(emit)
}

//#region 🔖️ExportSequence
pub mod export_sequence {
    use super::*;

    #[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "export-sequence")]
    pub struct ExportSequence {
        pub format: String,
    }

    pub fn handle(payload: &ExportSequence, doc: &ArtifactView<'_, SequenceSnapshot>, _cfg: &ConfigView<'_, NoConfig>) -> Result<Emit<SequenceMutation, NoConfigMutation>, Fault> {
        let host = sequence_host_snapshot_from_children(doc.snapshot, &doc.children)?;
        Ok(Emit { effects: export_effects(&host, &payload.format, None)?, ..Default::default() })
    }
}
//#endregion 🔖️ExportSequence

//#region 🔖️LoadSequenceRequest
pub mod load_sequence_request {
    use super::*;

    #[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "load-sequence-request")]
    pub struct LoadSequenceRequest {}

    pub fn handle(_payload: &LoadSequenceRequest, _doc: &ArtifactView<'_, SequenceSnapshot>, _cfg: &ConfigView<'_, NoConfig>) -> Result<Emit<SequenceMutation, NoConfigMutation>, Fault> {
        Ok(Emit::effect(open_effect()))
    }
}
//#endregion 🔖️LoadSequenceRequest

//#region 🔖️ImportSequenceFile
pub mod import_sequence_file {
    use super::*;

    #[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "import-sequence-file")]
    pub struct ImportSequenceFile {
        pub name: String,
        pub payload: String,
    }

    pub fn handle(payload: &ImportSequenceFile, doc: &ArtifactView<'_, SequenceSnapshot>, _cfg: &ConfigView<'_, NoConfig>) -> Result<Emit<SequenceMutation, NoConfigMutation>, Fault> {
        let host = sequence_host_snapshot_from_children(doc.snapshot, &doc.children)?;
        let current = SequenceWorkingScene { steps: host.steps.clone(), edges: host.edges.clone() };
        import_emit(doc.snapshot, &current, &payload.name, &opened_file_bytes(&payload.payload)?, None)
    }
}
//#endregion 🔖️ImportSequenceFile

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
