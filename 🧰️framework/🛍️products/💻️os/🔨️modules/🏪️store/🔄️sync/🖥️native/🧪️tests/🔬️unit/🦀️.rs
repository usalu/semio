//! 🔬️ Folder golden frame and archive image reference laws of the native actor.

#[cfg(not(target_arch = "wasm32"))]
mod folder_golden {
    use semio_os_store_sync_native::FolderEventLogStorage;

    struct TestDirectory(std::path::PathBuf);

    impl TestDirectory {
        fn new() -> Self {
            let nonce = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos();
            let path = std::env::temp_dir().join(format!("semio-folder-golden-{}-{nonce}", std::process::id()));
            std::fs::create_dir(&path).unwrap();
            Self(path)
        }
    }

    impl Drop for TestDirectory {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    #[cfg(not(target_arch = "wasm32"))]
    #[semio_framework_async_macros::async_test]
    async fn native_folder_reads_the_shared_browser_archive_frame_and_latest_pair() {
        let frames = include_bytes!("../../../../../🧑‍💻dev/🧪️tests/📜️event-log-stream/🧫️archive-frame.bin");
        let first_length = u64::from_le_bytes(frames[8..16].try_into().unwrap()) as usize + 24;
        let dir = TestDirectory::new();
        std::fs::create_dir(dir.0.join(".semio")).unwrap();
        let path = dir.0.join(".semio/events.semio");
        std::fs::write(&path, &frames[..first_length]).unwrap();
        let storage = FolderEventLogStorage::new(dir.0.clone());
        assert_eq!(storage.read_archive("doc-1").await.unwrap(), Some(vec![0, 1, 127, 128, 255]));
        std::fs::write(path, frames).unwrap();
        assert_eq!(storage.read_archive("doc-1").await.unwrap(), None);
    }

}

#[cfg(not(target_arch = "wasm32"))]
mod archive_images {
    use semio_os_store_sync_native::native_actor::ArtifactActor;
    use semio_framework_blob_folder::BlobFolder;
    use semio_framework_pixels_tiles::EncodeJob;
    use semio_os_spr::ImageReference;
    use semio_os_store_backbone::ChannelBackbone;
    use semio_os_store_sync::{artifact_mailbox_pair, image_reference_lines, ArtifactActorConfig, ArtifactActorMsg, ArtifactEvent, PersistenceBinding};
    use std::collections::BTreeMap;
    use std::sync::{Arc, RwLock};

    const DOCUMENT: &str = "references-1";
    const SCHEMA: &str = "s.test.root/1/*";

    struct Folder(std::path::PathBuf);

    impl Folder {
        fn new(name: &str) -> Self {
            let nonce = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos();
            let path = std::env::temp_dir().join(format!("semio-references-{name}-{}-{nonce}", std::process::id()));
            std::fs::create_dir(&path).unwrap();
            Self(path)
        }
    }

    impl Drop for Folder {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    async fn actor(folder: &Folder) -> (ArtifactActor, tokio::sync::broadcast::Receiver<ArtifactEvent>) {
        let (_, remote) = ChannelBackbone::pair(DOCUMENT).await;
        let (_, receiver) = artifact_mailbox_pair();
        let (events, observed) = tokio::sync::broadcast::channel(64);
        let pool = Arc::new(semio_framework_async::WorkerPool::new(semio_framework_async::WorkerPoolConfig::new(semio_framework_async::ProcessKind::InteractiveNative, 1)));
        let actor_identity_grant = semio_framework_value::RetainedCloneGrant { maximum_items: 1024, maximum_copy_bytes: 65536, maximum_capacity_bytes: 65536, maximum_release_bytes: 65536, maximum_depth: 64 };
        let config = ArtifactActorConfig { actor_identity_grant, document_id: DOCUMENT.into(), schema: SCHEMA.into(), bindings: vec![PersistenceBinding::Folder { path: folder.0.clone() }], watch_external: false, actor: "local".into() };
        let mut actor = ArtifactActor::new(pool, config, remote, receiver, events, Arc::new(RwLock::new(None)), Arc::new(RwLock::new(None)), None, semio_framework_async::CancelToken::root_now()).await;
        actor.setup_test().await;
        (actor, observed)
    }

