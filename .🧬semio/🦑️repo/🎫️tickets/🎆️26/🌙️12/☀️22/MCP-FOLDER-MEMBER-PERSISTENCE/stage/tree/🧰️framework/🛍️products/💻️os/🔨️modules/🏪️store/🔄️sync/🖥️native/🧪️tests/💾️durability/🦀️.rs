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
        let outcome = storage.append_checked_with_sync(&event(b"new"), Some(Some((b"old", b"spr"))), None, |file| {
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
fn member(row: &[&str], revision: &str) -> semio_os_spr::OwnedDocumentMemberPackEntry {
    let (genesis, edits) = revision.split_once('+').unwrap_or((revision, "0"));
    let log = semio_os_spr::HistoryLog {
        doc_id: row[1].into(),
        schema: "schema".into(),
        edits: (0..edits.parse::<usize>().unwrap()).map(|index| semio_os_spr::HistoryEdit { id: format!("edit-{index}"), actor: None, started_at: "2024-01-15T10:30:00Z".into(), finished_at: None, verb: None, line: None, ops: vec![semio_os_spr::OpPayload { text: None, binary: Some(vec![1]) }], inverse: Vec::new(), meta: None, lane: None }).collect(),
        ..Default::default()
    };
    let envelope_pack = semio_framework_async::block_on(async {
        let spr = semio_os_spr::encode_history(&log, &semio_os_spr::EncodeOptions::default()).await.unwrap();
        semio_os_store_text_io::encode_document_pack_bytes(genesis.as_bytes(), &spr).await
    });
    let reference = |id: &str| semio_os_spr::DocumentArchiveArtifactRef { artifact_id: id.into(), ..Default::default() };
    semio_os_spr::OwnedDocumentMemberPackEntry { ordinal: 0, reference: reference(row[1]), owner: semio_os_spr::DocumentArchiveOwnerRef { parent: reference(if row[2].is_empty() { "a" } else { row[2] }), slot: "slot".into(), child_id: row[1].into() }, envelope_pack }
}
fn members(rows: &[Vec<&str>], column: usize) -> Vec<semio_os_spr::OwnedDocumentMemberPackEntry> {
    rows.iter().filter(|row| !row[column].is_empty()).enumerate().map(|(ordinal, row)| semio_os_spr::OwnedDocumentMemberPackEntry { ordinal: ordinal as u32, ..member(row, row[column]) }).collect()
}
#[test]
fn folder_member_saves_match_neutral_vectors() {
    let root = std::path::PathBuf::from(std::env::var("SEMIO_TEST_ARTIFACT_DIR").expect("owned test output"));
    let rows = include_str!("members.csv").lines().skip(1).map(|line| line.split(',').collect::<Vec<_>>()).collect::<Vec<_>>();
    for save in include_str!("saves.csv").lines().skip(1).map(|line| line.split(',').collect::<Vec<_>>()) {
        let (case, archived) = (save[0], save[2] == "1");
        let rows = rows.iter().filter(|row| row[0] == case).cloned().collect::<Vec<_>>();
        let (stored, live) = (members(&rows, 3), members(&rows, 5));
        let (mut loads, mut refusals) = (0, save[3].parse::<usize>().unwrap());
        let roster = FolderMemberRoster::load(&stored, |supplied: &[semio_os_spr::OwnedDocumentMemberPackEntry]| {
            loads += 1;
            if refusals > 0 { refusals -= 1; return Err("refused"); }
            assert!(supplied.iter().enumerate().all(|(index, member)| member.ordinal as usize == index), "{case}: dense ordinals");
            Ok(Some(rows.iter().filter_map(|row| supplied.iter().find(|member| member.reference.artifact_id == row[1]).cloned().or_else(|| (!row[4].is_empty()).then(|| member(row, row[4])))).collect()))
        }, |_| false).unwrap().expect("a readable guest has a roster");
        assert_eq!(loads.to_string(), save[5], "{case}: loads");
        let (previous, next) = (roster.stored(&stored), roster.stored(&live));
        assert_eq!(next.iter().map(|member| member.reference.artifact_id.as_str()).collect::<Vec<_>>(), rows.iter().filter(|row| row[6] == "1").map(|row| row[1]).collect::<Vec<_>>(), "{case}: stored members");

        let folder = root.join(format!("members-{case}-{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        semio_framework_async::block_on(async {
            let storage = FolderEventLogStorage::new(folder.clone());
            let baseline = archived.then(|| semio_os_spr::encode_document_archive_bytes(&semio_os_spr::DocumentArchivePack { parent_pack: b"pack".to_vec(), parent_spr: b"spr".to_vec(), members: stored.clone() }).unwrap());
            match &baseline { Some(archive) => storage.write_archive("a", "schema", archive).await.unwrap(), None => storage.write("a", "schema", b"pack", b"spr").await.unwrap() }
            if save[4] == "stale" { storage.write("a", "schema", b"pack", b"peer").await.unwrap(); }
            let events = storage.events().unwrap().len();
            let document = semio_os_spr::DocumentArchivePack { parent_pack: b"pack".to_vec(), parent_spr: if save[1] == "edited" { b"spr1".to_vec() } else { b"spr".to_vec() }, members: next };
            let write = if save[1] == "same" && same_folder_members(&previous, &document.members) { "none" } else {
                match storage.write_document_if_current("a", "schema", (b"pack", b"spr"), baseline.as_deref(), &document).await.unwrap() {
                    None => "conflict",
                    Some(None) => "pair",
                    Some(Some(archive)) => {
                        assert_eq!(semio_os_spr::decode_document_archive_bytes(&archive).await.unwrap(), document, "{case}: archive");
                        assert_eq!(storage.read_archive("a").await.unwrap(), Some(archive), "{case}: published archive");
                        "archive"
                    }
                }
            };
            assert_eq!(write, save[6], "{case}: write");
            let written = matches!(write, "pair" | "archive");
            assert_eq!(storage.events().unwrap().len(), events + usize::from(written), "{case}: one event per save");
            if written { assert_eq!(storage.read("a").await.unwrap(), Some((document.parent_pack, document.parent_spr)), "{case}: parent"); }
        });
        std::fs::remove_dir_all(folder).unwrap();
    }
}
#[test]
fn unreadable_and_stopped_folder_loads_keep_no_roster() {
    let stored = [member(&["", "drawing", ""], "0")];
    let mut supplied = Vec::new();
    assert!(FolderMemberRoster::load(&stored, |members: &[_]| { supplied.push(members.len()); Ok::<_, &str>(None) }, |_| false).unwrap().is_none());
    assert_eq!(supplied, [0, 1], "an unreadable guest holds every stored member");
    let mut loads = 0;
    assert_eq!(FolderMemberRoster::load(&stored, |_: &[_]| { loads += 1; Err("cancelled") }, |fault| *fault == "cancelled").err(), Some("cancelled"));
    assert_eq!(loads, 1, "a cancelled load is not retried");
}
#[test]
fn folder_archives_refuse_writers_that_do_not_hold_the_newest_event() {
    semio_framework_async::block_on(async {
        let folder = std::path::PathBuf::from(std::env::var("SEMIO_TEST_ARTIFACT_DIR").expect("owned output")).join(format!("archive-{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        let storage = FolderEventLogStorage::new(folder.clone());
        let document = |pack: &[u8], child: Option<&[u8]>| semio_os_spr::DocumentArchivePack { parent_pack: pack.to_vec(), parent_spr: b"spr".to_vec(), members: child.into_iter().map(|child| semio_os_spr::OwnedDocumentMemberPackEntry { envelope_pack: child.to_vec(), ..Default::default() }).collect() };
        storage.write("a", "schema", b"old", b"spr").await.unwrap();
        let first = storage.write_document_if_current("a", "schema", (b"old", b"spr"), None, &document(b"new", Some(b"child"))).await.unwrap().unwrap().unwrap();
        assert!(!storage.write_if_current("a", "schema", Some((b"old", b"spr")), b"bad", b"bad").await.unwrap());
        assert!(!storage.write_if_current("a", "schema", Some((b"new", b"spr")), b"bad", b"bad").await.unwrap(), "a pair writer never drops members");
        assert!(storage.write_document_if_current("a", "schema", (b"new", b"spr"), None, &document(b"bad", None)).await.unwrap().is_none());
        let second = storage.write_document_if_current("a", "schema", (b"new", b"spr"), Some(&first), &document(b"new", Some(b"edited child"))).await.unwrap().unwrap().unwrap();
        assert!(storage.write_document_if_current("a", "schema", (b"new", b"spr"), Some(&first), &document(b"bad", None)).await.unwrap().is_none());
        assert_eq!(storage.read_archive("a").await.unwrap(), Some(second));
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
