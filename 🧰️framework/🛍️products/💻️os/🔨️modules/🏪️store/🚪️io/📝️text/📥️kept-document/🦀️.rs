//! 📥️ The document a whole-document load keeps: a load records the document it replaced inside the history of the loaded one,
//! an undo restores it and records the way back, a redo returns. Each document holds at most one record per direction, and
//! the kept document holds its own, so loads nest. See [`super`].

use super::*;

/// 🚫️ The fault code of a load refused because the history it must keep passes the document archive limit.
pub const KEPT_DOCUMENT_TOO_LARGE_CODE: &str = "document.load.history-too-large";
/// ⏳️ The fault code of a load refused because the current document could not be exported within one publication step.
pub const KEPT_DOCUMENT_SUSPENDED_CODE: &str = "document.load.history-suspended";
/// ⏳️ What that refusal tells its user: the member document (identity and kind) whose export suspended, `None` the document
/// itself, and what to do about it.
pub fn kept_document_suspended_message(member: Option<(&str, &str)>) -> String {
    let (english, german) = match member {
        Some((artifact_id, artifact_kind)) => (format!("member document \"{artifact_id}\" ({artifact_kind})"), format!("das Teildokument \"{artifact_id}\" ({artifact_kind})")),
        None => ("the document itself".to_string(), "das Dokument selbst".to_string()),
    };
    format!("EN Nothing was loaded: the current document could not be kept for undo because {english} did not finish exporting. Wait until it has finished its work or close it, then load again. / DE Es wurde nichts geladen: Das aktuelle Dokument konnte nicht für das Rückgängigmachen aufbewahrt werden, weil {german} den Export nicht abgeschlossen hat. Warten Sie, bis die Arbeit daran beendet ist, oder schliessen Sie es, und laden Sie erneut.")
}
/// 🚫️ What a refused load tells its user.
pub const KEPT_DOCUMENT_TOO_LARGE_MESSAGE: &str = "EN This document and the history a load must keep for undo are larger than 16 MiB, so nothing was loaded. Load it into a new document instead. / DE Dieses Dokument und der Verlauf, den ein Laden für das Rückgängigmachen aufbewahren muss, sind grösser als 16 MiB; deshalb wurde nichts geladen. Laden Sie stattdessen in ein neues Dokument.";
/// ⚠️ What an undo or redo tells its user when the way back no longer fits.
pub const KEPT_DOCUMENT_DROPPED_MESSAGE: &str = "EN The way back is larger than the 16 MiB document limit and was not kept. / DE Der Rückweg überschreitet die Dokumentgrenze von 16 MiB und wurde nicht aufbewahrt.";

/// 🧯️ Why a document could not be kept.
#[derive(Debug)]
pub enum KeptDocumentError {
    TooLarge,
    History(VcsError),
}

impl From<VcsError> for KeptDocumentError {
    fn from(error: VcsError) -> Self {
        Self::History(error)
    }
}

/// ⏪️ The document an undo or redo restores, and whether its way back had to be left out.
pub struct RestoredDocument {
    pub archive: semio_os_spr::DocumentArchivePack,
    pub way_back_dropped: bool,
}

/// 👁️ The header of the load record an undo (`redo` false) or redo (`redo` true) of a document with `transitions` would restore.
pub fn kept_load_header<'a>(transitions: impl DoubleEndedIterator<Item = &'a semio_os_spr::MutationEnvelope>, redo: bool) -> Option<semio_os_spr::HistoryLoadHeader> {
    transitions.rev().filter(|envelope| semio_os_spr::is_history_transition(envelope)).find_map(|envelope| semio_os_spr::peek_history_load(&envelope.diff.payload).filter(|header| header.redo == redo))
}

fn corrupt(detail: impl std::fmt::Display) -> VcsError {
    VcsError::Deserialize(format!("kept document: {detail}"))
}

async fn read_log(spr: &[u8]) -> Result<semio_os_spr::HistoryLog, VcsError> {
    semio_os_spr::decode_history(spr, &semio_os_spr::DecodeOptions::default()).await.map_err(corrupt)
}

async fn write_log(log: &semio_os_spr::HistoryLog) -> Result<Vec<u8>, VcsError> {
    let options = semio_os_spr::EncodeOptions { write_backwards_section: true, ..semio_os_spr::EncodeOptions::default() };
    semio_os_spr::encode_history(log, &options).await.map_err(|error| VcsError::Serialize(error.to_string()))
}

fn drop_load_records(log: &mut semio_os_spr::HistoryLog, redo: bool) {
    log.transitions.retain(|record| semio_os_spr::peek_history_load(&record.payload).is_none_or(|header| header.redo != redo));
}

