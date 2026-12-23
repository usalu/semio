mod tests {
    use super::*;

    struct PageLifecycleFixture {
        pattern_modulo: usize,
        pattern_addend: usize,
        lengths: Vec<usize>,
    }

    fn page_lifecycle_fixture() -> PageLifecycleFixture {
        let mut fixture: serde_json::Value = serde_json::from_str(include_str!("../../../🧪️tests/🧫️fixtures/🧬️page-lifecycle/🔣️.json")).unwrap();
        PageLifecycleFixture {
            pattern_modulo: serde_json::from_value(fixture["pattern_modulo"].take()).unwrap(),
            pattern_addend: serde_json::from_value(fixture["pattern_addend"].take()).unwrap(),
            lengths: serde_json::from_value(fixture["lengths"].take()).unwrap(),
        }
    }

    async fn pages(bytes: &[u8]) -> DbIoPages {
        db_io_registry::db_io_copy_pages(bytes).unwrap().await.unwrap()
    }

    async fn assert_payload_roundtrip(storage: &LogStorage, bytes: Vec<u8>) {
        let expected_hash = ContentHash(*semio_framework_hash::hash(&bytes).as_bytes());
        assert!(matches!(storage.get(&expected_hash).await, Err(DbError::NotFound(_))));
        let hash = storage.put(pages(&bytes).await).await.unwrap();
        assert_eq!(hash, expected_hash);
        assert!(storage.contains(&hash).await.unwrap());
        assert_eq!(storage.len(&hash).await.unwrap(), bytes.len() as u64);
        let mut fetched = storage.get(&hash).await.unwrap();
        assert_eq!(fetched, bytes);
        while fetched.close_step().unwrap().is_some() {}
        storage.delete(&hash).await.unwrap();
        assert!(!storage.contains(&hash).await.unwrap());
        assert!(matches!(storage.get(&hash).await, Err(DbError::NotFound(_))));
    }

    #[semio_framework_async_macros::async_test]
    async fn pinned_source_reads_the_law_pages_and_refuses_delete_until_released() {
        let law: serde_json::Value = serde_json::from_str(include_str!("./🔣️source-pages.json")).unwrap();
        let rows = law.as_array().unwrap();
        let text: Vec<u8> = rows.iter().flat_map(|row| hex(row["hex"].as_str().unwrap())).collect();
        let storage = LogStorage::open_in_memory(db_io_driver::db_io_test_pool()).await.unwrap();
        let hash = storage.put(pages(&text).await).await.unwrap();
        let mut source = storage.open_payload_source(&hash).await.unwrap();
        assert_eq!(source.length(), text.len() as u64);
        for row in rows {
            let mut read = db_io_driver::read_db_io_payload_source(&mut source, row["offset"].as_u64().unwrap(), row["length"].as_u64().unwrap() as u32).await.unwrap();
            assert_eq!(read, hex(row["hex"].as_str().unwrap()));
            while read.close_step().unwrap().is_some() {}
        }
        assert!(matches!(storage.delete(&hash).await, Err(DbError::Unavailable(_))));
        db_io_driver::close_db_io_payload_source(source).await.unwrap();
        drop(storage.open_payload_source(&hash).await.unwrap());
        storage.delete(&hash).await.unwrap();
        assert!(matches!(storage.open_payload_source(&hash).await, Err(DbError::NotFound(_))));
        storage.close().await.unwrap();
    }

    fn hex(value: &str) -> Vec<u8> {
        (0..value.len()).step_by(2).map(|index| u8::from_str_radix(&value[index..index + 2], 16).unwrap()).collect()
    }

    #[test]
    fn log_records_are_keyed_by_length_prefixed_documents_and_ordered_numbers() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!("./🔣️stage.json")).unwrap();
        let operation = fixture["operation"].as_u64().unwrap();
        let first = counted_key("a", 2);
        let second = counted_key("a", 10);
        let longer = counted_key("ab", 1);
        assert!(first < second && second < longer);
        assert!(first.starts_with(&document_prefix("a")) && !longer.starts_with(&document_prefix("a")));
        assert_eq!(number_of(&second).unwrap(), 10);
        let executor = LogDbIoExecutor::new(DbIoText::try_from_str(":memory:").unwrap(), true, OpenHandle::default());
        executor.stages().insert(operation, Stage { bytes: vec![0xde, 0xad], number: 0 });
        assert!(executor.stages().get(&operation).is_some_and(|stage| stage.bytes == [0xde, 0xad]));
        assert_eq!(executor.take_stage(operation), [0xde, 0xad]);
        assert!(executor.take_stage(operation).is_empty());
        assert_eq!(lease_parts(&lease_value(7, "holder")).unwrap(), (7, "holder".to_string()));
    }

    #[semio_framework_async_macros::async_test]
    async fn file_storage_survives_reopen_and_rejects_foreign_files() {
        let base = std::env::var_os("SEMIO_TEST_ARTIFACT_DIR").map(std::path::PathBuf::from).expect("caller-owned test artifact directory required");
        let nonce = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos();
        let root = base.join(format!("log-reopen-{}-{nonce}", std::process::id()));
        std::fs::create_dir_all(&root).unwrap();
        let path = root.join("reopen.log");
        let storage = LogStorage::open(db_io_driver::db_io_test_pool(), &path).await.unwrap();
        let hash = storage.put(pages(b"persisted").await).await.unwrap();
        let document: ArtifactId = "reopen".into();
        storage.write_generation(&document, 3, pages(b"generation").await).await.unwrap();
        storage.close().await.unwrap();
        drop(storage);
        let reopened = LogStorage::open(db_io_driver::db_io_test_pool(), &path).await.unwrap();
        assert_eq!(reopened.get(&hash).await.unwrap(), b"persisted");
        assert_eq!(reopened.latest_generation(&document).await.unwrap(), Some(3));
        reopened.close().await.unwrap();
        let foreign = root.join("foreign.log");
        std::fs::write(&foreign, b"SQLite format 3\0 not a semio log").unwrap();
        assert!(LogStorage::open(db_io_driver::db_io_test_pool(), &foreign).await.is_err());
        std::fs::remove_dir_all(root).unwrap();
    }

    #[semio_framework_async_macros::async_test]
    async fn a_cancelled_open_stops_the_replay_and_an_open_reports_its_progress() {
        let base = std::env::var_os("SEMIO_TEST_ARTIFACT_DIR").map(std::path::PathBuf::from).expect("caller-owned test artifact directory required");
        let nonce = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos();
        let root = base.join(format!("log-open-handle-{}-{nonce}", std::process::id()));
        std::fs::create_dir_all(&root).unwrap();
        let path = root.join("open.log");
        let storage = LogStorage::open(db_io_driver::db_io_test_pool(), &path).await.unwrap();
        storage.put(pages(b"persisted").await).await.unwrap();
        storage.close().await.unwrap();
        drop(storage);
        let cancelled = OpenHandle::default();
        cancelled.cancel();
        assert!(LogStorage::open_with(db_io_driver::db_io_test_pool(), &path, cancelled.clone()).await.is_err());
        assert_eq!(cancelled.progress().phase, OpenPhase::Pending);
        let observed = OpenHandle::default();
        let reopened = LogStorage::open_with(db_io_driver::db_io_test_pool(), &path, observed.clone()).await.unwrap();
        let progress = observed.progress();
        assert_eq!(progress.phase, OpenPhase::Replay);
        assert!(progress.total > 0 && progress.done == progress.total);
        reopened.close().await.unwrap();
        std::fs::remove_dir_all(root).unwrap();
    }

    #[semio_framework_async_macros::async_test]
    async fn payload_roundtrip_obeys_neutral_page_boundaries_and_arbitrary_bytes() {
        let fixture = page_lifecycle_fixture();
        let storage = LogStorage::open_in_memory(db_io_driver::db_io_test_pool()).await.unwrap();

        assert_payload_roundtrip(&storage, Vec::new()).await;
        for length in fixture.lengths {
            let bytes = (0..length).map(|index| (index % fixture.pattern_modulo + fixture.pattern_addend) as u8).collect();
            assert_payload_roundtrip(&storage, bytes).await;
        }
        let mut arbitrary = (0..DB_IO_PAGE_BYTES + 1).map(|index| (index % 251 + 1) as u8).collect::<Vec<_>>();
        arbitrary[..5].copy_from_slice(&[0x00, 0xff, 0x80, 0xc3, 0x28]);
        arbitrary[DB_IO_PAGE_BYTES - 1] = 0;
        assert_payload_roundtrip(&storage, arbitrary).await;

        drop(storage);
    }

    #[semio_framework_async_macros::async_test]
    async fn typed_lane_is_lossless_at_page_boundary_and_zero() {
        let storage = LogStorage::open_in_memory(db_io_driver::db_io_test_pool()).await.unwrap();
        let document: ArtifactId = "typed-log".into();
        let writer = storage.acquire_writer(&document).await.unwrap();
        storage.create_segment(&writer, 0).await.unwrap();
        let bytes = vec![0x5a; DB_IO_PAGE_BYTES + 1];
        assert_eq!(storage.append(&writer, 0, pages(&bytes).await).await.unwrap(), bytes.len() as u64);
        assert_eq!(storage.read(&document, 0, ByteRange { offset: 0, len: bytes.len() as u64 }).await.unwrap(), bytes);
        let hash = storage.put(pages(&[]).await).await.unwrap();
        assert_eq!(storage.get(&hash).await.unwrap(), b"");
        writer.release().await.unwrap();
        storage.close().await.unwrap();
    }

    #[semio_framework_async_macros::async_test]
    async fn wal_segment_state_observes_active_sealed_and_missing_rows() {
        let storage = LogStorage::open_in_memory(db_io_driver::db_io_test_pool()).await.unwrap();
        let document: ArtifactId = "typed-log-state".into();
        let writer = storage.acquire_writer(&document).await.unwrap();
        storage.create_segment(&writer, 0).await.unwrap();
        assert_eq!(storage.segment_state(&document, 0).await.unwrap(), WalSegmentState::Active);
        storage.seal(&writer, 0).await.unwrap();
        assert_eq!(storage.segment_state(&document, 0).await.unwrap(), WalSegmentState::Sealed);
        assert!(matches!(storage.segment_state(&document, 99).await, Err(DbError::NotFound(_))));
        writer.release().await.unwrap();
        storage.close().await.unwrap();
    }

    #[semio_framework_async_macros::async_test]
    async fn log_wal_writer_real_database_alias_and_crash_are_exclusive() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../🔐️writer/🧪️tests/🧫️fixtures/🌐️remote-guard/🔣️.json")).unwrap();
        let child_mode = std::env::var("SEMIO_LOG_WRITER_CHILD_MODE").ok();
        let child_path = std::env::var_os("SEMIO_LOG_WRITER_CHILD_PATH").map(std::path::PathBuf::from);
        if let (Some(mode), Some(path)) = (child_mode, child_path) {
            let storage = LogStorage::open(db_io_driver::db_io_test_pool(), &path).await.unwrap();
            let document: ArtifactId = "log-writer-alias".into();
            let sentinel = std::env::var_os("SEMIO_LOG_WRITER_CHILD_SENTINEL").unwrap();
            match mode.as_str() {
                "conflict" => {
                    assert!(matches!(storage.acquire_writer(&document).await, Err(DbError::Conflict(_))));
                    std::fs::write(sentinel, format!("{}:conflict", std::process::id())).unwrap();
                    storage.close().await.unwrap();
                }
                "crash" => {
                    let _writer = storage.acquire_writer(&document).await.unwrap();
                    std::fs::write(sentinel, format!("{}:acquired", std::process::id())).unwrap();
                    std::process::exit(0);
                }
                _ => panic!("unknown log writer child mode"),
            }
            return;
        }

        assert_eq!(fixture["mutations"], serde_json::json!(["create", "append", "sync", "seal", "truncateTail", "delete"]));
        assert!(fixture["backends"].as_array().unwrap().iter().any(|row| row["backend"] == "log" && row["mechanism"] == "sidecar-file-lock" && row["crashRelease"] == "immediate"));

        let base = std::env::var_os("SEMIO_TEST_ARTIFACT_DIR").map(std::path::PathBuf::from).unwrap_or_else(std::env::temp_dir);
        let nonce = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos();
        let root = base.join(format!("log-writer-{}-{nonce}", std::process::id()));
        std::fs::create_dir_all(&root).unwrap();
        let database = root.join("writer.log");
        let alias = root.join(".").join("writer.log");
        let storage = LogStorage::open(db_io_driver::db_io_test_pool(), &database).await.unwrap();
        let contender = LogStorage::open(db_io_driver::db_io_test_pool(), &alias).await.unwrap();
        let document: ArtifactId = "log-writer-alias".into();
        let writer = storage.acquire_writer(&document).await.unwrap();
        assert!(matches!(contender.acquire_writer(&document).await, Err(DbError::Conflict(_))));

        let executable = std::env::current_exe().unwrap();
        let test_name = concat!(module_path!(), "::log_wal_writer_real_database_alias_and_crash_are_exclusive").split_once("::").unwrap().1;
        let conflict_sentinel = root.join("conflict.txt");
        let conflict = std::process::Command::new(&executable)
            .args([test_name, "--exact", "--test-threads=1"])
            .env("SEMIO_LOG_WRITER_CHILD_MODE", "conflict")
            .env("SEMIO_LOG_WRITER_CHILD_PATH", &alias)
            .env("SEMIO_LOG_WRITER_CHILD_SENTINEL", &conflict_sentinel)
            .output()
            .unwrap();
        assert!(conflict.status.success(), "log conflict child failed: {}\n{}", String::from_utf8_lossy(&conflict.stdout), String::from_utf8_lossy(&conflict.stderr));
        assert!(std::fs::read_to_string(&conflict_sentinel).unwrap().ends_with(":conflict"));
        writer.release().await.unwrap();

        let next = contender.acquire_writer(&document).await.unwrap();
        next.release().await.unwrap();
        let crash_sentinel = root.join("crash.txt");
        let crash = std::process::Command::new(&executable)
            .args([test_name, "--exact", "--test-threads=1"])
            .env("SEMIO_LOG_WRITER_CHILD_MODE", "crash")
            .env("SEMIO_LOG_WRITER_CHILD_PATH", &database)
            .env("SEMIO_LOG_WRITER_CHILD_SENTINEL", &crash_sentinel)
            .output()
            .unwrap();
        assert!(crash.status.success(), "log crash child failed: {}\n{}", String::from_utf8_lossy(&crash.stdout), String::from_utf8_lossy(&crash.stderr));
        assert!(std::fs::read_to_string(&crash_sentinel).unwrap().ends_with(":acquired"));
        let after_crash = storage.acquire_writer(&document).await.unwrap();
        after_crash.release().await.unwrap();
        contender.close().await.unwrap();
        storage.close().await.unwrap();
    }

    /// 📖️ Reads of every blob family (WAL range, snapshot generation, index run, payload; the neutral page-lifecycle lengths) run concurrently with commits, return exactly the committed bytes and never write: the log file length is unchanged across them.
    #[semio_framework_async_macros::async_test]
    async fn file_reads_run_beside_commits_and_never_write() {
        let fixture = page_lifecycle_fixture();
        let base = std::env::var_os("SEMIO_TEST_ARTIFACT_DIR").map(std::path::PathBuf::from).unwrap_or_else(std::env::temp_dir);
        let nonce = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos();
        let root = base.join(format!("log-readers-{}-{nonce}", std::process::id()));
        std::fs::create_dir_all(&root).unwrap();
        let database = root.join("readers.log");
        let storage = LogStorage::open(db_io_driver::db_io_test_pool(), &database).await.unwrap();
        let document: ArtifactId = "log-readers".into();
        let writer = storage.acquire_writer(&document).await.unwrap();
        let blobs: Vec<Vec<u8>> = fixture.lengths.iter().map(|length| (0..*length).map(|index| (index % fixture.pattern_modulo + fixture.pattern_addend) as u8).collect()).collect();
        let mut hashes = Vec::with_capacity(blobs.len());
        for (index, bytes) in blobs.iter().enumerate() {
            let key = index as u64 + 1;
            storage.create_segment(&writer, key).await.unwrap();
            storage.append(&writer, key, pages(bytes).await).await.unwrap();
            storage.write_generation(&document, key, pages(bytes).await).await.unwrap();
            storage.write_run(&document, key, pages(bytes).await).await.unwrap();
            hashes.push(storage.put(pages(bytes).await).await.unwrap());
        }
        let length_before = std::fs::metadata(&database).unwrap().len();
        let storage_ref = &storage;
        let document_ref = &document;
        let reads: Vec<Result<(), String>> = std::thread::scope(|scope| {
            let threads: Vec<_> = blobs
                .iter()
                .enumerate()
                .flat_map(|(index, bytes)| ["wal", "snapshot", "index", "payload"].map(|family| (index, bytes, family)))
                .map(|(index, bytes, family)| {
                    let hash = &hashes[index];
                    scope.spawn(move || {
                        db_actor::block_on(async move {
                            let key = index as u64 + 1;
                            let read = match family {
                                "wal" => storage_ref.read(document_ref, key, ByteRange { offset: 0, len: bytes.len() as u64 }).await,
                                "snapshot" => storage_ref.read_generation(document_ref, key).await,
                                "index" => storage_ref.read_run(document_ref, key).await,
                                _ => storage_ref.get(hash).await,
                            };
                            let mut pages = read.map_err(|error| format!("{family} read of blob {index} beside commits failed: {error:?}"))?;
                            let equal = pages == *bytes;
                            while pages.close_step().map_err(|error| format!("{family} pages of blob {index} did not close: {error:?}"))?.is_some() {}
                            if equal {
                                Ok(())
                            } else {
                                Err(format!("{family} read of blob {index} differs from the committed bytes"))
                            }
                        })
                    })
                })
                .collect();
            threads.into_iter().map(|thread| thread.join().unwrap()).collect()
        });
        for read in reads {
            read.unwrap();
        }
        assert_eq!(std::fs::metadata(&database).unwrap().len(), length_before, "a read grew the log");
        writer.release().await.unwrap();
        storage.close().await.unwrap();
        let _ = std::fs::remove_dir_all(root);
    }

    #[test]
    fn wal_segment_state_decoder_rejects_non_boolean_storage_values() {
        assert_eq!(decode_wal_segment_state(0).unwrap(), WalSegmentState::Active);
        assert_eq!(decode_wal_segment_state(1).unwrap(), WalSegmentState::Sealed);
        assert!(matches!(decode_wal_segment_state(2), Err(DbError::Corrupt(_))));
    }

    #[semio_framework_async_macros::async_test]
    async fn typed_list_and_catalog_cas_are_stable() {
        let storage = LogStorage::open_in_memory(db_io_driver::db_io_test_pool()).await.unwrap();
        let document: ArtifactId = "typed-list".into();
        storage.write_generation(&document, 2, pages(b"two").await).await.unwrap();
        storage.write_generation(&document, 1, pages(b"one").await).await.unwrap();
        assert_eq!(storage.list_generations(&document).await.unwrap(), [1, 2]);
        assert_eq!(storage.latest_generation(&document).await.unwrap(), Some(2));
        let fence = storage.cas_root(EpochFence::INITIAL, pages(b"root").await).await.unwrap();
        assert_eq!(storage.read_root().await.unwrap().unwrap().1, fence);
        assert!(matches!(storage.cas_root(EpochFence::INITIAL, pages(b"stale").await).await, Err(DbError::Fenced { .. })));
    }
}
