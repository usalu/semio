//! 🧪️ The layout fixture, stopping at every write step, concurrent writers, refused bytes and cancellation.
use super::*;
use std::cell::Cell;

struct Folder(PathBuf);

impl Folder {
    fn new() -> Self {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let path = std::env::temp_dir().join(format!("semio-blob-folder-{}-{}", std::process::id(), NEXT.fetch_add(1, Ordering::Relaxed)));
        fs::create_dir_all(&path).expect("folder");
        Self(path)
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn noise(mut state: u32, length: usize) -> Vec<u8> {
    (0..length)
        .map(|_| {
            state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            (state >> 24) as u8
        })
        .collect()
}

fn fixture() -> Vec<(BlobAddress, Vec<u8>, String)> {
    let value: serde_json::Value = serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).expect("fixture");
    value["blobs"]
        .as_array()
        .expect("blobs")
        .iter()
        .map(|blob| {
            let bytes = noise(blob["seed"].as_u64().expect("seed") as u32, blob["length"].as_u64().expect("length") as usize);
            (parse_address(blob["address"].as_str().expect("address")).expect("hex"), bytes, blob["path"].as_str().expect("path").to_string())
        })
        .collect()
}

fn rows(blobs: &[(BlobAddress, Vec<u8>, String)]) -> Vec<(BlobAddress, &[u8])> {
    blobs.iter().map(|(address, bytes, _)| (*address, bytes.as_slice())).collect()
}

fn put_all(store: &BlobFolder, blobs: &[(BlobAddress, &[u8])]) -> Result<(), BlobError> {
    store.store(blobs, &|| false, &mut |_| {})
}

fn all_present(store: &BlobFolder, blobs: &[(BlobAddress, &[u8])]) -> bool {
    blobs.iter().all(|(address, bytes)| store.read(address) == Ok(BlobRead::Present(bytes.to_vec())))
}

fn files(folder: &Path) -> Vec<PathBuf> {
    fs::read_dir(folder)
        .expect("directory")
        .flat_map(|entry| {
            let path = entry.expect("entry").path();
            if path.is_dir() {
                files(&path)
            } else {
                vec![path]
            }
        })
        .collect()
}

#[test]
fn fixture_blobs_are_raw_files_at_their_paths() {
    let temporary = Folder::new();
    let output = std::env::var_os("SEMIO_BLOB_FOLDER_OUTPUT").map(PathBuf::from);
    let folder = output.as_deref().unwrap_or(&temporary.0);
    let (blobs, store) = (fixture(), BlobFolder::in_folder(folder));
    put_all(&store, &rows(&blobs)).expect("store");
    for (address, bytes, path) in &blobs {
        assert_eq!(&fs::read(folder.join(path)).expect("file"), bytes);
        assert_eq!(store.path(address), folder.join(path));
    }
}

#[test]
fn stopping_between_blob_and_log_at_every_step_leaves_no_missing_blob() {
    let blobs = fixture();
    let rows = rows(&blobs);
    for stop in 0.. {
        let folder = Folder::new();
        let store = BlobFolder::in_folder(&folder.0);
        put_all(&store, &rows[..1]).expect("an earlier save");
        let log = folder.0.join("log");
        STEPS_LEFT.with(|left| left.set(stop));
        let saved = put_all(&store, &rows).map(|()| fs::write(&log, rows.iter().map(|(address, _)| hex(address) + "\n").collect::<String>()).expect("log"));
        STEPS_LEFT.with(|left| left.set(usize::MAX));
        for name in fs::read_to_string(&log).unwrap_or_default().lines() {
            assert!(matches!(store.read(&parse_address(name).expect("name")), Ok(BlobRead::Present(_))), "stop {stop}");
        }
        assert_eq!(log.exists(), saved.is_ok(), "stop {stop}");
        put_all(&store, &rows).expect("retry");
        assert!(all_present(&store, &rows), "stop {stop}");
        if saved.is_ok() {
            assert!(stop > rows.len());
            break;
        }
    }
}

#[test]
fn concurrent_writers_of_the_same_blobs_all_succeed() {
    let (folder, blobs) = (Folder::new(), fixture());
    let store = BlobFolder::in_folder(&folder.0);
    std::thread::scope(|scope| {
        for _ in 0..8 {
            scope.spawn(|| {
                for _ in 0..4 {
                    put_all(&store, &rows(&blobs)).expect("store");
                }
            });
        }
    });
    assert!(all_present(&store, &rows(&blobs)));
    let mut expected: Vec<PathBuf> = blobs.iter().map(|(address, _, _)| store.path(address)).collect();
    let mut found = files(&folder.0);
    expected.sort();
    expected.dedup();
    found.sort();
    assert_eq!(found, expected);
}

#[test]
fn wrong_bytes_are_refused_and_an_absent_blob_is_pending() {
    let (folder, blobs) = (Folder::new(), fixture());
    let store = BlobFolder::in_folder(&folder.0);
    let (address, bytes, _) = &blobs[1];
    assert_eq!(store.read(address), Ok(BlobRead::Pending));
    assert_eq!(put_all(&store, &[(*address, &b"other"[..])]), Err(BlobError::Mismatch(*address)));
    assert!(!store.contains(address));
    put_all(&store, &[(*address, bytes.as_slice())]).expect("store");
    fs::write(store.path(address), b"torn").expect("damage");
    assert_eq!(store.read(address), Err(BlobError::Corrupt(*address)));
    put_all(&store, &[(*address, bytes.as_slice())]).expect("repair");
    assert_eq!(store.read(address), Ok(BlobRead::Present(bytes.clone())));
    store.remove(address).expect("remove");
    store.remove(address).expect("already removed");
    assert_eq!(store.read(address), Ok(BlobRead::Pending));
    for text in ["", "AB", &"A".repeat(64), &"é".repeat(32)] {
        assert_eq!(parse_address(text), Err(BlobError::Address));
    }
}

#[test]
fn cancelling_mid_batch_keeps_whole_files_only_and_a_retry_completes() {
    let (folder, blobs) = (Folder::new(), fixture());
    let (store, rows) = (BlobFolder::in_folder(&folder.0), rows(&blobs));
    let (asked, mut seen) = (Cell::new(0), Vec::new());
    let cancelled = || {
        asked.set(asked.get() + 1);
        asked.get() > 2
    };
    assert_eq!(store.store(&rows, &cancelled, &mut |progress| seen.push(progress)), Err(BlobError::Cancelled));
    assert_eq!(seen.iter().map(|progress| (progress.completed, progress.total)).collect::<Vec<_>>(), [(1, rows.len()), (2, rows.len())]);
    assert!(all_present(&store, &rows[..2]));
    assert_eq!(store.read(&rows[2].0), Ok(BlobRead::Pending));
    assert_eq!(files(&folder.0).len(), 2);
    put_all(&store, &rows).expect("retry");
    assert!(all_present(&store, &rows));
}

fn tree_blob(tree: &serde_json::Value, name: &str) -> Vec<u8> {
    let node = &tree[name];
    let Some(children) = node["children"].as_array() else {
        return noise(node["seed"].as_u64().expect("seed") as u32, node["length"].as_u64().expect("length") as usize);
    };
    let mut bytes = vec![b'N'];
    for child in children {
        let child = child.as_str().expect("child");
        let target = child.trim_start_matches('!');
        bytes.push(u8::from(child.starts_with('!') || tree[target]["children"].is_array()));
        bytes.extend_from_slice(semio_framework_hash::hash(&tree_blob(tree, target)).as_bytes());
    }
    bytes
}

fn tree_children(_: BlobAddress, node: bool, bytes: &[u8]) -> Option<Vec<(BlobAddress, bool)>> {
    if !node {
        return Some(Vec::new());
    }
    let (tag, entries) = bytes.split_first()?;
    (*tag == b'N' && entries.len() % 33 == 0).then(|| entries.chunks_exact(33).map(|entry| (entry[1..].try_into().expect("address"), entry[0] == 1)).collect())
}

struct Walk {
    target: Folder,
    staging: Folder,
    root: (BlobAddress, bool),
    blobs: Vec<(String, BlobAddress)>,
}

fn walk(tree: &serde_json::Value, case: &serde_json::Value) -> Walk {
    let (target, staging) = (Folder::new(), Folder::new());
    let names = |key: &str| case[key].as_array().expect(key).iter().map(|name| name.as_str().expect("name").to_string()).collect::<Vec<_>>();
    let blobs: Vec<(String, BlobAddress)> = tree.as_object().expect("tree").keys().map(|name| (name.clone(), *semio_framework_hash::hash(&tree_blob(tree, name)).as_bytes())).collect();
    for (folder, key) in [(&target, "held"), (&staging, "staged")] {
        for name in names(key) {
            BlobFolder::in_folder(&folder.0).write_content(&tree_blob(tree, &name)).expect("content");
        }
    }
    for damaged in names("damaged") {
        let (place, name) = damaged.split_once(':').expect("place");
        let folder = if place == "held" { &target } else { &staging };
        fs::write(BlobFolder::in_folder(&folder.0).path(semio_framework_hash::hash(&tree_blob(tree, name)).as_bytes()), [0]).expect("damage");
    }
    let root = (*semio_framework_hash::hash(&tree_blob(tree, case["root"].as_str().expect("root"))).as_bytes(), true);
    Walk { target, staging, root, blobs }
}

impl Walk {
    fn secure(&self, secured: &mut HashSet<(BlobAddress, bool)>) -> Result<(), BlobError> {
        BlobFolder::in_folder(&self.target.0).secure(&[&BlobFolder::in_folder(&self.staging.0)], &[self.root], &tree_children, &|| false, &mut |_| {}, secured)
    }

