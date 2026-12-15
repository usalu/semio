//! 🧪️ The doctor's grow pass: the plan against the cases of the TypeScript twin, the elastic target against the independent model, the lease on the shared lease directory and, where the machine has images, the real grow cycle on a throwaway image.

use super::*;
use semio_framework_repo_doctor::POLICY;
use std::sync::Arc;

const MIB: u64 = 1048576;
const GIB: f64 = 1073741824.0;

fn part(id: &str, state: &str, image: Option<u64>, free: Option<f64>, need: Option<u64>, damaged: bool) -> Json {
    Json::obj().with("id", Json::str(id)).with("state", Json::str(state)).with("imageBytes", image.map_or(Json::Null, |bytes| Json::Float(bytes as f64))).with("freeBytes", free.map_or(Json::Null, Json::Float)).with("image", Json::str(if damaged { "damaged" } else { "ok" })).with("needBytes", need.map_or(Json::Null, |bytes| Json::Float(bytes as f64)))
}

fn storage(rows: Vec<Json>) -> Json { Json::obj().with("partitions", Json::Arr(rows)) }

fn context(root: &Path) -> Ctx { Ctx { root: root.to_path_buf(), cancelled: Arc::new(|| false), progress: Arc::new(|_| {}), images: Arc::new(ports::Hdiutil) } }

fn fresh(name: &str) -> PathBuf {
    let path = std::env::temp_dir().join(format!("dg-{}-{name}", std::process::id()));
    let _ = fs::remove_dir_all(&path);
    fs::create_dir_all(&path).unwrap();
    fs::canonicalize(&path).unwrap()
}

#[test]
fn the_policy_states_the_sizes_of_the_grow_protocol() {
    assert_eq!(POLICY.g("storage").g("imageTrailerBytes").n(), grow::trailer_bytes() as f64);
    assert_eq!(POLICY.g("storage").g("imageUnitBytes").n(), grow::unit_bytes() as f64);
}

#[test]
fn a_pressed_elastic_image_is_planned_and_an_unpressed_or_unknown_one_is_not() {
    let budget = convert(&BUDGET);
    let pressure = |id: &str| elastic::pressure(&budget, id);
    let (trailer, unit) = (grow::trailer_bytes() as f64, MIB as f64);
    let pressed = storage(vec![part("graph", "mounted", Some(18 << 30), Some(65.0 * unit), None, false), part("products", "mounted", Some(30 << 30), Some(10.0 * GIB), None, false), part("dependencies", "mounted", Some(30 << 30), Some(1.0), None, false)]);
    assert_eq!(image_plan(&pressed, trailer, unit, &pressure), ["graph"]);
}

#[test]
fn the_plan_names_the_mounted_images_below_the_declared_need() {
    let need = 29177675776;
    let rows = storage(vec![
        part("dependencies", "mounted", Some(8180000000), None, Some(need), false), part("graph", "mounted", Some(8589934592), None, None, false),
        part("born", "mounted", Some(need - MIB + 40960), None, Some(need), false), part("detached", "detached", Some(1), None, Some(need), false),
        part("damaged", "mounted", Some(1), None, Some(need), true), part("unknown", "mounted", None, None, Some(need), false),
    ]);
    assert_eq!(image_plan(&rows, 40960.0, MIB as f64, &|_| None), ["dependencies"]);
    assert!(image_plan(&Json::Null, 40960.0, MIB as f64, &|_| None).is_empty());
}

#[test]
fn the_elastic_target_follows_the_rule_of_the_partition_and_ignores_partitions_without_one() {
    let (budget, unit) = (convert(&BUDGET), MIB as f64);
    let graph = budget.get("elastic").and_then(|rules| rules.get("graph"));
    assert_eq!(elastic::grow_target(graph, "darwin", 18.0 * GIB - unit, Some(65.0 * unit), 70.0 * GIB, 18.0 * GIB, unit), Some(27.0 * GIB - unit));
    assert_eq!(elastic::grow_target(graph, "darwin", 18.0 * GIB - unit, Some(5.0 * GIB), 70.0 * GIB, 18.0 * GIB, unit), None);
    assert_eq!(elastic::grow_target(budget.get("elastic").and_then(|rules| rules.get("dependencies")), "darwin", 18.0 * GIB, Some(0.0), 70.0 * GIB, 18.0 * GIB, unit), None);
}

