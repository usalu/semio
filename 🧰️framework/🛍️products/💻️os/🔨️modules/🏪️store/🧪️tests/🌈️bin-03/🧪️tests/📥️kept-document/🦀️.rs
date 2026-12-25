//! 📥️ The kept-document law on real `.spr` histories: the corpus of `./🐍️.py` replayed through the store's keep and restore,
//! with `flate2` reading the kept bytes back and the fold deciding which edits are applied.

use semio_os_store_text_io::text_format::{append_history_events_to_spr, empty_document_spr, keep_replaced_document, kept_document_suspended_message, kept_load_header, restore_kept_document, KeptDocumentError};
use semio_os_spr::{ActorId, ArtifactId, DocumentArchivePack, HybridLogicalTimestamp, MutationId};
use std::io::Read as _;

const DOCUMENT: &str = "kept-document-law";

struct Live {
    archive: DocumentArchivePack,
    tick: u64,
}

fn author() -> ActorId {
    ActorId("actor-a".into())
}

async fn log_of(archive: &DocumentArchivePack) -> semio_os_spr::HistoryLog {
    semio_os_spr::decode_history(&archive.parent_spr, &semio_os_spr::DecodeOptions::default()).await.expect("history decodes")
}

async fn applied(archive: &DocumentArchivePack) -> Vec<String> {
    log_of(archive).await.fold().expect("history folds").applied
}

impl Live {
    fn clock(&mut self) -> HybridLogicalTimestamp {
        self.tick += 1;
        HybridLogicalTimestamp { actor: 1, physical_ms: self.tick, logical: 0 }
    }

    async fn edit(&mut self, id: &str) {
        let at = self.clock();
        let edit = semio_os_spr::HistoryEdit {
            id: id.to_string(),
            actor: Some(author().0),
            started_at: String::new(),
            finished_at: None,
            verb: None,
            line: None,
            ops: vec![semio_os_spr::OpPayload { text: None, binary: Some(vec![1]) }].into(),
            inverse: Default::default(),
            meta: Some(vec![semio_os_spr::HistoryOpMeta { op_id: Some(id.to_string()), hlt: Some((at.actor, at.physical_ms as _, at.logical as _)), ..Default::default() }].into()),
            lane: None,
        };
        self.archive.parent_spr = append_history_events_to_spr(&self.archive.parent_spr, &[edit], &[]).await.expect("edit appends");
    }

    async fn transition(&mut self, transition: semio_os_spr::HistoryTransition) {
        let at = self.clock();
        let envelope = semio_os_spr::history_transition_envelope(&transition, &ArtifactId(DOCUMENT.into()), &author(), Vec::new(), at);
        self.archive.parent_spr = append_history_events_to_spr(&self.archive.parent_spr, &[], &[semio_os_spr::HistoryTransitionRecord::from_envelope(&envelope)]).await.expect("transition appends");
    }

    async fn step_back(&mut self, redo: bool) {
        let log = log_of(&self.archive).await;
        let envelopes: Vec<_> = log.transitions.iter().map(|record| record.to_envelope(DOCUMENT)).collect();
        let fold = log.fold().expect("history folds");
        if kept_load_header(envelopes.iter(), redo).is_some_and(|header| header.is_due(fold.applied.last().map(String::as_str), log.edits.len() as u64)) {
            let at = self.clock();
            let restored = restore_kept_document(&self.archive, redo, &author(), at).await.expect("restore succeeds").expect("a due record restores");
            assert!(!restored.way_back_dropped);
            self.archive = restored.archive;
        } else if redo {
            let id = fold.redo.last().expect("something to redo").clone();
            self.transition(semio_os_spr::HistoryTransition::Reinstate { mutation_ids: vec![MutationId(id)] }).await;
        } else {
            let id = fold.applied.last().expect("something to undo").clone();
            self.transition(semio_os_spr::HistoryTransition::Revert { mutation_ids: vec![MutationId(id)] }).await;
        }
    }
}

async fn document(name: &str, fixture: &serde_json::Value) -> Live {
    let mut live = Live { archive: DocumentArchivePack { parent_pack: name.as_bytes().to_vec(), parent_spr: empty_document_spr(DOCUMENT, "demo/v1").await, members: Vec::new() }, tick: 0 };
    for edit in fixture["documents"][name].as_array().expect("document edits") {
        live.edit(edit.as_str().expect("edit id")).await;
    }
    live
}

