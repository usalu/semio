//! 🧪️ The receipt rebind: a moved backing file with one name gets its ancestry and mount directory identity replaced, anything else is refused and left untouched.

use super::rebind::{ancestry, rebind};
use semio_framework_repo_doctor::{Json, Q};
use std::{fs, path::PathBuf};

fn fresh(name: &str) -> PathBuf {
    let path = std::env::temp_dir().join(format!("do-rebind-{}-{name}", std::process::id()));
    let _ = fs::remove_dir_all(&path);
    fs::create_dir_all(&path).unwrap();
    fs::canonicalize(&path).unwrap()
}

fn image(name: &str) -> PathBuf {
    let directory = fresh(name).join("p");
    fs::create_dir_all(directory.join("m")).unwrap();
    fs::write(directory.join("fixed.dmg"), vec![7u8; 4096]).unwrap();
    let backing = fs::symlink_metadata(directory.join("fixed.dmg")).unwrap();
    let receipt = format!("{{\"version\":1,\"mountDirectory\":{{\"dev\":\"1\",\"ino\":\"2\",\"mode\":16877}},\"bootSession\":\"B\",\"dev\":1,\"ino\":{},\"size\":4096,\"ancestry\":[\"9\"]}}\n", std::os::unix::fs::MetadataExt::ino(&backing));
    fs::write(directory.join("image.json"), receipt).unwrap();
    directory
}

fn read(directory: &PathBuf) -> Json { Json::parse(&fs::read_to_string(directory.join("image.json")).unwrap()).unwrap() }

#[test]
fn a_moved_image_gets_the_current_ancestry_and_mount_directory_in_the_published_device_namespace() {
    let directory = image("moved");
    assert_eq!(rebind(&directory), Ok("done"));
    let receipt = read(&directory);
    let mount = fs::symlink_metadata(directory.join("m")).unwrap();
    assert_eq!(receipt.g("mountDirectory").g("dev").s(), "1");
    assert_eq!(receipt.g("mountDirectory").g("ino").s(), std::os::unix::fs::MetadataExt::ino(&mount).to_string());
    assert_eq!(receipt.g("ancestry").as_array().len(), ancestry(&directory).unwrap().len());
    assert_ne!(receipt.g("ancestry").as_array()[0].s(), "9");
    assert_eq!(receipt.g("bootSession").s(), "B");
    assert_eq!(rebind(&directory), Ok("current"));
}

#[test]
fn a_backing_that_is_not_the_published_image_or_a_mount_point_holding_entries_leaves_the_receipt_alone() {
    let directory = image("refused");
    let before = fs::read_to_string(directory.join("image.json")).unwrap();
    fs::hard_link(directory.join("fixed.dmg"), directory.join("second")).unwrap();
    assert!(rebind(&directory).is_err());
    fs::remove_file(directory.join("second")).unwrap();
    fs::write(directory.join("fixed.dmg"), vec![7u8; 8192]).unwrap();
    assert!(rebind(&directory).is_err());
    fs::write(directory.join("fixed.dmg"), vec![7u8; 4096]).unwrap();
    assert_eq!(fs::read_to_string(directory.join("image.json")).unwrap(), before);
}

#[test]
fn a_mount_point_holding_entries_keeps_the_held_mount_directory_identity() {
    let directory = image("held");
    fs::write(directory.join("m").join("stray"), "x").unwrap();
    assert_eq!(rebind(&directory), Ok("done"));
    assert_eq!(read(&directory).g("mountDirectory").g("ino").s(), "2");
}