#[test]
fn the_lease_is_exclusive_tried_once_and_absent_for_the_leases_image_and_an_unmounted_directory() {
    let root = fresh("lease");
    let missing = DoctorLease { directory: root.join("none") };
    assert!(matches!(missing.try_exclusive("graph", &root), Ok(Leased::Unneeded)));
    let directory = root.join("l");
    fs::create_dir_all(&directory).unwrap();
    let admission = "resource-directory-admission:v1";
    let gate = rusqlite::Connection::open(semio_framework_process_lease_transaction::database_path(&directory, admission).unwrap()).unwrap();
    gate.execute_batch("PRAGMA application_id=1397574739; CREATE TABLE semio_resource_lease(id INTEGER PRIMARY KEY, version INTEGER, resource TEXT)").unwrap();
    gate.execute("INSERT INTO semio_resource_lease VALUES(1,1,?1)", [admission]).unwrap();
    drop(gate);
    let lease = DoctorLease { directory };
    assert!(matches!(lease.try_exclusive("leases", &root), Ok(Leased::Unneeded)));
    let first = lease.try_exclusive("graph", &root).unwrap();
    assert!(matches!(first, Leased::Held(_)));
    assert!(matches!(lease.try_exclusive("graph", &root), Ok(Leased::Busy)));
    drop(first);
    assert!(matches!(lease.try_exclusive("graph", &root), Ok(Leased::Held(_))));
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn a_machine_without_born_partitions_has_nothing_to_grow_and_a_cancelled_pass_stops() {
    let root = fresh("empty");
    let ctx = context(&root);
    assert!(images(&ctx, false).unwrap().is_empty());
    let cancelled = Ctx { cancelled: Arc::new(|| true), ..context(&root) };
    assert_eq!(images(&cancelled, false).map(|rows| rows.len()), if cfg!(target_os = "macos") { Ok(0) } else { Err("cancelled".to_owned()) });
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn rows_are_printed_as_the_stage_reads_them() {
    let rows = [Row::Grown { id: "graph".into(), added_bytes: 5 }, Row::skipped("deps", "held", "held", Ordered::obj().with("image", Ordered::str("deps"))), Row::failed("r", "boom\nmore", 200)];
    let printed = json(&rows).compact();
    assert!(printed.starts_with(r#"[{"id":"graph","state":"grown","addedBytes":5},{"id":"deps","state":"skipped","kind":"held","values":{"image":"deps"},"note":"Image deps is in use;"#), "{printed}");
    assert!(printed.ends_with(r#"{"id":"r","state":"failed","note":"r: boom"}]"#));
}

#[cfg(target_os = "macos")]
#[test]
fn a_throwaway_image_grows_in_place_keeps_its_mount_point_and_its_content() {
    let Some(base) = std::env::var_os("SEMIO_GROW_SMOKE_DIR").map(PathBuf::from) else { return };
    let directory = base.join(format!("smoke-{}", std::process::id()));
    let _ = fs::remove_dir_all(&directory);
    fs::create_dir_all(directory.join(grow::MOUNT)).unwrap();
    let (image, mount) = (directory.join(grow::BACKING), directory.join(grow::MOUNT));
    let create = |size: &str| ports::run(HDIUTIL, &["create", "-size", size, "-fs", "Case-sensitive APFS", "-type", "UDIF", "-volname", "semiogrow", "-ov", &directory.join("fixed").to_string_lossy()], COMMAND, &|| false);
    create("48m").expect("the throwaway image is created");
    let ctx = context(&directory);
    ctx.images.attach(&image.to_string_lossy(), &mount.to_string_lossy(), &|| false).expect("the image attaches");
    fs::write(mount.join("keep.txt"), "content").unwrap();
    let before = ports::free_space(&mount, &|| false).unwrap().0;
    let port = Darwin { ctx: &ctx, image: image.clone(), mount: mount.clone(), failed_attach: Cell::new(false) };
    let steps = std::sync::Mutex::new(Vec::new());
    let control = Control { cancelled: &|| false, progress: &|line| steps.lock().unwrap().push(line.to_owned()) };
    let outcome = grow::grow(&port, &control, 96 * MIB, "smoke");
    let after = ports::free_space(&mount, &|| false).map(|space| space.0);
    let kept = fs::read_to_string(mount.join("keep.txt")).ok();
    let device = port.attached_device(true).unwrap();
    if let Some(device) = &device { ctx.images.detach(&image.to_string_lossy(), device, false, &|| false).unwrap(); }
    let _ = fs::remove_dir_all(&directory);
    outcome.expect("the grow cycle");
    assert!(device.is_some(), "the image is attached again at its mount point");
    assert!(after.unwrap() > before + 30 * MIB, "the volume holds more after the grow: {before} -> {after:?}");
    assert_eq!(kept.as_deref(), Some("content"));
    assert_eq!(steps.lock().unwrap().last().map(String::as_str), Some("storage-grow:smoke:4/4"));
}