#[semio_framework_async_macros::async_test]
async fn every_script_of_the_corpus_restores_the_listed_documents() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🔣️.json")).expect("kept document corpus parses");
    for script in fixture["scripts"].as_array().expect("scripts") {
        let id = script["id"].as_str().expect("script id");
        let mut live = document(script["open"].as_str().expect("opened document"), &fixture).await;
        for step in script["steps"].as_array().expect("steps") {
            let command = step["command"].as_str().expect("command");
            match command.split_once(':') {
                Some(("load", name)) => {
                    let mut loaded = document(name, &fixture).await;
                    loaded.tick += live.tick;
                    let at = loaded.clock();
                    loaded.archive = keep_replaced_document(loaded.archive, &live.archive, &author(), at).await.expect("a small document is kept");
                    live = loaded;
                }
                Some(("edit", edit)) => live.edit(edit).await,
                _ => live.step_back(command == "redo").await,
            }
            let expected: Vec<&str> = step["applied"].as_array().expect("applied").iter().map(|edit| edit.as_str().expect("edit id")).collect();
            assert_eq!(std::str::from_utf8(&live.archive.parent_pack).expect("pack names the document"), step["document"].as_str().expect("document"), "{id}: {command}");
            assert_eq!(applied(&live.archive).await, expected, "{id}: {command}");
        }
    }
}

#[semio_framework_async_macros::async_test]
async fn the_kept_bytes_are_the_replaced_archive_as_a_third_party_inflates_them() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🔣️.json")).expect("kept document corpus parses");
    let replaced = document("plan", &fixture).await;
    let mut loaded = document("import", &fixture).await;
    loaded.tick += replaced.tick;
    let at = loaded.clock();
    let kept = keep_replaced_document(loaded.archive, &replaced.archive, &author(), at).await.expect("a small document is kept");
    let log = log_of(&kept).await;
    let record = log.transitions.last().expect("a load record");
    let semio_os_spr::HistoryTransition::Load(load) = semio_os_spr::decode_history_transition(&record.payload).expect("load decodes") else { panic!("the record is a load") };
    let mut raw = Vec::new();
    flate2::read::DeflateDecoder::new(load.archive.as_slice()).read_to_end(&mut raw).expect("flate2 inflates the kept bytes");
    assert_eq!(raw.len() as u64, load.archive_bytes);
    let restored = semio_os_spr::decode_document_archive_bytes(&raw).await.expect("the kept bytes are a document archive");
    assert_eq!(restored.parent_pack, replaced.archive.parent_pack);
    assert_eq!(applied(&restored).await, applied(&replaced.archive).await);
    assert_eq!((load.redo, load.head.as_deref(), load.edits), (false, Some("b1"), 1));
}

fn noise(mut seed: u64, length: usize) -> Vec<u8> {
    (0..length).map(|_| {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        seed as u8
    }).collect()
}

#[semio_framework_async_macros::async_test]
async fn a_load_past_the_archive_limit_is_refused() {
    let spr = empty_document_spr(DOCUMENT, "demo/v1").await;
    let half = semio_os_spr::DOCUMENT_ARCHIVE_MAXIMUM_BYTES / 2 + 1024;
    let current = DocumentArchivePack { parent_pack: noise(1, half), parent_spr: spr.clone(), members: Vec::new() };
    let loaded = DocumentArchivePack { parent_pack: noise(2, half), parent_spr: spr, members: Vec::new() };
    let refused = keep_replaced_document(loaded, &current, &author(), HybridLogicalTimestamp { actor: 1, physical_ms: 1, logical: 0 }).await;
    assert!(matches!(refused, Err(KeptDocumentError::TooLarge)));
}

#[test]
fn a_suspended_export_names_the_member_and_a_remedy_in_every_language() {
    let member = kept_document_suspended_message(Some(("child-1", "test.child")));
    assert!(member.contains("EN ") && member.contains(" / DE "));
    assert_eq!(member.matches("\"child-1\" (test.child)").count(), 2, "{member}");
    assert!(member.contains("then load again") && member.contains("laden Sie erneut"), "{member}");
    assert_eq!(kept_document_suspended_message(None).matches("child-1").count(), 0);
}