    fn whole(&self, at: (BlobAddress, bool)) -> bool {
        let BlobRead::Present(bytes) = BlobFolder::in_folder(&self.target.0).read(&at.0).expect("verified") else { return false };
        tree_children(at.0, at.1, &bytes).expect("node").into_iter().all(|child| self.whole(child))
    }
}

fn walk_fixture() -> serde_json::Value {
    serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).expect("fixture")
}

#[test]
fn a_log_names_a_root_only_once_its_whole_tree_is_durable() {
    let fixture = walk_fixture();
    for case in fixture["walks"].as_array().expect("walks") {
        let name = case["name"].as_str().expect("name");
        let walk = walk(&fixture["tree"], case);
        let mut secured = HashSet::new();
        let result = walk.secure(&mut secured);
        let named = || walk.blobs.iter().find(|(blob, _)| Some(blob.as_str()) == case["blob"].as_str()).expect("blob").1;
        match case["outcome"].as_str().expect("outcome") {
            "secured" => {
                assert_eq!(result, Ok(()), "{name}");
                assert!(walk.whole(walk.root), "{name}");
                fs::remove_dir_all(&walk.staging.0).expect("staging");
                assert_eq!(walk.secure(&mut secured), Ok(()), "{name}");
            }
            "missing" => assert_eq!(result, Err(BlobError::Missing(named())), "{name}"),
            "corrupt" => assert_eq!(result, Err(BlobError::Corrupt(named())), "{name}"),
            "malformed" => assert_eq!(result, Err(BlobError::Malformed(named())), "{name}"),
            other => panic!("unknown outcome {other}"),
        }
        assert_eq!(secured.is_empty(), result.is_err(), "{name}");
    }
}

