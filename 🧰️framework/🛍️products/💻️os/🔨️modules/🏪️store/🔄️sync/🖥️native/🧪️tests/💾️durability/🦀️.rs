use super::*;
#[test]
fn failed_folder_flush_restores_the_previous_record_or_reports_both_failures() {
    let root = std::path::PathBuf::from(std::env::var("SEMIO_TEST_ARTIFACT_DIR").expect("owned test output"));
    for row in include_str!("flush.csv").lines().skip(1).map(|line| line.split(',').collect::<Vec<_>>()) {
        let persistent = row[1] == "1";
        let folder = root.join(format!("flush-{}-{persistent}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        let storage = FolderEventLogStorage::new(folder.clone());
        let event = |pack: &[u8]| FolderEvent { kind: DOCUMENT_PUT_EVENT, updated_at_ms: 1, key: "a".into(), metadata: "schema".into(), primary: pack.into(), secondary: b"spr".to_vec() };
        storage.append(&event(b"old")).expect("baseline");
        let calls = std::cell::Cell::new(0);
        let outcome = storage.append_checked_with_sync(&event(b"new"), Some(Some((b"old", b"spr"))), None, false, |file| {
            let call = calls.get(); calls.set(call + 1);
            if call == 0 || persistent { Err(std::io::Error::other(if call == 0 { "original flush" } else { "rollback flush" })) } else { file.sync_data() }
        });
        let error = outcome.err().expect("failed flush cannot acknowledge").to_string();
        assert!(error.contains("original flush"));
        assert_eq!(error.contains("uncertain"), row[2] == "1");
        if persistent { assert!(error.contains("rollback flush")); }
        assert_eq!(storage.events().unwrap().last().unwrap().primary, row[3].as_bytes());
        std::fs::remove_dir_all(folder).unwrap();
    }
}
#[test]
fn newest_folder_archive_rebases_exactly_and_preserves_members() {
    semio_framework_async::block_on(async {
        let root = std::path::PathBuf::from(std::env::var("SEMIO_TEST_ARTIFACT_DIR").expect("owned output"));
        let folder = root.join(format!("archive-{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        let storage = FolderEventLogStorage::new(folder.clone());
        storage.write("a", "schema", b"old", b"spr0").await.unwrap();
        let mut carrier = semio_os_spr::DocumentArchivePack { parent_pack: b"new".to_vec(), parent_spr: b"spr1".to_vec(), members: vec![semio_os_spr::OwnedDocumentMemberPackEntry { envelope_pack: b"child".to_vec(), ..Default::default() }] };
        let archive = semio_os_spr::encode_document_archive_bytes(&carrier).unwrap();
        storage.write_archive("a", "schema", &archive).await.unwrap();
        assert_eq!(storage.read("a").await.unwrap(), Some((b"new".to_vec(), b"spr1".to_vec())));
        assert!(!storage.write_if_current("a", "schema", Some((b"old", b"spr0")), b"bad", b"bad").await.unwrap());
        assert!(storage.write_snapshot_if_current("a", "schema", (b"new", b"spr1"), None, b"bad", b"bad").await.unwrap().is_none());
        let published = storage.write_snapshot_if_current("a", "schema", (b"new", b"spr1"), Some(&archive), b"next", b"spr2").await.unwrap().unwrap().unwrap();
        let observed = semio_os_spr::decode_document_archive_bytes(&published).await.unwrap();
        assert_eq!(observed.members, carrier.members);
        assert_eq!(observed.parent_pack, b"next");
        assert_eq!(storage.read_archive("a").await.unwrap(), Some(published.clone()));
        carrier.parent_pack = b"next".to_vec(); carrier.parent_spr = b"spr2".to_vec(); carrier.members[0].envelope_pack = b"peer child".to_vec();
        let peer = semio_os_spr::encode_document_archive_bytes(&carrier).unwrap();
        storage.write_archive("a", "schema", &peer).await.unwrap();
        assert!(storage.write_snapshot_if_current("a", "schema", (b"next", b"spr2"), Some(&published), b"stale", b"stale").await.unwrap().is_none());
        assert_eq!(storage.read_archive("a").await.unwrap(), Some(peer));
        storage.write("a", "schema", b"pair", b"spr3").await.unwrap();
        assert_eq!(storage.read_archive("a").await.unwrap(), None);
        assert_eq!(storage.read("a").await.unwrap(), Some((b"pair".to_vec(), b"spr3".to_vec())));
        std::fs::remove_dir_all(folder).unwrap();
    });
}
#[test]
fn folder_pair_archive_order_matches_neutral_vectors() {
    semio_framework_async::block_on(async {
        let folder = std::path::PathBuf::from(std::env::var("SEMIO_TEST_ARTIFACT_DIR").unwrap()).join(format!("order-{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        let storage = FolderEventLogStorage::new(folder.clone());
        for row in include_str!("archive.csv").lines().skip(1).map(|line| line.split(',').collect::<Vec<_>>()) {
            if row[1] == "pair" { storage.write("a", "schema", row[2].as_bytes(), row[3].as_bytes()).await.unwrap(); }
            else {
                let carrier = semio_os_spr::DocumentArchivePack { parent_pack: row[2].as_bytes().to_vec(), parent_spr: row[3].as_bytes().to_vec(), members: vec![semio_os_spr::OwnedDocumentMemberPackEntry { envelope_pack: row[4].as_bytes().to_vec(), ..Default::default() }] };
                let archive = semio_os_spr::encode_document_archive_bytes(&carrier).unwrap();
                assert!(!storage.create_archive_if_absent("a", "schema", &archive).await.unwrap());
                assert!(storage.create_archive_if_absent("archive-only", "schema", &archive).await.unwrap());
                assert!(!storage.create_archive_if_absent("archive-only", "schema", &archive).await.unwrap());
                assert_eq!(storage.read("archive-only").await.unwrap(), Some((carrier.parent_pack, carrier.parent_spr)));
                storage.write_archive("a", "schema", &archive).await.unwrap();
            }
            assert_eq!(storage.read("a").await.unwrap().unwrap().0, row[5].as_bytes());
            assert_eq!(storage.read_archive("a").await.unwrap().is_some(), row[6] == "1");
        }
        std::fs::remove_dir_all(folder).unwrap();
    });
}
/// 🧷️ LAW: on the records of a real note a soak shortened (three edits, then an empty put), no conditional save drops history and compaction keeps a log that was shortened anyway.
#[test]
fn a_conditional_save_never_drops_history_and_compaction_keeps_a_shortened_log() {
    semio_framework_async::block_on(async {
        let law: semio_framework_value::serde_json::Value = semio_framework_value::serde_json::from_str(include_str!("forked-log.json")).unwrap();
        let document = law["document"].as_str().unwrap();
        let root = std::path::PathBuf::from(std::env::var("SEMIO_TEST_ARTIFACT_DIR").expect("owned output"));
        let folder = root.join(format!("forked-{}", std::process::id()));
        std::fs::create_dir_all(folder.join(".semio")).unwrap();
        std::fs::write(folder.join(".semio/events.semio"), include_bytes!("forked-log.semio")).unwrap();
        let records: Vec<_> = FolderEventLogStorage::new(folder.clone()).events().unwrap().into_iter().filter(|event| event.key == document).collect();
        let (empty, long) = (&records[0], &records[law["editsDropped"].as_u64().unwrap() as usize]);
        let guarded = folder.join("guarded");
        std::fs::create_dir_all(&guarded).unwrap();
        let storage = FolderEventLogStorage::new(guarded);
        storage.write(document, &empty.metadata, &empty.primary, &empty.secondary).await.unwrap();
        assert!(storage.write_snapshot_if_current(document, &empty.metadata, (&empty.primary, &empty.secondary), None, &long.primary, &long.secondary).await.unwrap().is_some(), "a longer history saves");
        let refused = storage.write_snapshot_if_current(document, &empty.metadata, (&long.primary, &long.secondary), None, &empty.primary, &empty.secondary).await.expect_err("a shorter history never saves");
        assert!(refused.to_string().contains(law["refusal"].as_str().unwrap()), "{refused}");
        let kept = storage.read(document).await.unwrap().expect("the refused save keeps the document");
        assert_eq!((kept.0, history(&kept.1).await), (long.primary.clone(), history(&long.secondary).await), "the refused save leaves the document untouched");
        let bulk = vec![7u8; super::compaction::FOLDER_EVENT_COMPACTION_FLOOR_BYTES as usize];
        let held = |storage: &FolderEventLogStorage| storage.events().unwrap().iter().filter(|event| event.key == document).count();
        for (shortened, kept) in [(false, 1), (true, 2)] {
            let folder = folder.join(format!("compaction-{shortened}"));
            std::fs::create_dir_all(&folder).unwrap();
            let storage = FolderEventLogStorage::new(folder);
            storage.write(document, &long.metadata, &empty.primary, &empty.secondary).await.unwrap();
            storage.write(document, &long.metadata, &long.primary, &long.secondary).await.unwrap();
            if shortened { storage.write(document, &long.metadata, &empty.primary, &empty.secondary).await.unwrap(); }
            for _ in 0..4 { storage.write("bulk", "schema", &bulk, b"spr").await.unwrap(); }
            assert_eq!(held(&storage), if shortened { kept + 1 } else { kept }, "shortened {shortened}");
        }
        std::fs::remove_dir_all(folder).unwrap();
    });
}
async fn history(spr: &[u8]) -> semio_os_spr::HistoryLog {
    semio_os_spr::decode_history(spr, &semio_os_spr::DecodeOptions::default()).await.expect("history log")
}
/// 🧷️ LAW: a crash at any byte of an appended record leaves exactly the last acknowledged state, reports the torn tail, keeps every earlier byte and takes the next append.
#[test]
fn an_append_torn_at_any_byte_opens_as_the_last_acknowledged_state() {
    semio_framework_async::block_on(async {
        let law: semio_framework_value::serde_json::Value = semio_framework_value::serde_json::from_str(include_str!("appends.json")).unwrap();
        let text = |key: &str| law[key].as_str().unwrap().to_string();
        let folder = std::path::PathBuf::from(std::env::var("SEMIO_TEST_ARTIFACT_DIR").expect("owned output")).join(format!("torn-{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        let storage = FolderEventLogStorage::new(folder.clone());
        let (document, schema) = (text("document"), text("schema"));
        storage.write(&document, &schema, text("pack").as_bytes(), text("spr").as_bytes()).await.unwrap();
        let mut spr = text("spr").into_bytes();
        for tail in law["tails"].as_array().unwrap() {
            let tail = tail.as_str().unwrap().as_bytes();
            let acknowledged = std::fs::read(storage.event_path()).unwrap();
            storage.append(&FolderEvent { kind: DOCUMENT_APPEND_EVENT, updated_at_ms: 2, key: document.clone(), metadata: schema.clone(), primary: tail.to_vec(), secondary: Vec::new() }).unwrap();
            let complete = std::fs::read(storage.event_path()).unwrap();
            assert_eq!(&complete[..acknowledged.len()], acknowledged.as_slice(), "an append never touches an earlier record");
            for cut in acknowledged.len()..complete.len() {
                std::fs::write(storage.event_path(), &complete[..cut]).unwrap();
                assert_eq!(storage.read(&document).await.unwrap(), Some((text("pack").into_bytes(), spr.clone())), "cut at byte {cut}");
                assert_eq!(storage.torn_tail_bytes().unwrap(), (cut - acknowledged.len()) as u64, "cut at byte {cut}");
            }
            std::fs::write(storage.event_path(), &complete).unwrap();
            spr.extend_from_slice(tail);
            assert_eq!(storage.read(&document).await.unwrap(), Some((text("pack").into_bytes(), spr.clone())));
        }
        std::fs::remove_dir_all(folder).unwrap();
    });
}
/// 🧷️ LAW: saving one more edit writes the same number of bytes for a short and for a long document, and reads back as the history a full rewrite holds.
#[test]
fn an_acknowledged_edit_writes_bytes_that_do_not_depend_on_the_document() {
    semio_framework_async::block_on(async {
        let law: semio_framework_value::serde_json::Value = semio_framework_value::serde_json::from_str(include_str!("appends.json")).unwrap();
        let forked: semio_framework_value::serde_json::Value = semio_framework_value::serde_json::from_str(include_str!("forked-log.json")).unwrap();
        let root = std::path::PathBuf::from(std::env::var("SEMIO_TEST_ARTIFACT_DIR").expect("owned output")).join(format!("growth-{}", std::process::id()));
        std::fs::create_dir_all(root.join(".semio")).unwrap();
        std::fs::write(root.join(".semio/events.semio"), include_bytes!("forked-log.semio")).unwrap();
        let records: Vec<_> = FolderEventLogStorage::new(root.clone()).events().unwrap().into_iter().filter(|event| event.key == forked["document"].as_str().unwrap()).collect();
        let recorded = history(&records[forked["editsDropped"].as_u64().unwrap() as usize].secondary).await;
        let sample = recorded.edits.iter().next().expect("a recorded edit").clone();
        let options = semio_os_spr::EncodeOptions { write_backwards_section: true, ..semio_os_spr::EncodeOptions::default() };
        let mut grown = Vec::new();
        for size in law["documentSizes"].as_array().unwrap().iter().map(|size| size.as_u64().unwrap()) {
            let mut logs = Vec::new();
            for edits in [size, size + 1] {
                let mut log = semio_os_spr::HistoryLog { doc_id: recorded.doc_id.clone(), schema: recorded.schema.clone(), ..Default::default() };
                log.edits.extend((0..edits).map(|index| semio_os_spr::HistoryEdit { id: format!("edit-{index:08}"), ..sample.clone() }));
                logs.push((semio_os_spr::encode_history(&log, &options).await.unwrap(), log));
            }
            let folder = root.join(format!("size-{size}"));
            std::fs::create_dir_all(&folder).unwrap();
            let storage = FolderEventLogStorage::new(folder);
            storage.write("doc", "schema", b"genesis", &logs[0].0).await.unwrap();
            let before = std::fs::metadata(storage.event_path()).unwrap().len();
            assert!(storage.write_snapshot_if_current("doc", "schema", (b"genesis", &logs[0].0), None, b"genesis", &logs[1].0).await.unwrap().is_some());
            grown.push(std::fs::metadata(storage.event_path()).unwrap().len() - before);
            assert_eq!(history(&storage.read("doc").await.unwrap().unwrap().1).await, logs[1].1);
        }
        assert!(grown.windows(2).all(|pair| pair[0] == pair[1]), "bytes written per edit for {}: {grown:?}", law["documentSizes"]);
        std::fs::remove_dir_all(root).unwrap();
    });
}
/// 🧪️ A history of `edits` copies of one recorded edit, sealed with a head of `state` when one is given.
async fn sealed(edits: u64, state: Option<&[u8]>) -> Vec<u8> {
    let forked: semio_framework_value::serde_json::Value = semio_framework_value::serde_json::from_str(include_str!("forked-log.json")).unwrap();
    let root = std::path::PathBuf::from(std::env::var("SEMIO_TEST_ARTIFACT_DIR").expect("owned output")).join(format!("sample-{}-{edits}-{:?}", std::process::id(), std::thread::current().id()));
    std::fs::create_dir_all(root.join(".semio")).unwrap();
    std::fs::write(root.join(".semio/events.semio"), include_bytes!("forked-log.semio")).unwrap();
    let records: Vec<_> = FolderEventLogStorage::new(root.clone()).events().unwrap().into_iter().filter(|event| event.key == forked["document"].as_str().unwrap()).collect();
    let recorded = history(&records[forked["editsDropped"].as_u64().unwrap() as usize].secondary).await;
    std::fs::remove_dir_all(root).unwrap();
    let sample = recorded.edits.iter().next().expect("a recorded edit").clone();
    let mut log = semio_os_spr::HistoryLog { doc_id: recorded.doc_id.clone(), schema: recorded.schema.clone(), ..Default::default() };
    log.edits.extend((0..edits).map(|index| semio_os_spr::HistoryEdit { id: format!("edit-{index:08}"), ..sample.clone() }));
    let options = semio_os_spr::EncodeOptions { write_backwards_section: true, ..semio_os_spr::EncodeOptions::default() };
    semio_os_spr::encode_history_sealed(&log, state.map(|state| semio_os_spr::HistorySeal { state, edits: edits.try_into().expect("edit count fits usize"), transitions: 0 }), &options).await.unwrap()
}
/// 🧷️ LAW: a head follows an acknowledged append once, changes no history, and compaction keeps only the current head of a document whose heads
/// outweigh its edits.
#[test]
fn heads_follow_appends_and_compaction_keeps_the_current_one() {
    semio_framework_async::block_on(async {
        let folder = std::path::PathBuf::from(std::env::var("SEMIO_TEST_ARTIFACT_DIR").expect("owned output")).join(format!("heads-{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        let storage = FolderEventLogStorage::new(folder.clone());
        let state = vec![7u8; 300 * 1024];
        let mut stored = sealed(1, None).await;
        storage.write("doc", "schema", b"genesis", &stored).await.unwrap();
        for edits in 2..=6 {
            let next = sealed(edits, None).await;
            assert!(storage.write_snapshot_if_current("doc", "schema", (b"genesis", &stored), None, b"genesis", &next).await.unwrap().is_some());
            let headed = sealed(edits, Some(&state)).await;
            assert!(storage.append_history_head("doc", &headed).unwrap(), "the head of {edits} edits follows");
            assert!(!storage.append_history_head("doc", &headed).unwrap(), "a covered head is not repeated");
            stored = storage.read("doc").await.unwrap().unwrap().1;
            assert_eq!(history(&stored).await, history(&next).await);
        }
        assert!(!storage.append_history_head("doc", &sealed(9, Some(&state)).await).unwrap(), "a head of another history is refused");
        let bulk = vec![3u8; 2 * super::compaction::FOLDER_EVENT_COMPACTION_FLOOR_BYTES as usize];
        for _ in 0..4 { storage.write("bulk", "schema", &bulk, b"spr").await.unwrap(); }
        let compacted = storage.read("doc").await.unwrap().unwrap().1;
        assert!(compacted.len() < stored.len(), "superseded heads are gone: {} of {} bytes", compacted.len(), stored.len());
        assert_eq!(history(&compacted).await, history(&stored).await);
        assert!(matches!(semio_os_spr::history_head(&compacted).await, Ok(semio_os_spr::HistoryHead::Current { .. })), "the current head stays");
        std::fs::remove_dir_all(folder).unwrap();
    });
}
/// 🧷️ LAW: over twenty saves that append records, a head read whenever one is due leaves at most four edits for the next open to replay.
#[test]
fn twenty_appended_saves_leave_at_most_four_edits_to_replay() {
    semio_framework_async::block_on(async {
        let folder = std::path::PathBuf::from(std::env::var("SEMIO_TEST_ARTIFACT_DIR").expect("owned output")).join(format!("due-{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        let storage = FolderEventLogStorage::new(folder.clone());
        let mut stored = sealed(1, None).await;
        storage.write("doc", "schema", b"genesis", &stored).await.unwrap();
        let mut heads = 0;
        for edits in 2..=21 {
            let next = sealed(edits, None).await;
            assert!(storage.write_snapshot_if_current("doc", "schema", (b"genesis", &stored), None, b"genesis", &next).await.unwrap().is_some());
            if let Some((held, transitions)) = semio_os_spr::history_head_due(&storage.read("doc").await.unwrap().unwrap().1).await.unwrap() {
                assert!(storage.append_history_head_state("doc", b"state", held, transitions).unwrap(), "the due head of {edits} edits");
                heads += 1;
            }
            stored = storage.read("doc").await.unwrap().unwrap().1;
            assert!(matches!(semio_os_spr::history_head(&stored).await, Ok(semio_os_spr::HistoryHead::Current { later_edits, .. }) if later_edits <= 4), "after {edits} edits");
            assert_eq!(history(&stored).await, history(&next).await);
        }
        assert!((4..=5).contains(&heads), "a head every fifth edit, not every edit: {heads}");
        std::fs::remove_dir_all(folder).unwrap();
    });
}
/// 🧷️ LAW: what a save answers is what a read of the folder gives, so the hash told to the watcher is the hash of the stored archive and
/// the actor never takes its own write for a foreign change: after a full record, after appended records and after a head.
#[test]
fn a_save_answers_the_archive_the_folder_then_reads() {
    semio_framework_async::block_on(async {
        let folder = std::path::PathBuf::from(std::env::var("SEMIO_TEST_ARTIFACT_DIR").expect("owned output")).join(format!("answered-{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        let storage = FolderEventLogStorage::new(folder.clone());
        let state = b"state".to_vec();
        for (edits, head) in [(1, false), (2, false), (3, true), (4, false), (4, false), (5, true)] {
            let carrier = semio_os_spr::DocumentArchivePack { parent_pack: b"genesis".to_vec(), parent_spr: sealed(edits, head.then_some(state.as_slice())).await, members: Vec::new() };
            let archive = semio_os_spr::encode_document_archive_bytes(&carrier).unwrap();
            let answered = storage.append_archive_history("a", "schema", &archive).await.unwrap();
            assert_eq!(storage.read_archive("a").await.unwrap(), Some(answered.clone()), "{edits} edits");
            std::thread::sleep(std::time::Duration::from_millis(200));
            assert_eq!(storage.read_archive("a").await.unwrap(), Some(answered), "{edits} edits, after everything that follows the save");
        }
        std::fs::remove_dir_all(folder).unwrap();
    });
}

#[test]
fn archive_creation_requires_authorization_at_the_locked_publication_point() {
    semio_framework_async::block_on(async {
        let cases: serde_json::Value = serde_json::from_str(include_str!("archive-authorization-cases.json")).unwrap();
        let root = std::path::PathBuf::from(std::env::var("SEMIO_TEST_ARTIFACT_DIR").expect("owned output"));
        for (index, row) in cases.as_array().unwrap().iter().enumerate() {
            let folder = root.join(format!("archive-authorization-{}-{index}", std::process::id()));
            std::fs::create_dir_all(&folder).unwrap();
            let storage = FolderEventLogStorage::new(folder.clone());
            if row["present"].as_bool().unwrap() {
                storage.write("original", "schema", b"old", b"old-history").await.unwrap();
            }
            let carrier = semio_os_spr::DocumentArchivePack { parent_pack: b"new".to_vec(), parent_spr: b"new-history".to_vec(), members: Vec::new() };
            let archive = semio_os_spr::encode_document_archive_bytes(&carrier).unwrap();
            let calls = std::cell::Cell::new(0);
            let result = storage.create_archive_if_absent_when("original", "schema", &archive, || {
                calls.set(calls.get() + 1);
                row["authorized"].as_bool().unwrap()
            }).await.unwrap();
            let outcome = match result { None => "revoked", Some(true) => "created", Some(false) => "present" };
            assert_eq!(outcome, row["result"].as_str().unwrap());
            assert_eq!(calls.get(), row["calls"].as_u64().unwrap());
            let stored = storage.read("original").await.unwrap().map(|(pack, _)| pack);
            assert_eq!(stored.as_deref(), row["stored"].as_str().map(str::as_bytes));
            assert_eq!(storage.events().unwrap().len(), if stored.is_some() { 1 } else { 0 });
            std::fs::remove_dir_all(folder).unwrap();
        }
    });
}