    async fn archive() -> Vec<u8> {
        let spr = semio_os_store_text_io::text_format::empty_document_spr(DOCUMENT, SCHEMA).await;
        semio_os_spr::encode_document_archive_bytes(&semio_os_spr::DocumentArchivePack { parent_pack: b"pack".to_vec(), parent_spr: spr, members: Vec::new() }).unwrap()
    }

    fn images() -> (Vec<ImageReference>, BTreeMap<[u8; 32], Vec<u8>>) {
        let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../🫧️blob-transfer/🧪️tests/🧫️fixtures/🖼️references/🔣️.json")).unwrap();
        let mut blobs = BTreeMap::new();
        let references = (0..fixture["images"].as_u64().unwrap())
            .map(|at| {
                let mut job = EncodeJob::new(1, 1).unwrap();
                job.step(&[at as u8, (at >> 8) as u8, 7, 255], &mut blobs, usize::MAX).unwrap();
                let image = job.result().unwrap();
                ImageReference { root: image.root, width: image.width, height: image.height }
            })
            .collect();
        (references, blobs)
    }

    fn place(folder: &BlobFolder, address: &[u8; 32], bytes: &[u8]) {
        let path = folder.path(address);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, bytes).unwrap();
    }

    #[semio_framework_async_macros::async_test]
    async fn an_archive_of_thousands_of_images_is_written_only_with_all_of_them() {
        let directory = Folder::new("all");
        let (references, blobs) = images();
        let store = BlobFolder::in_folder(&directory.0);
        let last = references.last().unwrap().root;
        for (address, bytes) in blobs.iter().filter(|(address, _)| **address != last) {
            place(&store, address, bytes);
        }
        let (mut actor, _observed) = actor(&directory).await;
        let lines = image_reference_lines(&references);
        actor.handle_test_cmd(ArtifactActorMsg::LocalDocumentArchive { archive: archive().await, references: lines }).await;
        assert_eq!(actor.folder_writes_test(), 0, "one image of thousands is missing");
        assert!(!actor.folder_write_acknowledgment_test().0);
        place(&store, &last, &blobs[&last]);
        actor.retry_folder_write_test().await;
        assert_eq!(actor.folder_writes_test(), 1);
        assert!(actor.folder_write_acknowledgment_test().0);
    }

    #[semio_framework_async_macros::async_test]
    async fn archive_byte_tree_waits_for_missing_pages_and_survives_reopen() {
        use semio_framework_replication_mutation::{ByteTreeReader, ByteTreeWriter, StoredReference};
        let directory = Folder::new("byte-tree");
        let store = BlobFolder::in_folder(&directory.0);
        let bytes: Vec<u8> = (0..144_038).map(|index| (index / 65_536) as u8).collect();
        let mut pages = Vec::new();
        let mut writer = ByteTreeWriter::default();
        writer.push(&bytes, &mut |hash, bytes| pages.push((hash, bytes))).unwrap();
        let reference = writer.finish(&mut |hash, bytes| pages.push((hash, bytes))).unwrap();
        for (hash, page) in &pages[1..] { place(&store, hash, page); }
        let line = StoredReference::line(&[reference.into()]).unwrap();
        let (mut actor, _) = actor(&directory).await;
        actor.handle_test_cmd(ArtifactActorMsg::LocalDocumentArchive { archive: archive().await, references: vec![line] }).await;
        assert_eq!(actor.folder_writes_test(), 0);
        place(&store, &pages[0].0, &pages[0].1);
        actor.retry_folder_write_test().await;
        assert_eq!(actor.folder_writes_test(), 1);
        drop(actor);
        let reopened = BlobFolder::in_folder(&directory.0);
        let mut reader = ByteTreeReader::new(&reference).unwrap();
        while let Some(link) = reader.next() { reader.accept(&BlobFolder::read_content(&[&reopened], &link.hash).unwrap()).unwrap(); }
        assert_eq!(reader.into_bytes().unwrap(), bytes);
    }

    /// 📨️ One operation another author made.
    fn received(id: usize) -> semio_os_spr::MutationEnvelope {
        let payload = || semio_framework_value::paged::PagedBytes::try_from_slice(&[7; 4]).expect("payload pages");
        semio_os_spr::MutationEnvelope {
            mutation_id: semio_os_spr::MutationId(format!("op-{id}")),
            document_id: semio_os_spr::ArtifactId(DOCUMENT.into()),
            actor: semio_os_spr::ActorId("peer".into()),
            dependencies: Vec::new(),
            observed: None,
            target: Vec::new(),
            diff: semio_os_spr::ArtifactDiff { schema: semio_os_spr::SchemaId(SCHEMA.into()), payload: payload() },
            inverse: semio_os_spr::InverseMutation { schema: semio_os_spr::SchemaId(SCHEMA.into()), payload: payload() },
            timestamp: semio_os_spr::HybridLogicalTimestamp { actor: 1, physical_ms: id as u64 + 1, logical: 0 },
            transaction: None,
            verb: None,
            line: None,
            references: None,
        }
    }