#[test]
fn a_fault_between_blob_and_log_at_every_step_never_logs_a_broken_tree() {
    let fixture = walk_fixture();
    for stop in 0.. {
        let walk = walk(&fixture["tree"], &fixture["walks"][0]);
        let log = walk.target.0.join("log");
        STEPS_LEFT.with(|left| left.set(stop));
        let secured = walk.secure(&mut HashSet::new()).map(|()| fs::write(&log, hex(&walk.root.0)).expect("log"));
        STEPS_LEFT.with(|left| left.set(usize::MAX));
        assert_eq!(log.exists(), secured.is_ok(), "stop {stop}");
        if secured.is_ok() {
            assert!(walk.whole(walk.root) && stop > 4, "stop {stop}");
            break;
        }
        assert_eq!(walk.secure(&mut HashSet::new()), Ok(()), "stop {stop}");
        assert!(walk.whole(walk.root), "stop {stop}");
    }
}

#[test]
fn a_guest_reads_back_what_it_wrote() {
    let folder = Folder::new();
    let (staging, document) = (BlobFolder::in_folder(&folder.0.join("staging")), BlobFolder::in_folder(&folder.0.join("document")));
    for (address, bytes, _) in fixture().iter().filter(|(_, bytes, _)| bytes.len() <= GUEST_BLOB_MAXIMUM_BYTES) {
        assert_eq!(staging.write_content(bytes), Ok(hex(address)));
        assert_eq!(BlobFolder::read_content(&[&document, &staging], address), Ok(bytes.clone()));
    }
    assert_eq!(staging.write_content(&vec![0; GUEST_BLOB_MAXIMUM_BYTES + 1]), Err(BlobError::Extent(GUEST_BLOB_MAXIMUM_BYTES + 1)));
    assert_eq!(BlobFolder::read_content(&[&document], &[9; 32]), Err(BlobError::Missing([9; 32])));
}

