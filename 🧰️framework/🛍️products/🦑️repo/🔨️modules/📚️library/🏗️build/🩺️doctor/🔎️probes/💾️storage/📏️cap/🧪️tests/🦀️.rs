//! 🧪️ The unmap cap: which images are above it, what a retirement carries and that an idle image is retired whole and a held one never.

use super::{cap, ports};
use semio_framework_repo_doctor::Json;
use std::{fs, path::{Path, PathBuf}, sync::Mutex};

fn fresh(name: &str) -> PathBuf {
    let path = std::env::temp_dir().join(format!("do-cap-{}-{name}", std::process::id()));
    let _ = fs::remove_dir_all(&path);
    fs::create_dir_all(&path).unwrap();
    fs::canonicalize(&path).unwrap()
}

struct Fake { inventory: Json, detached: Mutex<Vec<String>> }
impl ports::DiskImages for Fake {
    fn available(&self) -> bool { true }
    fn inventory(&self, _: &(dyn Fn() -> bool + Sync)) -> Result<Json, String> { Ok(self.inventory.clone()) }
    fn detach(&self, device: &str, _: &(dyn Fn() -> bool + Sync)) -> Result<(), String> { self.detached.lock().unwrap().push(device.to_owned()); Ok(()) }
    fn attach(&self, _: &str, _: &str, _: &(dyn Fn() -> bool + Sync)) -> Result<(), String> { Err("no".into()) }
}

fn image(b: &Path) -> PathBuf {
    let directory = b.join("r");
    fs::create_dir_all(directory.join("m").join("cargo").join("home").join("bin")).unwrap();
    fs::write(directory.join("fixed.dmg"), vec![1u8; 4096]).unwrap();
    fs::write(directory.join("image.json"), "{\"version\":1}").unwrap();
    fs::write(directory.join("m").join("cargo").join("home").join("bin").join("tool"), "tool").unwrap();
    fs::write(directory.join("m").join("junk"), "junk").unwrap();
    directory
}

#[test]
fn only_a_mounted_healthy_image_above_its_cap_is_planned() {
    let storage = Json::parse(r#"{"partitions":[
        {"id":"rust","state":"mounted","image":"ok","imageBytes":42949713920,"capBytes":34359738368},
        {"id":"graph","state":"mounted","image":"ok","imageBytes":34359738368,"capBytes":34359738368},
        {"id":"tools","state":"detached","image":"ok","imageBytes":42949713920,"capBytes":34359738368},
        {"id":"products","state":"mounted","image":"damaged","imageBytes":42949713920,"capBytes":34359738368},
        {"id":"nx","state":"mounted","image":"ok","imageBytes":42949713920}]}"#).unwrap();
    assert_eq!(cap::plan(&storage), ["rust"]);
}

#[test]
fn the_rust_image_carries_what_its_ledger_area_names() {
    assert_eq!(cap::carried("rust"), ["cargo/home", "u/o", "u/e", "u/a"]);
    assert!(cap::carried("graph").is_empty());
}

#[test]
fn an_idle_image_is_carried_detached_and_retired_whole() {
    let b = fresh("idle").join("b");
    let directory = image(&b);
    let real = fs::canonicalize(&directory).unwrap();
    let inventory = Json::parse(&format!("{{\"images\":[{{\"image-path\":\"{}/fixed.dmg\",\"system-entities\":[{{\"dev-entry\":\"/dev/disk9s1\",\"mount-point\":\"{}/m\"}}]}}]}}", real.display(), real.display())).unwrap();
    let fake = Fake { inventory, detached: Mutex::new(Vec::new()) };
    assert_eq!(cap::recreate(&directory, &fake, &|_| false, &|| false), Ok("done"));
    assert!(!real.exists());
    assert_eq!(fs::read_to_string(cap::stash(&real).join("cargo").join("home").join("bin").join("tool")).unwrap(), "tool");
    assert!(!cap::stash(&real).join("junk").exists());
    assert_eq!(*fake.detached.lock().unwrap(), ["/dev/disk9"]);
}

#[test]
fn a_held_image_is_left_exactly_as_it_was() {
    let b = fresh("held").join("b");
    let directory = image(&b);
    let fake = Fake { inventory: Json::obj(), detached: Mutex::new(Vec::new()) };
    assert_eq!(cap::recreate(&directory, &fake, &|_| true, &|| false), Ok("busy"));
    assert!(directory.join("fixed.dmg").exists() && !cap::stash(&fs::canonicalize(&directory).unwrap()).exists());
    assert!(fake.detached.lock().unwrap().is_empty());
}
