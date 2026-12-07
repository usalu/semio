use super::*;

fn root() -> PathBuf {
    static NEXT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    std::env::temp_dir().join(format!("semio-payload-stage-{}-{}", std::process::id(), NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed)))
}

fn hash(bytes: &[u8]) -> ContentHash { ContentHash(*semio_framework_hash::hash(bytes).as_bytes()) }

#[test]
fn staged_original_is_ordered_checked_and_read_from_canonical_address() {
    let root = root();
    let bytes = b"hello world";
    let address = hash(bytes);
    let mut stage = PayloadStage::begin(&root, address, bytes.len() as u64).unwrap();
    assert!(stage.append(1, b"hello").is_err());
    stage.append(0, b"hello ").unwrap();
    assert!(stage.commit_step().is_err());
    stage.append(6, b"world").unwrap();
    assert_eq!(stage.commit_step().unwrap(), StageCommit::Complete);
    let mut read = PayloadRangeRead::open(&root, address).unwrap();
    let mut data = [0; 5];
    assert_eq!(read.read(6, &mut data).unwrap(), 5);
    assert_eq!(&data, b"world");
    assert!(read.read(7, &mut data).is_err());
    drop(read);
    std::fs::remove_dir_all(root).unwrap();
}

#[test]
fn mismatch_abort_drop_and_existing_content_are_safe() {
    let root = root();
    let fixture: serde_json::Value = serde_json::from_str(include_str!("📦️payload-stage.json")).unwrap();
    let bytes = fixture["text"].as_str().unwrap().as_bytes();
    let address = hash(bytes);
    assert_eq!(address.to_string(), fixture["blake3"].as_str().unwrap());
    let mut bad = PayloadStage::begin(&root, address, 5).unwrap();
    bad.append(0, b"wrong").unwrap();
    assert!(bad.commit_step().is_err());
    bad.abort().unwrap();
    assert!(!payload_path(&root, &address).exists());
    let stage = PayloadStage::begin(&root, address, 5).unwrap();
    let temporary = stage.temporary.clone();
    drop(stage);
    assert!(!temporary.exists());
    for _ in 0..2 {
        let mut stage = PayloadStage::begin(&root, address, 5).unwrap();
        stage.append(0, bytes).unwrap();
        while stage.commit_step().unwrap() != StageCommit::Complete {}
    }
    assert_eq!(std::fs::read(payload_path(&root, &address)).unwrap(), b"hello");
    let mut read = PayloadRangeRead::open(&root, address).unwrap();
    let mut range = vec![0; fixture["rangeLength"].as_u64().unwrap() as usize];
    read.read(fixture["rangeOffset"].as_u64().unwrap(), &mut range).unwrap();
    assert_eq!(range, fixture["rangeText"].as_str().unwrap().as_bytes());
    drop(read);
    std::fs::remove_dir_all(root).unwrap();
}

#[test]
fn staged_large_payload_checks_existing_data_in_bounded_turns() {
    let root = root();
    let bytes = vec![37; CHUNK * 2 + 1];
    let address = hash(&bytes);
    for pass in 0..2 {
        let mut stage = PayloadStage::begin(&root, address, bytes.len() as u64).unwrap();
        assert!(stage.append(0, &bytes[..CHUNK + 1]).is_err());
        for (index, chunk) in bytes.chunks(CHUNK).enumerate() { stage.append((index * CHUNK) as u64, chunk).unwrap(); }
        let mut pending = 0;
        while stage.commit_step().unwrap() != StageCommit::Complete { pending += 1; }
        if pass == 1 { assert!(pending >= 3); }
    }
    let path = payload_path(&root, &address);
    std::fs::write(&path, vec![38; bytes.len()]).unwrap();
    let mut stage = PayloadStage::begin(&root, address, bytes.len() as u64).unwrap();
    for (index, chunk) in bytes.chunks(CHUNK).enumerate() { stage.append((index * CHUNK) as u64, chunk).unwrap(); }
    loop { match stage.commit_step() { Ok(StageCommit::Pending) => {}, Err(_) => break, Ok(StageCommit::Complete) => panic!("corrupt existing payload accepted") } }
    stage.abort().unwrap();
    assert_eq!(std::fs::read(path).unwrap()[0], 38);
    std::fs::remove_dir_all(root).unwrap();
}

#[test]
fn session_generation_and_owner_guard_reused_slots() {
    let root = root();
    let mut sessions = PayloadSessions::new();
    sessions.bind(DbIoBackendControl::Filesystem { slot: 61, generation: 1 });
    let mut first = sessions.begin(&root, hash(b"hello"), 5).unwrap();
    assert!(sessions.release(&mut first).is_err());
    sessions.abort(&mut first).unwrap();
    let mut next = sessions.begin(&root, hash(b"hello"), 5).unwrap();
    assert_eq!(first.key.slot, next.key.slot);
    assert_ne!(first.key.generation, next.key.generation);
    assert!(sessions.append(&first, 0, b"hello").is_err());
    sessions.append(&next, 0, b"hello").unwrap();
    assert_eq!(sessions.commit_step(&next).unwrap(), StageCommit::Complete);
    sessions.release(&mut next).unwrap();
    assert!(sessions.terminal_is_empty());
    std::fs::remove_dir_all(root).unwrap();
}

#[test]
fn backend_close_aborts_live_sessions() {
    let root = root();
    let root_text = DbIoText::try_from_str(root.to_str().unwrap()).unwrap();
    let mut executor = FsDbIoExecutor::new(root_text);
    executor.payload_sessions.bind(DbIoBackendControl::Filesystem { slot: 62, generation: 1 });
    let key = executor.payload_sessions.begin(&root, hash(b"hello"), 5).unwrap();
    executor.payload_sessions.append(&key, 0, b"he").unwrap();
    let mut context = std::task::Context::from_waker(std::task::Waker::noop());
    for _ in 0..(super::super::super::DB_IO_LEDGER_ITEMS * 3 + 10) {
        if executor.close_backend_step(&mut context).unwrap() { break; }
    }
    assert!(executor.backend_terminal_is_empty());
    assert!(executor.payload_sessions.append(&key, 2, b"llo").is_err());
    assert!(!payload_path(&root, &hash(b"hello")).exists());
    std::fs::remove_dir_all(root).unwrap();
}

#[test]
fn dropped_permit_is_aborted_by_worker_release_step() {
    let root = root();
    let mut sessions = PayloadSessions::new();
    sessions.bind(DbIoBackendControl::Filesystem { slot: 63, generation: 1 });
    let permit = sessions.begin(&root, hash(b"hello"), 5).unwrap();
    sessions.append(&permit, 0, b"he").unwrap();
    drop(permit);
    assert!(!sessions.terminal_is_empty());
    assert!(sessions.release_requested_step().unwrap());
    assert!(sessions.terminal_is_empty());
    assert!(!sessions.release_requested_step().unwrap());
    assert!(!payload_path(&root, &hash(b"hello")).exists());
    std::fs::remove_dir_all(root).unwrap();
}