#[test]
fn bounded_guest_reads_stop_at_the_byte_tree_extent() {
    let local = Folder::new();
    let folder = BlobFolder::at(&local.0);
    let bytes = vec![19; GUEST_BLOB_MAXIMUM_BYTES];
    let digest = *semio_framework_hash::hash(&bytes).as_bytes();
    let address = folder.write_content(&bytes).unwrap();
    assert_eq!(parse_address(&address), Ok(digest));
    assert!(matches!(folder.read_bounded(&digest), Ok(BlobRead::Present(read)) if read == bytes));
    let path = folder.path(&digest);
    fs::write(&path, [20; 1]).unwrap();
    assert!(matches!(folder.read_bounded(&digest), Err(BlobError::Corrupt(hash)) if hash == digest));
    fs::write(&path, vec![19; GUEST_BLOB_MAXIMUM_BYTES * 8]).unwrap();
    assert!(matches!(folder.read_bounded(&digest), Err(BlobError::Extent(length)) if length == GUEST_BLOB_MAXIMUM_BYTES + 1));
}

#[test]
fn owned_source_fixture_preserves_shared_hashes_and_reader_lifetimes() {
    let cases: serde_json::Value = serde_json::from_str(include_str!("🧫️fixtures/📥️owned-source.json")).unwrap();
    assert_eq!(cases["schema"], "semio.filesystem.owned-blob-source-fixture/v1");
    let (address, bytes, _) = &fixture()[cases["blobFixtureIndex"].as_u64().unwrap() as usize];
    assert_eq!(blake3::hash(bytes).as_bytes(), address);
    let parent = Folder::new();
    let shared = BlobFolder::in_folder(&parent.0.join("shared"));
    shared.write_content(bytes).unwrap();
    let first = OwnedBlobSource::create(&parent.0.join("picks")).unwrap();
    let second = OwnedBlobSource::create(&parent.0.join("picks")).unwrap();
    let first_path = first.0.root.clone();
    let second_path = second.0.root.clone();
    assert_ne!(first_path, second_path);
    assert_eq!(first.write(bytes).unwrap(), *address);
    assert_eq!(second.write(bytes).unwrap(), *address);
    let reader = first.clone();
    let expected = bytes.clone();
    let expected_address = *address;
    let (ready, wait) = std::sync::mpsc::channel();
    let (release, proceed) = std::sync::mpsc::channel();
    let thread = std::thread::spawn(move || {
        ready.send(()).unwrap();
        proceed.recv().unwrap();
        assert_eq!(reader.read(&expected_address).unwrap(), BlobRead::Present(expected));
    });
    wait.recv().unwrap();
    drop(first);
    assert!(first_path.is_dir());
    release.send(()).unwrap();
    thread.join().unwrap();
    assert!(!first_path.exists());
    assert!(second.contains(address).unwrap());
    assert_eq!(shared.read(address).unwrap(), BlobRead::Present(bytes.clone()));
    drop(second);
    assert!(!second_path.exists());
    assert_eq!(shared.read(address).unwrap(), BlobRead::Present(bytes.clone()));
}