    /// 🚧️ A folder file one operation above the bound opens and is not grown by what arrives (fixture `🚧️history-room`).
    #[semio_framework_async_macros::async_test]
    async fn a_folder_file_above_the_bound_is_not_grown_by_received_operations() {
        let law: serde_json::Value = serde_json::from_str(include_str!("../../../../🧪️tests/🧫️fixtures/🚧️history-room/🔣️.json")).expect("history room law");
        let number = |name: &str| law["folder"][name].as_u64().expect("count") as usize;
        let (limit, held) = (number("limit"), number("held"));
        let mut edits = Vec::new();
        for id in 0..held {
            edits.push(semio_os_store_sync::history_edit_from_envelope(&received(id)).await);
        }
        let empty = semio_os_store_text_io::text_format::empty_document_spr(DOCUMENT, SCHEMA).await;
        let spr = semio_os_store_text_io::text_format::append_history_events_to_spr(&empty, &edits, &[]).await.expect("history");
        let bytes = semio_os_spr::encode_document_archive_bytes(&semio_os_spr::DocumentArchivePack { parent_pack: b"pack".to_vec(), parent_spr: spr, members: Vec::new() }).unwrap();
        let directory = Folder::new("above-bound");
        let (mut actor, _observed) = actor(&directory).await;
        actor.handle_test_cmd(ArtifactActorMsg::LocalDocumentArchive { archive: bytes, references: Vec::new() }).await;
        assert_eq!(actor.folder_writes_test(), 1);
        actor.limit_history_identities(limit);
        actor.persist_received(&[received(held)]).await;
        assert_eq!(actor.folder_writes_test(), 1, "nothing is added to a file above the bound");
        actor.limit_history_identities(held + number("received"));
        actor.persist_received(&[received(held)]).await;
        assert_eq!(actor.folder_writes_test(), 2, "below the bound it is written");
    }

    #[semio_framework_async_macros::async_test]
    async fn received_byte_reference_waits_for_its_tree_before_folder_log() {
        use semio_framework_replication_mutation::{ByteTreeWriter, StoredReference};
        let directory = Folder::new("received-byte");
        let store = BlobFolder::in_folder(&directory.0);
        let mut pages = Vec::new();
        let mut writer = ByteTreeWriter::default();
        writer.push(&vec![19; 70_000], &mut |hash, bytes| pages.push((hash, bytes))).unwrap();
        let reference = writer.finish(&mut |hash, bytes| pages.push((hash, bytes))).unwrap();
        let (mut actor, _) = actor(&directory).await;
        actor.handle_test_cmd(ArtifactActorMsg::LocalDocumentArchive { archive: archive().await, references: Vec::new() }).await;
        assert_eq!(actor.folder_writes_test(), 1);
        let mut event = received(0);
        event.references = StoredReference::line(&[reference.into()]);
        actor.persist_received(&[event]).await;
        assert_eq!(actor.folder_writes_test(), 1);
        for (hash, page) in &pages { place(&store, hash, page); }
        actor.retry_folder_write_test().await;
        assert_eq!(actor.folder_writes_test(), 2);
    }

