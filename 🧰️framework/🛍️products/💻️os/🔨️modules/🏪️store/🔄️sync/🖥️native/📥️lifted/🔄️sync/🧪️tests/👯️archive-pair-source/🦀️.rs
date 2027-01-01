//! 👯️ An archive pair is read from its two source folders.

use super::*;

#[test]
fn archive_source_rejects_bytes_changed_after_the_seal() {
    let law: semio_framework_value::serde_json::Value = semio_framework_value::serde_json::from_str(include_str!("../../🧪️tests/pair-source.json")).unwrap();
    let fixture = &law["archiveSource"];
    let bytes = fixture["bytes"].as_str().unwrap().as_bytes();
    let digest = fixture["sha256"].as_str().unwrap();
    let sha256 = std::array::from_fn(|index| u8::from_str_radix(&digest[index * 2..index * 2 + 2], 16).unwrap());
    let prefix = fixture["prefix"].as_str().unwrap().as_bytes();
    let mut page = vec![0; fixture["pageBytes"].as_u64().unwrap() as usize];
    let path = std::env::temp_dir().join(format!("semio-archive-source-{}-{}", std::process::id(), std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos()));
    let seal = NativeFolderArchiveSeal { start: prefix.len() as u64, extent: bytes.len(), sha256 };
    std::fs::write(&path, [prefix, bytes].concat()).unwrap();
    let mut source = NativeFolderArchiveSource {
        file: File::open(&path).unwrap(), seal, reconstructed: None, offered: 0, digest: Default::default(), changed: false,
    };
    assert_eq!(source.read_next(&mut page, &|| true).unwrap_err().kind(), ErrorKind::Interrupted);
    let mut received = Vec::new();
    loop {
        let n = source.read_next(&mut page, &|| false).unwrap();
        if n == 0 { break; }
        received.extend_from_slice(&page[..n]);
    }
    assert_eq!(received, bytes);
    drop(source);
    let mut source = NativeFolderArchiveSource {
        file: File::open(&path).unwrap(), seal, reconstructed: None, offered: 0, digest: Default::default(), changed: false,
    };
    source.read_next(&mut page, &|| false).unwrap();
    let mut changed = bytes.to_vec();
    let changed_index = fixture["changeAt"].as_u64().unwrap() as usize;
    changed[changed_index] = fixture["replacement"].as_str().unwrap().as_bytes()[0];
    std::fs::write(&path, [prefix, changed.as_slice()].concat()).unwrap();
    while source.offered() + page.len() < bytes.len() {
        source.read_next(&mut page, &|| false).unwrap();
    }
    for _ in 0..2 {
        assert_eq!(source.read_next(&mut page, &|| false).unwrap_err().kind(), ErrorKind::InvalidData);
        assert!(source.offered() < bytes.len());
    }
    drop(source);
    std::fs::remove_file(path).unwrap();
}