#[test]
fn owned_source_refusal_and_cancel_retire_only_the_private_namespace() {
    let cases: serde_json::Value = serde_json::from_str(include_str!("🧫️fixtures/📥️owned-source.json")).unwrap();
    let refusal = cases["scenarios"].as_array().unwrap().iter().find(|case| case["name"] == "refused-extent").unwrap();
    let parent = Folder::new();
    let source = OwnedBlobSource::create(&parent.0).unwrap();
    let path = source.0.root.clone();
    let size = refusal["length"].as_u64().unwrap() as usize;
    assert_eq!(source.write(&vec![0; size]), Err(BlobError::Extent(size)));
    let address = source.write(b"cancelled").unwrap();
    assert!(source.contains(&address).unwrap());
    drop(source);
    assert!(!path.exists());
    assert!(parent.0.is_dir());
}

#[test]
fn owned_source_refuses_paths_that_cannot_fit_published_files() {
    let folder = Folder::new();
    let long = folder.0.join("a".repeat(200));
    assert!(matches!(OwnedBlobSource::create(&long), Err(BlobError::Io(io::ErrorKind::InvalidInput, _))));
    assert!(!long.exists());
}

#[test]
fn owned_sources_secure_a_tree_across_private_and_shared_folders() {
    let cases: serde_json::Value = serde_json::from_str(include_str!("🧫️fixtures/📥️owned-source.json")).unwrap();
    let case = cases["scenarios"].as_array().unwrap().iter().find(|case| case["name"] == "mixed-source-tree").unwrap();
    assert_eq!(case["sources"], serde_json::json!(["private", "private", "shared"]));
    assert_eq!(case["outcome"], "secured");
    let fixture = walk_fixture();
    let tree = &fixture["tree"];
    let parent = Folder::new();
    let first = OwnedBlobSource::create(&parent.0.join("private")).unwrap();
    let second = OwnedBlobSource::create(&parent.0.join("private")).unwrap();
    let shared = BlobFolder::in_folder(&parent.0.join("shared"));
    let destination = BlobFolder::in_folder(&parent.0.join("destination"));
    for name in ["root", "inner", "a"] { first.write(&tree_blob(tree, name)).unwrap(); }
    second.write(&tree_blob(tree, "b")).unwrap();
    shared.write_content(&tree_blob(tree, "c")).unwrap();
    let root = (*blake3::hash(&tree_blob(tree, "root")).as_bytes(), true);
    let mut secured = HashSet::new();
    assert_eq!(OwnedBlobSource::secure_into(&destination, &[&first, &second], &[&shared], &[root], &tree_children, &|| true, &mut |_| {}, &mut secured), Err(BlobError::Cancelled));
    assert!(secured.is_empty());
    OwnedBlobSource::secure_into(&destination, &[&first, &second], &[&shared], &[root], &tree_children, &|| false, &mut |_| {}, &mut secured).unwrap();
    drop(first);
    drop(second);
    for name in ["root", "inner", "a", "b", "c"] {
        let bytes = tree_blob(tree, name);
        assert_eq!(destination.read(blake3::hash(&bytes).as_bytes()).unwrap(), BlobRead::Present(bytes));
    }
}