async fn pack_kept(document: &semio_os_spr::DocumentArchivePack) -> Result<(u64, Vec<u8>), KeptDocumentError> {
    let raw = semio_os_spr::encode_document_archive_bytes(document).map_err(|_| KeptDocumentError::TooLarge)?;
    let compressed = protocol::deflate_compress(&raw).map_err(|error| VcsError::Serialize(error.to_string()))?;
    Ok((raw.len() as u64, compressed))
}

async fn unpack_kept(load: &semio_os_spr::HistoryLoad) -> Result<semio_os_spr::DocumentArchivePack, VcsError> {
    let raw = protocol::deflate_decompress(&load.archive, load.archive_bytes, semio_os_spr::DOCUMENT_ARCHIVE_MAXIMUM_BYTES as u64).map_err(corrupt)?;
    semio_os_spr::decode_document_archive_bytes(&raw).await.map_err(corrupt)
}

async fn record_kept(mut target: semio_os_spr::DocumentArchivePack, mut log: semio_os_spr::HistoryLog, redo: bool, kept: &semio_os_spr::DocumentArchivePack, actor: &ActorId, at: HybridLogicalTimestamp) -> Result<semio_os_spr::DocumentArchivePack, KeptDocumentError> {
    let applied = log.fold().map_err(corrupt)?.applied;
    let (archive_bytes, archive) = pack_kept(kept).await?;
    let load = semio_os_spr::HistoryLoad { redo, head: applied.last().cloned(), edits: log.edits.len() as u64, archive_bytes, archive };
    let envelope = semio_os_spr::history_transition_envelope(&semio_os_spr::HistoryTransition::Load(load), &ArtifactId(log.doc_id.clone()), actor, Vec::new(), at);
    log.transitions.push(semio_os_spr::HistoryTransitionRecord::from_envelope(&envelope));
    target.parent_spr = write_log(&log).await?;
    semio_os_spr::encode_document_archive_bytes(&target).map_err(|_| KeptDocumentError::TooLarge)?;
    Ok(target)
}

/// 📥️ `loaded`, holding `current` as the document an undo returns to. The records `loaded` brought along and the redo record
/// of `current` are left out: a load starts a new way back.
pub async fn keep_replaced_document(loaded: semio_os_spr::DocumentArchivePack, current: &semio_os_spr::DocumentArchivePack, actor: &ActorId, at: HybridLogicalTimestamp) -> Result<semio_os_spr::DocumentArchivePack, KeptDocumentError> {
    let mut replaced = read_log(&current.parent_spr).await?;
    drop_load_records(&mut replaced, true);
    let kept = semio_os_spr::DocumentArchivePack { parent_spr: write_log(&replaced).await?, ..current.clone() };
    let mut log = read_log(&loaded.parent_spr).await?;
    drop_load_records(&mut log, false);
    drop_load_records(&mut log, true);
    record_kept(loaded, log, false, &kept, actor, at).await
}

/// ⏪️ The document on the other side of the newest load record of one direction, holding `current` as the way back. `None`
/// when `current` holds no such record.
pub async fn restore_kept_document(current: &semio_os_spr::DocumentArchivePack, redo: bool, actor: &ActorId, at: HybridLogicalTimestamp) -> Result<Option<RestoredDocument>, VcsError> {
    let mut leaving = read_log(&current.parent_spr).await?;
    let Some(position) = leaving.transitions.iter().rposition(|record| semio_os_spr::peek_history_load(&record.payload).is_some_and(|header| header.redo == redo)) else {
        return Ok(None);
    };
    let record = leaving.transitions.remove(position);
    let semio_os_spr::HistoryTransition::Load(load) = semio_os_spr::decode_history_transition(&record.payload).map_err(corrupt)? else {
        return Err(corrupt("the record is not a load"));
    };
    let mut target = unpack_kept(&load).await?;
    let way_back = semio_os_spr::DocumentArchivePack { parent_spr: write_log(&leaving).await?, ..current.clone() };
    let mut log = read_log(&target.parent_spr).await?;
    drop_load_records(&mut log, !redo);
    let without = write_log(&log).await?;
    match record_kept(target.clone(), log, !redo, &way_back, actor, at).await {
        Ok(archive) => Ok(Some(RestoredDocument { archive, way_back_dropped: false })),
        Err(KeptDocumentError::History(error)) => Err(error),
        Err(KeptDocumentError::TooLarge) => {
            target.parent_spr = without;
            Ok(Some(RestoredDocument { archive: target, way_back_dropped: true }))
        }
    }
}