#[test]
fn exact_pair_source_survives_interleaving_and_rejects_supersession() {
    let law: semio_framework_value::serde_json::Value = semio_framework_value::serde_json::from_str(include_str!("../../🧪️tests/pair-source.json")).unwrap();
    let text = |name: &str| law[name].as_str().unwrap();
    let path = std::env::temp_dir().join(format!("semio-pair-source-{}-{}", std::process::id(), std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos()));
    let storage = FolderEventLogStorage::new(path.clone());
    semio_framework_async::block_on(storage.write(text("document"), text("schema"), text("pack").as_bytes(), text("spr").as_bytes())).unwrap();
    assert_eq!(storage.open_pair_source(text("document"), text("schema"), 128, law["journalLimit"].as_u64().unwrap(), &mut FolderPairScanMeter::new(u64::MAX), &|| false).err().unwrap().kind()==ErrorKind::FileTooLarge,law["journalLimitRefused"].as_bool().unwrap());
    let mut limited=FolderPairScanMeter::new(law["readLimit"].as_u64().unwrap());
    assert_eq!(storage.open_pair_source(text("document"), text("schema"), 128, u64::MAX, &mut limited, &|| false).err().unwrap().kind(), ErrorKind::FileTooLarge);
    assert_eq!(limited.bytes_read(),law["readBeforeRefusal"].as_u64().unwrap());
    let mut meter=FolderPairScanMeter::new(u64::MAX);
    let mut source = storage.open_pair_source(text("document"), text("schema"), 128, u64::MAX, &mut meter, &|| false).unwrap().unwrap();
    assert!(meter.bytes_read()>limited.bytes_read());
    let seal = source.seal();
    let mut page = vec![0; law["pageBytes"].as_u64().unwrap() as usize];
    let mut pack = Vec::new();let mut spr = Vec::new();
    assert_eq!(source.read_pack_next(&mut page, &|| true).unwrap_err().kind(), ErrorKind::Interrupted);
    semio_framework_async::block_on(storage.write(text("other"), text("schema"), b"other-pack", b"other-spr")).unwrap();
    assert!(storage.pair_source_is_current(text("document"), text("schema"), seal, 128, u64::MAX, &mut FolderPairScanMeter::new(u64::MAX), &|| false).unwrap());
    loop { let n = source.read_pack_next(&mut page, &|| false).unwrap();if n == 0 { break }pack.extend_from_slice(&page[..n]); }
    let peek = source.peek_spr_next(&mut page, &|| false).unwrap().unwrap();let staged = page.clone();
    let mut foreign=storage.open_pair_source(text("document"),text("schema"),128,u64::MAX,&mut FolderPairScanMeter::new(u64::MAX),&||false).unwrap().unwrap();
    let foreign_peek=foreign.peek_spr_next(&mut page,&||false).unwrap().unwrap();
    assert_eq!(foreign.commit_spr_peek(peek).is_err(),law["foreignCommitRefused"].as_bool().unwrap());foreign.commit_spr_peek(foreign_peek).unwrap();drop(foreign);
    assert_eq!(source.staged_spr(foreign_peek).err().unwrap().kind(), ErrorKind::InvalidInput);
    assert_eq!(source.stage_spr_next(page.len(),&||true).err().unwrap().kind(),ErrorKind::Interrupted);
    let retry = source.peek_spr_next(&mut page, &|| false).unwrap().unwrap();
    assert_eq!(peek == retry && staged == page, law["peekRetrySame"].as_bool().unwrap());
    assert_eq!(source.read_spr_next(&mut page, &|| false).unwrap_err().kind(), ErrorKind::InvalidInput);
    spr.extend_from_slice(&staged[..NativeFolderPairSource::peek_length(peek)]);source.commit_spr_peek(peek).unwrap();
    assert_eq!(source.commit_spr_peek(peek).is_err(), law["duplicateCommitRefused"].as_bool().unwrap());
    loop { let n = source.read_spr_next(&mut page, &|| false).unwrap();if n == 0 { break }spr.extend_from_slice(&page[..n]); }
    assert_eq!(pack, text("pack").as_bytes());assert_eq!(spr, text("spr").as_bytes());
    assert_eq!(source.read_spr_next(&mut page, &|| true).unwrap_err().kind(), ErrorKind::Interrupted);
    semio_framework_async::block_on(storage.write(text("document"), text("schema"), text("replacementPack").as_bytes(), text("replacementSpr").as_bytes())).unwrap();
    assert!(!storage.pair_source_is_current(text("document"), text("schema"), seal, 128, u64::MAX, &mut FolderPairScanMeter::new(u64::MAX), &|| false).unwrap());
    assert_eq!(storage.open_pair_source(text("document"), "wrong", 128, u64::MAX, &mut FolderPairScanMeter::new(u64::MAX), &|| false).err().unwrap().kind(), ErrorKind::InvalidData);
    assert_eq!(storage.open_pair_source(text("document"), text("schema"), 1, u64::MAX, &mut FolderPairScanMeter::new(u64::MAX), &|| false).err().unwrap().kind(), ErrorKind::InvalidData);
    drop(source);std::fs::remove_dir_all(path).unwrap();
}

#[test]
fn archive_source_resolves_appended_history_and_rejects_stale_seals() {
    use super::super::{FolderEvent, DOCUMENT_APPEND_EVENT};
    let path = std::env::temp_dir().join(format!("semio-archive-append-{}-{}", std::process::id(), std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos()));
    let storage = FolderEventLogStorage::new(path.clone());
    let law: semio_framework_value::serde_json::Value = semio_framework_value::serde_json::from_str(include_str!("../../🧪️tests/pair-source.json")).unwrap();
    let fixture = &law["appendedArchive"];
    let mut archive = semio_os_spr::DocumentArchivePack { parent_pack: fixture["pack"].as_str().unwrap().as_bytes().to_vec(), parent_spr: fixture["base"].as_str().unwrap().as_bytes().to_vec(), members: Vec::new() };
    let bytes = semio_os_spr::encode_document_archive_bytes(&archive).unwrap();
    semio_framework_async::block_on(storage.write_archive("doc", "schema", &bytes)).unwrap();
    let original = storage.open_archive_source("doc", "schema", 4096, &|| false).unwrap().unwrap().seal();
    for tail in fixture["tails"].as_array().unwrap().iter().map(|tail| tail.as_str().unwrap().as_bytes()) {
        storage.append(&FolderEvent { kind: DOCUMENT_APPEND_EVENT, updated_at_ms: 0, key: "doc".into(), metadata: "schema".into(), primary: tail.into(), secondary: Vec::new() }).unwrap();
        archive.parent_spr.extend_from_slice(tail);
    }
    assert_eq!(archive.parent_spr, fixture["expectedHistory"].as_str().unwrap().as_bytes());
    assert!(!storage.archive_source_is_current("doc", "schema", original, 4096, &|| false).unwrap());
    let mut source = storage.open_archive_source("doc", "schema", 4096, &|| false).unwrap().unwrap();
    let mut page = [0; 3];
    let mut received = Vec::new();
    loop { let n = source.read_next(&mut page, &|| false).unwrap(); if n == 0 { break; } received.extend_from_slice(&page[..n]); }
    assert_eq!(received, semio_os_spr::encode_document_archive_bytes(&archive).unwrap());
    assert_eq!(storage.open_archive_source("doc", "schema", bytes.len(), &|| false).err().unwrap().kind(), ErrorKind::InvalidData);
    assert_eq!(storage.open_archive_source("doc", "wrong", 4096, &|| false).err().unwrap().kind(), ErrorKind::InvalidData);
    semio_framework_async::block_on(storage.write("doc", "schema", b"new", b"spr")).unwrap();
    assert!(storage.open_archive_source("doc", "schema", 4096, &|| false).unwrap().is_none());
    drop(source);
    std::fs::remove_dir_all(path).unwrap();
}