#[test]
fn owned_source_allows_concurrent_writes_and_retains_all_handles() {
    let cases: serde_json::Value = serde_json::from_str(include_str!("🧫️fixtures/📥️owned-source.json")).unwrap();
    let case = cases["scenarios"].as_array().unwrap().iter().find(|case| case["name"] == "concurrent-same-content").unwrap();
    assert_eq!(case["outcome"], "present");
    let parent = Folder::new();
    let source = OwnedBlobSource::create(&parent.0).unwrap();
    let path = source.0.root.clone();
    let bytes = noise(3, 8448);
    let expected = *blake3::hash(&bytes).as_bytes();
    std::thread::scope(|scope| {
        for _ in 0..case["writers"].as_u64().unwrap() {
            let handle = source.clone();
            let bytes = &bytes;
            scope.spawn(move || assert_eq!(handle.write(bytes).unwrap(), expected));
        }
    });
    assert_eq!(source.read(&expected).unwrap(), BlobRead::Present(bytes));
    drop(source);
    assert!(!path.exists());
}

#[test]
fn owned_source_picker_parent_is_separate_and_private() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🧫️fixtures/📥️owned-source.json")).unwrap();
    let case = fixture["scenarios"].as_array().unwrap().iter().find(|case| case["name"] == "picker-parent").unwrap();
    if let Some(parent) = OwnedBlobSource::picker_parent() {
        let guest = guest_staging().unwrap();
        assert_eq!(parent.file_name().unwrap(), case["parent"].as_str().unwrap());
        assert_eq!(guest.blobs.file_name().unwrap(), case["sibling"].as_str().unwrap());
        assert_eq!(parent.parent(), guest.blobs.parent());
    }
    let folder = Folder::new();
    let _source = OwnedBlobSource::create(&folder.0).unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mode = fs::metadata(&_source.0.root).unwrap().permissions().mode();
        let mask = u32::from_str_radix(case["unixPermissionMask"].as_str().unwrap(), 8).unwrap();
        let expected = u32::from_str_radix(case["unixExpected"].as_str().unwrap(), 8).unwrap();
        assert_eq!(mode & mask, expected);
    }
}

#[test]
fn owned_sources_are_captured_only_by_the_exact_live_binding() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🧫️fixtures/📥️owned-source.json")).unwrap();
    let case = fixture["scenarios"].as_array().unwrap().iter().find(|case| case["name"] == "binding-isolation").unwrap();
    let binding = NativeBlobBinding { plugin_id: format!("{}-{}", case["plugin"].as_str().unwrap(), std::process::id()), app_id: case["app"].as_str().unwrap().into(), instance_id: case["instance"].as_u64().unwrap() as u32, binding_generation: case["generation"].as_u64().unwrap(), actor_uri: case["actor"].as_str().unwrap().into(), document_key: case["document"].as_str().unwrap().into() };
    let folder = Folder::new();
    let source = OwnedBlobSource::create(&folder.0).unwrap();
    let root = source.0.root.clone();
    let address = source.write(b"private").unwrap();
    let registration = register_owned_blob_source(binding.clone(), source).unwrap();
    for wrong in case["wrong"].as_array().unwrap() {
        let mut other = binding.clone();
        match wrong.as_str().unwrap() {
            "plugin" => other.plugin_id.push('x'),
            "app" => other.app_id.push('x'),
            "instance" => other.instance_id += 1,
            "generation" => other.binding_generation += 1,
            "actor" => other.actor_uri.push('x'),
            "document" => other.document_key.push('x'),
            _ => panic!("unknown fixture field"),
        }
        assert!(capture_owned_blob_sources(&other).is_empty());
    }
    let reader = capture_owned_blob_sources(&binding);
    assert_eq!(reader.read(&address), Ok(BlobRead::Present(b"private".to_vec())));
    drop(registration);
    assert!(capture_owned_blob_sources(&binding).is_empty());
    assert!(root.is_dir());
    assert_eq!(reader.read(&address), Ok(BlobRead::Present(b"private".to_vec())));
    drop(reader);
    assert!(!root.exists());
}

