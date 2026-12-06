//! 🧪️ Exercises the portable workspace corpus and ownership-preserving publication.
use super::*;
use serde_json::json;
use std::collections::hash_map::RandomState;
use std::hash::BuildHasher;

struct Scratch(PathBuf);

impl Scratch {
    fn new() -> Self {
        let root = std::env::var_os("SEMIO_TEST_ARTIFACT_DIR").map(PathBuf::from).unwrap_or_else(std::env::temp_dir);
        let path = root.join(format!("links-{:016x}", RandomState::new().hash_one(std::process::id())));
        fs::create_dir(&path).unwrap();
        Self(path)
    }

    fn package(&self, relative: &str, name: &str) {
        let target = self.0.join(relative);
        fs::create_dir_all(&target).unwrap();
        fs::write(target.join("package.json"), json!({"name":name}).to_string()).unwrap();
    }

    fn roster(&self, paths: &[&str]) {
        fs::write(self.0.join("package.json"), json!({"workspaces":paths}).to_string()).unwrap();
    }
}

impl Drop for Scratch {
    fn drop(&mut self) { fs::remove_dir_all(&self.0).unwrap(); }
}

fn prepare(root: &Path, mut cancelled: impl FnMut() -> bool) -> io::Result<()> {
    let plans = Prepared::inspect(root, &mut cancelled)?;
    plans.publish(&mut cancelled)
}

#[test]
fn cancelled_cold_preparation_cannot_publish() {
    let root = Scratch::new();
    let result = super::super::prepare_local(&root.0, || true).expect("handled cancellation");
    assert_eq!(result.unwrap_err().kind(), ErrorKind::Interrupted);
    assert!(!root.0.join(ENDPOINT).exists());
}

#[test]
fn matches_the_neutral_go_and_ajv_path_corpus() {
    let corpus: Value = serde_json::from_str(include_str!("../../🧫️fixtures/🔣️.json")).unwrap();
    let scratch = Scratch::new();
    for row in corpus.as_array().unwrap() {
        let name = row["name"].as_str().unwrap();
        let workspace = row["workspace"].as_str().unwrap();
        assert_eq!(paths(&scratch.0, workspace, name).is_ok(), row["valid"], "{}", row["id"]);
    }
}

#[test]
fn publishes_a_cold_roster_and_converges_with_concurrent_peers() {
    let root = Scratch::new();
    root.package("packages/a", "@demo/core");
    root.package("packages/b", "plain");
    root.roster(&["packages/a", "packages/b"]);
    assert!(!root.0.join(ENDPOINT).exists());
    std::thread::scope(|scope| {
        let peers = (0..4).map(|_| scope.spawn(|| prepare(&root.0, || false))).collect::<Vec<_>>();
        for peer in peers { peer.join().unwrap().unwrap(); }
    });
    let namespace = root.0.join(ENDPOINT);
    assert_eq!(namespace.join("@demo/core").canonicalize().unwrap(), root.0.join("packages/a").canonicalize().unwrap());
    assert_eq!(namespace.join("plain").canonicalize().unwrap(), root.0.join("packages/b").canonicalize().unwrap());
    assert!(fs::read_dir(namespace.join("@demo")).unwrap().all(|entry| !entry.unwrap().file_name().to_string_lossy().starts_with(".repo-link-")));
}

#[test]
fn validates_the_whole_roster_before_writing_and_preserves_occupied_destinations() {
    let root = Scratch::new();
    root.package("p/a", "first");
    root.package("p/b", "FIRST");
    root.roster(&["p/a", "p/b"]);
    assert!(prepare(&root.0, || false).unwrap_err().to_string().contains("duplicate portable workspace package name"));
    assert!(!root.0.join(ENDPOINT).exists());

    root.package("p/b", "second");
    let occupied = root.0.join(ENDPOINT).join("second");
    fs::create_dir_all(&occupied).unwrap();
    fs::write(occupied.join("owned"), b"keep").unwrap();
    assert!(prepare(&root.0, || false).unwrap_err().to_string().contains("destination is occupied"));
    assert!(!root.0.join(ENDPOINT).join("first").exists());
    assert_eq!(fs::read(occupied.join("owned")).unwrap(), b"keep");
}

#[test]
fn respects_cancellation_before_publishing() {
    let root = Scratch::new();
    root.package("p/a", "first");
    root.roster(&["p/a"]);
    let mut checkpoints = 0;
    let result = prepare(&root.0, || { checkpoints += 1; checkpoints >= 3 });
    assert_eq!(result.unwrap_err().kind(), ErrorKind::Interrupted);
    assert!(!root.0.join(ENDPOINT).exists());
}

