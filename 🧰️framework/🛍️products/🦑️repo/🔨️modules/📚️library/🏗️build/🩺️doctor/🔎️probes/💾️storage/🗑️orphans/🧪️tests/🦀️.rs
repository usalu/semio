//! 🧪️ The orphan finder and its reclaim: duplicates below the other root, retired and unpublished generations, a held or a live directory is never taken, and an image reached through a symbolic link is found attached by its resolved path.

use super::{orphans::{self, Orphan}, ports};
use semio_framework_repo_doctor::{Json, Q};
use std::{fs, path::{Path, PathBuf}, sync::Mutex};

fn fresh(name: &str) -> PathBuf {
    let path = std::env::temp_dir().join(format!("do-{}-{name}", std::process::id()));
    let _ = fs::remove_dir_all(&path);
    fs::create_dir_all(&path).unwrap();
    fs::canonicalize(&path).unwrap()
}

fn image(b: &Path, name: &str) { fs::create_dir_all(b.join(name)).unwrap(); fs::write(b.join(name).join("fixed.dmg"), vec![1u8; 8192]).unwrap(); }

struct Fake { inventory: Json, detached: Mutex<Vec<String>> }
impl ports::DiskImages for Fake {
    fn available(&self) -> bool { true }
    fn inventory(&self, _: &(dyn Fn() -> bool + Sync)) -> Result<Json, String> { Ok(self.inventory.clone()) }
    fn detach(&self, device: &str, _: &(dyn Fn() -> bool + Sync)) -> Result<(), String> { self.detached.lock().unwrap().push(device.to_owned()); Ok(()) }
    fn attach(&self, _: &str, _: &str, _: &(dyn Fn() -> bool + Sync)) -> Result<(), String> { Err("no".into()) }
}

fn names(found: &[Orphan]) -> Vec<(String, &'static str)> { found.iter().map(|row| (row.path.file_name().unwrap().to_string_lossy().into_owned(), row.kind)).collect() }

#[test]
fn the_other_root_duplicates_the_ledger_retirements_and_unpublished_generations_are_found_and_nothing_else() {
    let (canonical, other) = (fresh("find-a").join("b"), fresh("find-b").join("b"));
    for name in ["r", "t", "p", "r.g2", "r.g3", "r.unpublished-1"] { image(&canonical, name); }
    fs::write(canonical.join("r.generations.jsonl"), "{\"type\":\"opened\",\"generation\":2}\n{\"type\":\"retired\",\"generation\":2}\n{\"type\":\"opened\",\"generation\":3}\n").unwrap();
    for name in ["r", "t", "r.g1", "r.unpublished-2", "n", "r.carry"] { image(&other, name); }
    fs::create_dir_all(other.join("l").join("boot-recovery")).unwrap();
    let found = orphans::find(&canonical, Some(&other));
    assert_eq!(names(&found), [("r.g2", "retired"), ("r.unpublished-1", "unpublished"), ("r", "duplicate"), ("r.g1", "duplicate"), ("r.unpublished-2", "duplicate"), ("t", "duplicate")].map(|(name, kind)| (name.to_owned(), kind)));
    assert!(found.iter().all(|row| row.bytes >= 8192));
    assert!(names(&found).iter().all(|(name, _)| name != "n" && name != "l" && name != "r.carry" && name != "r.g3" && name != "p"), "{found:?}");
    assert_eq!(orphans::find(&canonical, None).len(), 2);
    assert_eq!(orphans::find(&canonical, Some(&canonical)).len(), 2);
}

#[test]
fn a_held_orphan_stays_and_a_free_one_is_detached_without_force_and_removed() {
    let (canonical, other) = (fresh("take-a").join("b"), fresh("take-b").join("b"));
    image(&canonical, "r");
    image(&other, "r");
    let target = fs::canonicalize(other.join("r")).unwrap();
    let inventory = Json::parse(&format!("{{\"images\":[{{\"image-path\":\"{}/fixed.dmg\",\"system-entities\":[{{\"dev-entry\":\"/dev/disk9s1\",\"mount-point\":\"{}/m\"}}]}}]}}", target.display(), target.display())).unwrap();
    let fake = Fake { inventory, detached: Mutex::new(Vec::new()) };
    let orphan = orphans::find(&canonical, Some(&other)).remove(0);
    assert_eq!(orphans::reclaim(&orphan, &fake, &|_| true, &|| false), Ok("busy"));
    assert!(orphan.path.exists() && fake.detached.lock().unwrap().is_empty());
    assert_eq!(orphans::reclaim(&orphan, &fake, &|path| path.ends_with("m"), &|| false), Ok("busy"));
    assert!(orphan.path.exists() && fake.detached.lock().unwrap().is_empty());
    assert_eq!(orphans::reclaim(&orphan, &fake, &|_| false, &|| false), Ok("done"));
    assert!(!orphan.path.exists() && canonical.join("r").join("fixed.dmg").exists());
    assert_eq!(*fake.detached.lock().unwrap(), ["/dev/disk9"]);
}

#[test]
fn a_directory_outside_a_b_folder_is_never_reclaimed() {
    let base = fresh("guard");
    image(&base, "r");
    let fake = Fake { inventory: Json::obj(), detached: Mutex::new(Vec::new()) };
    let orphan = Orphan { path: base.join("r"), partition: "r".into(), kind: "duplicate", bytes: 1 };
    assert!(orphans::reclaim(&orphan, &fake, &|_| false, &|| false).is_err());
    assert!(base.join("r").exists());
}

#[test]
fn an_image_behind_a_symbolic_link_is_found_attached_by_the_path_the_kernel_names() {
    let base = fresh("link");
    let real = base.join("state");
    fs::create_dir_all(&real).unwrap();
    fs::write(real.join("fixed.dmg"), vec![0u8; 4096]).unwrap();
    let checkout = base.join("checkout");
    fs::create_dir_all(&checkout).unwrap();
    std::os::unix::fs::symlink(real.join("fixed.dmg"), checkout.join("fixed.dmg")).unwrap();
    let inventory = Json::parse(&format!("{{\"images\":[{{\"image-path\":\"{}/fixed.dmg\",\"system-entities\":[{{\"dev-entry\":\"/dev/disk5s1\",\"mount-point\":\"/x/m\"}}]}}]}}", real.display())).unwrap();
    assert_eq!(ports::attached(&inventory, &checkout.join("fixed.dmg").to_string_lossy()), Some((vec!["/x/m".to_owned()], "/dev/disk5".to_owned())));
    assert_eq!(ports::attached(&inventory, &base.join("none").to_string_lossy()), None);
}
