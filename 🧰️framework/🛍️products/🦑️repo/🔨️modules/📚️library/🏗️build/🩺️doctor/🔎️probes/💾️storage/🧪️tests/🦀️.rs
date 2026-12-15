//! 🧪️ The storage probe and the image repair: facts read from receipts, backing files, mounts and residue; the repair plan; the stranded mount point with a recording port and, where the machine has images, a real stray image on a throwaway volume.

use super::*;
use semio_framework_repo_doctor::analysis;
use std::{sync::Mutex, time::SystemTime};

fn fresh(name: &str) -> PathBuf {
    let path = std::env::temp_dir().join(format!("ds-{}-{name}", std::process::id()));
    let _ = fs::remove_dir_all(&path);
    fs::create_dir_all(&path).unwrap();
    fs::canonicalize(&path).unwrap()
}

fn write(path: &Path, text: &str) { fs::create_dir_all(path.parent().unwrap()).unwrap(); fs::write(path, text).unwrap(); }

fn directory_of(root: &Path, id: &str) -> PathBuf { partition_directory(root, BUDGET.g("partitions").g(id).g("directory").s()) }

fn context_with(root: &Path, images: Arc<dyn DiskImages>) -> Ctx { Ctx { root: root.to_path_buf(), cancelled: Arc::new(|| false), progress: Arc::new(|_| {}), images } }

fn finding_ids(storage: &Json) -> Vec<String> {
    let facts = Json::obj().with("version", Json::Int(1)).with("atMs", Json::Int(ports::now() as i64)).with("platform", Json::str(ports::platform())).with("probes", Json::Arr(Vec::new())).with("storage", storage.clone());
    analysis::analyze(&facts).findings.iter().map(|row| format!("{}:{}", row.id, row.json.g("subject").s())).collect()
}

fn row<'a>(storage: &'a Json, id: &str) -> &'a Json { storage.g("partitions").as_array().iter().find(|row| row.g("id").s() == id).expect("partition") }