#[cfg(unix)]
#[test]
fn refuses_a_derived_parent_or_manifest_outside_the_root() {
    use std::os::unix::fs::symlink;
    let root = Scratch::new();
    let foreign = Scratch::new();
    root.package("p/a", "@demo/core");
    root.roster(&["p/a"]);
    let namespace = root.0.join(ENDPOINT);
    fs::create_dir(&namespace).unwrap();
    symlink(&foreign.0, namespace.join("@demo")).unwrap();
    assert!(prepare(&root.0, || false).unwrap_err().to_string().contains("escapes its root"));
    assert_eq!(fs::read_dir(&foreign.0).unwrap().count(), 0);

    fs::remove_file(namespace.join("@demo")).unwrap();
    let manifest = root.0.join("p/a/package.json");
    fs::remove_file(&manifest).unwrap();
    let redirected = foreign.0.join("package.json");
    fs::write(&redirected, br#"{"name":"@demo/core"}"#).unwrap();
    symlink(&redirected, manifest).unwrap();
    assert!(prepare(&root.0, || false).unwrap_err().to_string().contains("physical workspace manifest"));
    assert!(!namespace.join("@demo").exists());
}

#[cfg(unix)]
#[test]
fn does_not_publish_under_a_namespace_attached_during_preparation() {
    use std::os::unix::fs::symlink;
    let root = Scratch::new();
    root.package("p/a", "first");
    root.roster(&["p/a"]);
    let namespace = root.0.join(ENDPOINT);
    let managed = root.0.join("managed");
    fs::create_dir(&managed).unwrap();
    let mut attached = false;
    let error = prepare(&root.0, || {
        if !attached && namespace.is_dir() {
            fs::rename(&namespace, root.0.join("old")).unwrap();
            symlink(&managed, &namespace).unwrap();
            attached = true;
        }
        false
    }).unwrap_err();
    assert!(attached);
    assert!(error.to_string().contains("namespace changed before publication"));
    assert!(!managed.join("first").exists());
    assert!(!root.0.join("old/first").exists());
}

#[cfg(unix)]
#[test]
fn converges_when_peers_replace_the_source_identity_between_inspection_and_publication() {
    use std::os::unix::fs::symlink;
    let corpus: Value = serde_json::from_str(include_str!("../../🧫️fixtures/🔁️.json")).unwrap();
    for row in corpus.as_array().unwrap() {
        let root = Scratch::new();
        root.package("p/a", "@demo/core");
        root.roster(&["p/a"]);
        let link = root.0.join(ENDPOINT).join("@demo/core");
        match &row["linkedBeforeInspection"] {
            Value::Bool(true) => {
                fs::create_dir_all(link.parent().unwrap()).unwrap();
                symlink(root.0.join("p/a"), &link).unwrap();
            }
            Value::String(_) => {
                root.package("p/other", "other");
                fs::create_dir_all(link.parent().unwrap()).unwrap();
                symlink(root.0.join("p/other"), &link).unwrap();
            }
            _ => {}
        }
        let outcome = match Prepared::inspect(&root.0, || false) {
            Err(error) => Err(error),
            Ok(prepared) => {
                if row["replaceSourceAfterInspection"] == true {
                    let source = root.0.join("p/a");
                    fs::rename(&source, root.0.join("p/old")).unwrap();
                    fs::create_dir(&source).unwrap();
                    fs::write(source.join("package.json"), json!({"name":"@demo/core"}).to_string()).unwrap();
                }
                std::thread::scope(|scope| {
                    let peers = (0..2).map(|_| scope.spawn(|| Prepared::inspect(&root.0, || false).and_then(|plans| plans.publish(|| false)))).collect::<Vec<_>>();
                    let own = prepared.publish(|| false);
                    peers.into_iter().map(|peer| peer.join().unwrap()).fold(own, |all, peer| all.and(peer))
                })
            }
        };
        match row["outcome"].as_str().unwrap() {
            "published" => {
                outcome.unwrap_or_else(|error| panic!("{}: {error}", row["id"]));
                assert_eq!(link.canonicalize().unwrap(), root.0.join("p/a").canonicalize().unwrap(), "{}", row["id"]);
            }
            expected => assert!(outcome.unwrap_err().to_string().contains(expected), "{}", row["id"]),
        }
    }
}
