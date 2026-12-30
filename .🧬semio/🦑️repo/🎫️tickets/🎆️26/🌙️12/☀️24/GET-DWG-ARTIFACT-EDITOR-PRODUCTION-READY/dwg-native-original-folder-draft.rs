//! 🧪 Held native archive-component test; it does not assert an original-source receipt.
//! Adapt the fixture path and test-only JSON decoder when integrating into native durability tests.

use semio_os_store_sync_folder::FolderEventLogStorage;

fn fixture_hex(value: &str) -> Vec<u8> {
    assert_eq!(value.len() % 2, 0);
    value.as_bytes().chunks_exact(2).map(|pair| {
        u8::from_str_radix(std::str::from_utf8(pair).unwrap(), 16).unwrap()
    }).collect()
}

#[test]
fn native_folder_reopen_checks_the_exact_current_document_archive() {
    semio_framework_async::block_on(async {
        let cases: serde_json::Value = serde_json::from_str(include_str!("dwg-native-original-recovery.cases.json")).unwrap();
        let initial = cases["cases"].as_array().unwrap().iter().find(|row| row["name"] == "exact committed restart").unwrap();
        let packet = &initial["committed"];
        let document = packet["identity"]["document"].as_str().unwrap();
        let carrier = semio_os_spr::DocumentArchivePack {
            parent_pack: fixture_hex(packet["sourceHex"].as_str().unwrap()),
            parent_spr: fixture_hex(packet["archiveHex"].as_str().unwrap()),
            members: Vec::new(),
        };
        let archive = semio_os_spr::encode_document_archive_bytes(&carrier).unwrap();
        let root = std::path::PathBuf::from(std::env::var("SEMIO_TEST_ARTIFACT_DIR").expect("owned output"));
        let folder = root.join(format!("original-archive-{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        {
            let storage = FolderEventLogStorage::new(folder.clone());
            assert!(storage.create_archive_if_absent(document, "fixture", &archive).await.unwrap());
        }
        let reopened = FolderEventLogStorage::new(folder.clone());
        assert_eq!(reopened.read_archive(document).await.unwrap().as_deref(), Some(archive.as_slice()));
        assert!(reopened.archive_matches(document, &archive, || false).unwrap());
        assert!(!reopened.archive_matches("doc-B", &archive, || false).unwrap());
        let mut changed = archive.clone();
        let last = changed.len() - 1;
        changed[last] ^= 1;
        assert!(!reopened.archive_matches(document, &changed, || false).unwrap());
        drop(reopened);
        std::fs::remove_dir_all(folder).unwrap();
    });
}