#[test]
fn receipts_backing_files_mounts_and_residue_are_read_without_opening_anything() {
    let root = fresh("read");
    write(&directory_of(&root, "graph").join("image.json"), r#"{"version":1}"#);
    write(&directory_of(&root, "graph").join("fixed.dmg"), &"x".repeat(1000));
    fs::create_dir_all(directory_of(&root, "graph").join("m")).unwrap();
    write(&directory_of(&root, "dependencies").join("image.json"), "{not json");
    write(&directory_of(&root, "tools").join("image.json"), r#"{"version":1}"#);
    let intent = directory_of(&root, "products").join(".publication").join("intent.json");
    write(&intent, "{}");
    fs::File::open(&intent).unwrap().set_modified(SystemTime::now() - Duration::from_secs(700)).unwrap();
    let storage = read_storage(&context_with(&root, Arc::new(ports::Hdiutil)));
    let ids: Vec<&str> = storage.g("partitions").as_array().iter().map(|row| row.g("id").s()).collect();
    let mut declared: Vec<&str> = BUDGET.g("partitions").entries().iter().map(|(id, _)| id.as_str()).collect();
    declared.sort();
    let mut found = ids.clone();
    found.sort();
    assert_eq!(found, declared);
    assert_eq!(row(&storage, "dependencies").g("image").s(), "damaged");
    assert_eq!(row(&storage, "tools").g("image").s(), "ok");
    assert_eq!(row(&storage, "products").g("publication").s(), "intent");
    assert!(row(&storage, "products").g("publicationAgeSeconds").n() >= 699.0);
    assert_eq!(row(&storage, "nx").g("image").s(), "none");
    assert!(storage.g("hostFreeBytes").n() > 0.0);
    if cfg!(target_os = "macos") {
        assert_eq!((row(&storage, "graph").g("state").s(), row(&storage, "graph").g("backing").s(), row(&storage, "graph").g("imageBytes").n()), ("detached", "present", 1000.0));
        assert_eq!((row(&storage, "dependencies").g("state").s(), row(&storage, "dependencies").g("backing").s()), ("absent", "missing"));
        let found = finding_ids(&storage);
        for expected in ["storage.image-damaged:dependencies", "storage.backing-missing:tools", "storage.image-detached:graph", "storage.publication-pending:products"] { assert!(found.iter().any(|id| id == expected), "{expected} in {found:?}"); }
    } else {
        assert_eq!((row(&storage, "graph").g("state").s(), row(&storage, "graph").g("backing").s()), ("directory", "none"));
        assert!(!finding_ids(&storage).iter().any(|id| id.contains("image-detached") || id.contains("image-misplaced")));
    }
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn the_image_plan_names_the_partitions_to_repair_the_leases_image_first_and_a_damaged_image_never() {
    let part = |id: &str, state: &str, image: &str| Json::obj().with("id", Json::str(id)).with("state", Json::str(state)).with("image", Json::str(image));
    let storage = Json::obj().with("partitions", Json::Arr(vec![part("graph", "detached", "ok"), part("dependencies", "misplaced", "ok"), part("tools", "misplaced", "damaged"), part("leases", "detached", "ok"), part("nx", "mounted", "ok")]));
    assert_eq!(image_plan(&storage), [("leases".to_owned(), false), ("graph".to_owned(), false), ("dependencies".to_owned(), true)]);
    assert!(image_plan(&Json::Null).is_empty());
}

struct Recording { log: Mutex<Vec<String>>, attach_works: bool }

impl DiskImages for Recording {
    fn available(&self) -> bool { true }
    fn inventory(&self, _: &(dyn Fn() -> bool + Sync)) -> Result<Json, String> { self.log.lock().unwrap().push("inventory".into()); Json::parse(r#"{"images":[]}"#).ok_or_else(|| "none".into()) }
    fn detach(&self, _image: &str, device: &str, _force: bool, _: &(dyn Fn() -> bool + Sync)) -> Result<(), String> { self.log.lock().unwrap().push(format!("detach {device}")); Ok(()) }
    fn attach(&self, image: &str, mount: &str, _: &(dyn Fn() -> bool + Sync)) -> Result<(), String> { self.log.lock().unwrap().push(format!("attach {image} {mount}")); if self.attach_works { Ok(()) } else { Ok(()) } }
}

#[test]
fn a_bare_mount_point_that_writers_filled_is_stranded_to_a_sibling_first_and_a_failed_attach_is_never_reported_as_repaired() {
    if !cfg!(target_os = "macos") { return; }
    let root = fresh("stranded");
    let directory = directory_of(&root, "dependencies");
    write(&directory.join("image.json"), r#"{"version":1}"#);
    write(&directory.join("fixed.dmg"), &"x".repeat(10));
    write(&directory.join("m").join("browser").join("a.txt"), "a");
    fs::create_dir_all(directory.join("m").join("modules")).unwrap();
    let recording = Arc::new(Recording { log: Mutex::new(Vec::new()), attach_works: false });
    let outcome = repair_images(&context_with(&root, recording.clone()), false);
    let message = outcome.err().expect("the image never attached");
    assert!(message.starts_with("0 of 1 images repaired") && message.contains("did not attach"), "{message}");
    assert!(recording.log.lock().unwrap().iter().any(|line| line.starts_with("attach ")));
    assert_eq!(fs::read_dir(directory.join("m")).unwrap().count(), 0);
    let siblings: Vec<String> = fs::read_dir(&directory).unwrap().flatten().map(|row| row.file_name().to_string_lossy().into_owned()).filter(|name| name.starts_with("m-stranded-")).collect();
    assert_eq!(siblings.len(), 1);
    let mut kept: Vec<String> = fs::read_dir(directory.join(&siblings[0])).unwrap().flatten().map(|row| row.file_name().to_string_lossy().into_owned()).collect();
    kept.sort();
    assert_eq!(kept, ["browser", "modules"]);
    assert_eq!(fs::read_to_string(directory.join(&siblings[0]).join("browser").join("a.txt")).unwrap(), "a");
    let _ = fs::remove_dir_all(&root);
}

#[cfg(target_os = "macos")]
#[test]
fn a_detached_throwaway_image_is_attached_at_its_mount_point_and_a_settled_state_changes_nothing() {
    let Some(base) = std::env::var_os("SEMIO_GROW_SMOKE_DIR").map(PathBuf::from) else { return };
    let root = base.join(format!("repair-{}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    let directory = directory_of(&root, "dependencies");
    fs::create_dir_all(directory.join("m")).unwrap();
    let real = fs::canonicalize(&directory).unwrap();
    let image = real.join("fixed.dmg");
    ports::run("/usr/bin/hdiutil", &["create", "-size", "20m", "-fs", "APFS", "-volname", "e14", "-ov", &real.join("fixed").to_string_lossy()], Duration::from_secs(120), &|| false).expect("the throwaway image is created");
    write(&real.join("image.json"), r#"{"version":1}"#);
    let ctx = context_with(&root, Arc::new(ports::Hdiutil));
    let state = |ctx: &Ctx| row(&read_storage(ctx), "dependencies").g("state").s().to_owned();
    assert_eq!(state(&ctx), "detached");
    assert_eq!(repair_images(&ctx, true).map(|run| run.removed), Ok(1));
    assert_eq!(state(&ctx), "detached");
    let done = repair_images(&ctx, false);
    let mounted = state(&ctx);
    let again = repair_images(&ctx, false);
    let device = ports::attached(&ctx.images.inventory(&|| false).unwrap(), &image.to_string_lossy());
    if let Some((_, device)) = &device { let _ = ports::run("/usr/bin/hdiutil", &["detach", "-force", device], Duration::from_secs(60), &|| false); }
    let _ = fs::remove_dir_all(&root);
    assert_eq!(done.map(|run| run.removed), Ok(1));
    assert_eq!(mounted, "mounted");
    assert_eq!(again.map(|run| (run.removed, run.status)), Ok((0, Some("nothing"))));
}