#[test]
fn retiring_one_registration_preserves_the_other_and_existing_readers() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🧫️fixtures/📥️owned-source.json")).unwrap();
    let case = fixture["scenarios"].as_array().unwrap().iter().find(|case| case["name"] == "binding-multiple-registrations").unwrap();
    assert_eq!(case["holders"], 2);
    let binding = NativeBlobBinding { plugin_id: format!("multi-{}", std::process::id()), app_id: "puzzle".into(), instance_id: 7, binding_generation: 1, actor_uri: "actor".into(), document_key: "document".into() };
    let parent = Folder::new();
    let first = OwnedBlobSource::create(&parent.0).unwrap();
    let second = OwnedBlobSource::create(&parent.0).unwrap();
    let first_address = first.write(b"first").unwrap();
    let second_address = second.write(b"second").unwrap();
    let first_guard = register_owned_blob_source(binding.clone(), first).unwrap();
    let second_guard = register_owned_blob_source(binding.clone(), second).unwrap();
    let before = capture_owned_blob_sources(&binding);
    drop(first_guard);
    let after = capture_owned_blob_sources(&binding);
    assert_eq!(after.read(&first_address), Ok(BlobRead::Pending));
    assert_eq!(after.read(&second_address), Ok(BlobRead::Present(b"second".to_vec())));
    assert_eq!(before.read(&first_address), Ok(BlobRead::Present(b"first".to_vec())));
    drop(second_guard);
    assert!(capture_owned_blob_sources(&binding).is_empty());
    assert_eq!(after.read(&second_address), Ok(BlobRead::Present(b"second".to_vec())));
}


#[test]
fn existing_blob_comparison_reads_only_one_extra_byte() {
    struct Endless<'a>(&'a std::cell::Cell<usize>);
    impl std::io::Read for Endless<'_> {
        fn read(&mut self, output: &mut [u8]) -> std::io::Result<usize> {
            output.fill(b'x'); self.0.set(self.0.get() + output.len()); Ok(output.len())
        }
    }
    let consumed = std::cell::Cell::new(0);
    assert!(!super::holds_reader(Endless(&consumed), b"xxx"));
    assert_eq!(consumed.get(), 4);
    assert!(super::holds_reader(&b"abc"[..], b"abc"));
    assert!(!super::holds_reader(&b"ab"[..], b"abc"));
    assert!(!super::holds_reader(&b"abcd"[..], b"abc"));
    assert!(!super::holds_reader(&b"abd"[..], b"abc"));
}

