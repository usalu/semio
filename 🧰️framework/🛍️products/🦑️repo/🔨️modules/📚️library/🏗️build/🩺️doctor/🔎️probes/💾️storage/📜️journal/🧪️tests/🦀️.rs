//! 🧪️ The journal check of the storage probe against the language-agnostic vectors that the Ajv test of the same folder reads too: every vector line is accepted or refused like the closed schema says, and the replay names the first refused line; the plan and the retirement of an incompatible image under a recording port.

use super::*;
use super::super::DiskImages;
use semio_framework_repo_doctor::Q;
use std::{path::PathBuf, sync::{Arc, Mutex}};

fn vectors() -> Json { Json::parse(include_str!("🔣️.json")).expect("authored journal vectors") }

fn text(case: &Json) -> String {
    match case.g("raw").as_str() {
        Some(raw) => raw.to_owned(),
        None => case.g("lines").as_array().iter().map(|line| format!("{}\n", line.compact())).collect(),
    }
}

fn fresh(name: &str) -> PathBuf {
    let path = std::env::temp_dir().join(format!("dj-{}-{name}", std::process::id()));
    let _ = fs::remove_dir_all(&path);
    fs::create_dir_all(&path).unwrap();
    fs::canonicalize(&path).unwrap()
}

#[test]
fn every_vector_line_is_accepted_or_refused_like_the_schema_and_the_replay_names_the_first_refused_line() {
    for case in vectors().g("cases").as_array() {
        let id = case.g("id").s();
        for (index, line) in case.g("lines").as_array().iter().enumerate() {
            assert_eq!(closed(&line.compact()).is_ok(), case.g("schemaValid").as_array()[index].as_bool().unwrap(), "{id} line {}", index + 1);
        }
        let expected = match (case.g("verdict").s(), case.g("line").on()) {
            ("ok", None) => Journal::Ok,
            ("none", None) => Journal::None,
            ("incompatible", Some(line)) => Journal::Incompatible(line as u64),
            other => panic!("{id}: {other:?}"),
        };
        assert_eq!(verdict(&text(case)), expected, "{id}");
        assert_eq!(expected.name(), case.g("verdict").s(), "{id}");
    }
}

