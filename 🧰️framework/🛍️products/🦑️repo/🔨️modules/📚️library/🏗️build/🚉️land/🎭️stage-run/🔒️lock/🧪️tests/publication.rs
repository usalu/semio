use crate::{document::{Document, observe}, publication::{Publication, write}};
use semio_framework_filesystem_workspace::Workspace;
use semio_framework_hash::sha256_hex;
use std::{fs, path::PathBuf, time::{SystemTime, UNIX_EPOCH}};

struct Scratch(PathBuf);
impl Drop for Scratch {
    fn drop(&mut self) { fs::remove_dir_all(&self.0).unwrap(); }
}

#[test]
fn only_the_verified_lock_and_its_live_base_are_published() {
    let nonce = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos();
    let parent = std::env::var_os("SEMIO_TEST_ARTIFACT_DIR").map_or_else(std::env::temp_dir, PathBuf::from);
    let scratch = Scratch(parent.join(format!("sl-{nonce:x}")));
    fs::create_dir(&scratch.0).unwrap();
    fs::create_dir(scratch.0.join("tree")).unwrap();
    let initial = br#"{"version":1,"id":"stage","title":"","lane":"a","bases":{},"deletes":[]}"#;
    fs::write(scratch.0.join("stage.json"), initial).unwrap();
    let stage = Workspace::new(&scratch.0).unwrap();
    let tree = stage.anchored_directory("tree", &|| false).unwrap();
    let (prior, _) = observe(&stage, "stage.json", 1024, &|| false).unwrap().unwrap();
    let args = || Publication {
        stage: &stage, tree: &tree, path: "Cargo.lock", document: Document::parse(initial).unwrap(),
        document_prior: &prior, lock_prior: None, live_lock: Some(b"old"),
    };
    let result = write(args(), b"accepted", &|| Ok(()));
    assert!(matches!(result, Ok(true)), "{result:?}");
    assert_eq!(fs::read(scratch.0.join("tree/Cargo.lock")).unwrap(), b"accepted");
    let document = Document::parse(&fs::read(scratch.0.join("stage.json")).unwrap()).unwrap();
    let digest = sha256_hex(b"old");
    assert_eq!(document.bases.get("Cargo.lock"), Some(&Some(digest.clone())));
    assert_eq!(fs::read(scratch.0.join("base").join(&digest)).unwrap(), b"old");
    assert!(write(args(), b"unowned", &|| Ok(())).is_err());
    assert_eq!(fs::read(scratch.0.join("tree/Cargo.lock")).unwrap(), b"accepted");
}