    #[semio_framework_async_macros::async_test]
    async fn an_archive_with_a_line_that_cannot_be_read_is_not_written() {
        let directory = Folder::new("broken");
        let (mut actor, mut observed) = actor(&directory).await;
        let good = format!("{}:1x1", "a".repeat(64));
        actor.handle_test_cmd(ArtifactActorMsg::LocalDocumentArchive { archive: archive().await, references: vec![good, "zz".into()] }).await;
        assert_eq!(actor.folder_writes_test(), 0);
        assert!(!actor.folder_write_acknowledgment_test().0);
        let mut conflicts = Vec::new();
        while let Ok(event) = observed.try_recv() {
            if let ArtifactEvent::Conflict(message) = event {
                conflicts.push(message.code.0);
            }
        }
        assert!(conflicts.iter().any(|code| code == "blob.references-unreadable"), "{conflicts:?}");
    }
    #[semio_framework_async_macros::async_test]
    async fn operation_admission_distinguishes_unowned_pending_and_stored_archives() {
        use semio_framework_replication_mutation::{ByteTreeWriter, StoredReference};
        use semio_os_store_sync_native::native_actor::PersistenceAdmission;
        let law: serde_json::Value = serde_json::from_str(include_str!("🧫️persistence-admission.json")).unwrap();
        let (_, remote) = ChannelBackbone::pair(DOCUMENT).await;
        let (_, receiver) = artifact_mailbox_pair();
        let (events, _) = tokio::sync::broadcast::channel(16);
        let pool = Arc::new(semio_framework_async::WorkerPool::new(semio_framework_async::WorkerPoolConfig::new(semio_framework_async::ProcessKind::InteractiveNative, 1)));
        let actor_identity_grant = semio_framework_value::RetainedCloneGrant { maximum_items: 1024, maximum_copy_bytes: 65536, maximum_capacity_bytes: 65536, maximum_release_bytes: 65536, maximum_depth: 64 };
        let config = ArtifactActorConfig { actor_identity_grant, document_id: DOCUMENT.into(), schema: SCHEMA.into(), bindings: Vec::new(), watch_external: false, actor: "local".into() };
        let mut detached = ArtifactActor::new(pool, config, remote, receiver, events, Arc::new(RwLock::new(None)), Arc::new(RwLock::new(None)), None, semio_framework_async::CancelToken::root_now()).await;
        assert_eq!(detached.persist_operations_test(&[received(39)]).await.as_str(), law["cases"]["noFolder"].as_str().unwrap());
        let directory = Folder::new("admission");
        let (mut actor, _) = actor(&directory).await;
        let event = received(40);
        assert_eq!(actor.persist_operations_test(std::slice::from_ref(&event)).await.as_str(), law["cases"]["missingBaseline"].as_str().unwrap());
        actor.handle_test_cmd(ArtifactActorMsg::LocalDocumentArchive { archive: archive().await, references: Vec::new() }).await;
        let mut malformed = received(41); malformed.references = Some("invalid".into());
        assert_eq!(actor.persist_operations_test(&[malformed]).await.as_str(), law["cases"]["invalidReference"].as_str().unwrap());
        assert_eq!(actor.persist_operations_test(std::slice::from_ref(&event)).await.as_str(), law["cases"]["stored"].as_str().unwrap());
        assert_eq!(actor.persist_operations_test(std::slice::from_ref(&event)).await, PersistenceAdmission::AlreadyPresent);
        let writes_before_refusal = actor.folder_writes_test();
        let mut foreign = received(44); foreign.diff.schema.0 = "foreign.schema".into();
        assert_eq!(actor.persist_atomic_operations_test(&[foreign]).await, PersistenceAdmission::Refused);
        let mut transition = received(45); transition.diff.schema.0 = semio_os_spr::HISTORY_TRANSITION_SCHEMA.into();
        assert_eq!(actor.persist_atomic_operations_test(&[transition]).await, PersistenceAdmission::Refused);
        assert_eq!(actor.folder_writes_test(), writes_before_refusal);
        let fresh = received(43);
        assert_eq!(actor.persist_atomic_operations_test(&[fresh.clone(), event]).await, PersistenceAdmission::Refused);
        assert_eq!(actor.persist_operations_test(&[fresh]).await, PersistenceAdmission::Persisted);
        let mut pages = Vec::new(); let mut writer = ByteTreeWriter::default();
        writer.push(format!("admission-{}", std::process::id()).as_bytes(), &mut |hash, bytes| pages.push((hash, bytes))).unwrap();
        let reference = writer.finish(&mut |hash, bytes| pages.push((hash, bytes))).unwrap();
        let mut pending = received(42); pending.references = StoredReference::line(&[reference.into()]);
        assert!(actor.admit_references_test(std::slice::from_ref(&pending)).await);
        assert_eq!(actor.persist_operations_test(&[pending]).await.as_str(), law["cases"]["missingBlob"].as_str().unwrap());
        let store = BlobFolder::in_folder(&directory.0); for (hash, bytes) in &pages { place(&store, hash, bytes); }
        actor.retry_folder_write_test().await;
        assert!(actor.folder_write_acknowledgment_test().0);
    }

}