#[test]
fn exact_blob_fragments_stay_within_the_captured_document() {
    let contract: serde_json::Value = serde_json::from_str(include_str!("🧫️fixtures/exact-fragments.json")).unwrap();
    let length = contract["length"].as_u64().unwrap() as usize;
    let input = noise(19, length);
    let expected_sizes: Vec<usize> = serde_json::from_value(contract["fragments"].clone()).unwrap();
    let fixture_id = "exact-fragment-document";
    let owner = NativeBlobBinding {
        plugin_id: "block".into(), app_id: "editor".into(), instance_id: 379,
        binding_generation: 88, actor_uri: "local:fragment".into(), document_key: fixture_id.into(),
    };
    let folder = Folder::new();
    let owned = OwnedBlobSource::create(&folder.0).unwrap();
    let address = owned.write(&input).unwrap();
    let registration = register_owned_blob_source(owner.clone(), owned.clone()).unwrap();
    let scope = capture_owned_blob_sources(&owner);
    let mut other = owner.clone();
    other.document_key = "wrong-document".into();
    let foreign = capture_owned_blob_sources(&other);
    let path = owned.0.folder.path(&address);
    let mut output = [0; 512];
    assert_eq!(EXACT_BLOB_FRAGMENT_MAX_BYTES, contract["maximumFragment"].as_u64().unwrap() as usize);

    for row in contract["cases"].as_array().unwrap() {
        let name = row["name"].as_str().unwrap();
        fs::write(&path, &input).unwrap();
        match name {
            "different document binding" => {
                assert!(foreign.open_exact_source(0, &address, length).unwrap().is_none());
                continue;
            }
            "short at open" | "long at open" => {
                let incorrect = if name == "short at open" { length - 1 } else { length + 1 };
                assert!(matches!(scope.open_exact_source(0, &address, incorrect), Err(BlobError::Malformed(found)) if found == address));
                continue;
            }
            _ => {}
        }
        let mut reader = scope.open_exact_source(0, &address, length).unwrap().unwrap();
        match name {
            "appended after open" => OpenOptions::new().append(true).open(&path).unwrap().write_all(&[0xAA]).unwrap(),
            "truncated after open" => OpenOptions::new().write(true).open(&path).unwrap().set_len(length as u64 - 1).unwrap(),
            _ => {}
        }
        let mut bytes = Vec::new();
        let mut sizes = Vec::new();
        loop {
            match reader.read_step(&mut output) {
                Ok(ExactBlobRead::Bytes(count)) => {
                    bytes.extend_from_slice(&output[..count]);
                    sizes.push(count);
                }
                Ok(ExactBlobRead::End) => {
                    assert_eq!(row["expected"], "end", "{row}");
                    assert_eq!(bytes, input);
                    assert_eq!(sizes, expected_sizes);
                    break;
                }
                Err(BlobError::Malformed(found)) => {
                    assert_eq!(row["expected"], "malformed", "{row}");
                    assert_eq!(found, address);
                    assert!(matches!(reader.read_step(&mut output), Err(BlobError::Malformed(_))));
                    break;
                }
                Err(error) => panic!("{row}: {error}"),
            }
        }
    }

    fs::write(&path, &input).unwrap();
    drop(registration);
    assert!(capture_owned_blob_sources(&owner).is_empty());
    assert!(scope.open_exact_source(0, &address, length).unwrap().is_some());
}

#[test]
fn scoped_preview_reads_exact_durable_bytes_after_private_retirement() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🧫️fixtures/📥️owned-source.json")).unwrap();
    let case = fixture["scenarios"].as_array().unwrap().iter().find(|case| case["name"] == "preview-reopen-bounded").unwrap();
    let binding = NativeBlobBinding { plugin_id: format!("preview-{}", std::process::id()), app_id: "puzzle".into(), instance_id: 7, binding_generation: 1, actor_uri: "actor".into(), document_key: "document".into() };
    let parent = Folder::new();
    let private = OwnedBlobSource::create(&parent.0).unwrap();
    let bytes = case["bytes"].as_array().unwrap().iter().map(|value| value.as_u64().unwrap() as u8).collect::<Vec<_>>();
    let address = private.write(&bytes).unwrap();
    let suspect = private.0.folder.path(&address);
    let registration = register_owned_blob_source(binding.clone(), private).unwrap();
    let durable = BlobFolder::in_folder(&parent.0.join("saved"));
    let folders = [durable];
    let held = capture_owned_blob_sources(&binding);
    assert_eq!(held.read_with_folders(&address, &folders), Ok(BlobRead::Present(bytes.clone())));

    let over_extent = case["overExtent"].as_u64().unwrap();
    fs::OpenOptions::new().write(true).open(suspect).unwrap().set_len(over_extent).unwrap();
    assert_eq!(held.read(&address), Err(BlobError::Extent(over_extent as usize)));
    assert_eq!(folders[0].write_content(&bytes).unwrap(), hex(&address));
    assert_eq!(held.read_with_folders(&address, &folders), Ok(BlobRead::Present(bytes.clone())));
    drop(registration);
    let mut reopened = binding;
    reopened.binding_generation += 1;
    let reopened = capture_owned_blob_sources(&reopened);
    assert!(reopened.is_empty());
    assert_eq!(reopened.read(&address), Ok(BlobRead::Pending));
    assert_eq!(reopened.read_with_folders(&address, &folders), Ok(BlobRead::Present(bytes)));
}