#[test]
fn the_journal_below_a_mount_point_is_read_without_touching_it_and_what_is_no_plain_bounded_utf8_file_is_no_verdict() {
    let root = fresh("read");
    let cases = vectors();
    let find = |id: &str| cases.g("cases").as_array().iter().find(|case| case.g("id").s() == id).expect("vector").clone();
    assert_eq!(read(&root), Journal::None);
    fs::write(root.join(FILE), text(&find("valid-reserve-commit"))).unwrap();
    assert_eq!(read(&root), Journal::Ok);
    fs::write(root.join(FILE), text(&find("namespace-created-at-line-four"))).unwrap();
    assert_eq!(read(&root), Journal::Incompatible(4));
    fs::write(root.join(FILE), [0xff, 0xfe, b'\n']).unwrap();
    assert_eq!(read(&root), Journal::Incompatible(1));
    fs::write(root.join(FILE), vec![b'x'; MAXIMUM_BYTES as usize + 1]).unwrap();
    assert_eq!(read(&root), Journal::None);
    fs::remove_file(root.join(FILE)).unwrap();
    fs::create_dir(root.join(FILE)).unwrap();
    assert_eq!(read(&root), Journal::None);
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn the_plan_names_every_readable_partition_with_a_refused_journal_and_never_the_leases_image() {
    let part = |id: &str, state: &str, journal: &str| Json::obj().with("id", Json::str(id)).with("state", Json::str(state)).with("journal", Json::str(journal));
    let storage = Json::obj().with("partitions", Json::Arr(vec![part("nx", "mounted", "incompatible"), part("graph", "directory", "incompatible"), part("tools", "detached", "incompatible"), part("leases", "mounted", "incompatible"), part("dependencies", "mounted", "ok"), part("products", "mounted", "none"), Json::obj().with("id", Json::str("rust")).with("state", Json::str("mounted"))]));
    assert_eq!(plan(&storage), ["nx", "graph"]);
    assert!(plan(&Json::Null).is_empty());
}

struct Recording { attached: Mutex<Vec<(String, String, String)>>, detached: Mutex<Vec<String>> }

impl DiskImages for Recording {
    fn available(&self) -> bool { true }
    fn inventory(&self, _: &(dyn Fn() -> bool + Sync)) -> Result<Json, String> {
        let detached = self.detached.lock().unwrap();
        let rows = self.attached.lock().unwrap().iter().filter(|(_, _, device)| !detached.contains(device)).map(|(image, mount, device)| Json::obj().with("image-path", Json::str(image.as_str())).with("system-entities", Json::arr([Json::obj().with("mount-point", Json::str(mount.as_str())).with("dev-entry", Json::str(format!("{device}s1")))]))).collect::<Vec<_>>();
        Ok(Json::obj().with("images", Json::Arr(rows)))
    }
    fn detach(&self, _image: &str, device: &str, _force: bool, _: &(dyn Fn() -> bool + Sync)) -> Result<(), String> { self.detached.lock().unwrap().push(device.to_owned()); Ok(()) }
    fn attach(&self, _: &str, _: &str, _: &(dyn Fn() -> bool + Sync)) -> Result<(), String> { Err("never attached".into()) }
}

fn context(root: &Path, images: Arc<dyn DiskImages>) -> Ctx { Ctx { root: root.to_path_buf(), cancelled: Arc::new(|| false), progress: Arc::new(|_| {}), images } }

#[test]
fn an_incompatible_image_is_detached_deepest_first_and_removed_while_a_settled_one_is_left_alone() {
    let root = fresh("retire");
    let directory = partition_directory(&root, BUDGET.g("partitions").g("nx").g("directory").s());
    fs::create_dir_all(directory.join("m").join("ns").join("m")).unwrap();
    let mount = fs::canonicalize(&directory).unwrap().join("m");
    let cases = vectors();
    let find = |id: &str| cases.g("cases").as_array().iter().find(|case| case.g("id").s() == id).expect("vector").clone();
    fs::write(mount.join(FILE), text(&find("namespace-created-at-line-four"))).unwrap();
    fs::write(mount.parent().unwrap().join("fixed.dmg"), "image").unwrap();
    let recording = Arc::new(Recording { attached: Mutex::new(vec![(mount.parent().unwrap().join("fixed.dmg").to_string_lossy().into_owned(), mount.to_string_lossy().into_owned(), "/dev/disk5".into()), (mount.join("ns").join("native.dmg").to_string_lossy().into_owned(), mount.join("ns").join("m").to_string_lossy().into_owned(), "/dev/disk6".into()), ("/elsewhere/x.dmg".into(), "/elsewhere/m".into(), "/dev/disk7".into())]), detached: Mutex::new(Vec::new()) });
    let ctx = context(&root, recording.clone());
    let stop = || false;
    assert!(matches!(retire(&ctx, "nx", &stop), Ok(Retired::Done(5))));
    assert_eq!(*recording.detached.lock().unwrap(), ["/dev/disk6", "/dev/disk5"]);
    assert!(!directory.exists());
    fs::create_dir_all(directory.join("m")).unwrap();
    fs::write(directory.join("m").join(FILE), text(&find("valid-reserve-commit"))).unwrap();
    assert!(matches!(retire(&ctx, "nx", &stop), Ok(Retired::Settled)));
    assert!(directory.join("m").join(FILE).exists());
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn a_machine_without_images_retires_a_directory_partition_and_a_dry_run_changes_nothing() {
    if cfg!(target_os = "macos") { return; }
    let root = fresh("directory");
    let directory = partition_directory(&root, BUDGET.g("partitions").g("nx").g("directory").s());
    fs::create_dir_all(directory.join("m")).unwrap();
    let cases = vectors();
    let broken = cases.g("cases").as_array().iter().find(|case| case.g("id").s() == "namespace-created-at-line-four").expect("vector").clone();
    fs::write(directory.join("m").join(FILE), text(&broken)).unwrap();
    let ctx = context(&root, Arc::new(super::super::ports::Hdiutil));
    let facts = read_storage(&ctx);
    let part = facts.g("partitions").as_array().iter().find(|row| row.g("id").s() == "nx").expect("partition").clone();
    assert_eq!((part.g("journal").s(), part.g("journalLine").on()), ("incompatible", Some(4.0)));
    assert_eq!(repair(&ctx, true).map(|run| (run.removed, run.status)), Ok((1, None)));
    assert!(directory.join("m").join(FILE).exists());
    assert_eq!(repair(&ctx, false).map(|run| (run.removed, run.status)), Ok((1, None)));
    assert!(!directory.exists());
    assert_eq!(repair(&ctx, false).map(|run| (run.removed, run.status)), Ok((0, Some("nothing"))));
    let _ = fs::remove_dir_all(&root);
}
