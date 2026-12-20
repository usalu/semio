//! 🧪️ Checks directory partition facts against the portable filesystem scenarios.

use super::*;
use std::{fs, time::{Duration, UNIX_EPOCH}};

#[test]
fn requires_both_entries_to_share_the_partition_volume() {
    let fixture = Json::parse(include_str!("🔣️facts.json")).expect("authored storage facts");
    for case in fixture.g("volumeCases").as_array() {
        let volume = |name| case.g(name).compact().parse::<u64>().unwrap();
        assert_eq!(
            identity::same_volume(volume("partition"), volume("anchor"), volume("root")),
            case.g("matches").compact() == "true",
            "{}",
            case.compact(),
        );
    }
}

#[test]
fn names_a_data_root_on_another_volume_as_a_surviving_mount() {
    let fixture = Json::parse(include_str!("🔣️facts.json")).expect("authored storage facts");
    for case in fixture.g("mountCases").as_array() {
        let volume = |name| case.g(name).compact().parse::<u64>().unwrap();
        assert_eq!(identity::other_volume(volume("partition"), volume("root")), case.g("foreign").compact() == "true", "{}", case.compact());
    }
}

#[cfg(unix)]
#[test]
fn refuses_symbolic_partition_entries() {
    use std::os::unix::fs::symlink;

    let base = std::env::var_os("SEMIO_TEST_ARTIFACT_DIR").map_or_else(std::env::temp_dir, PathBuf::from);
    let base = base.join(format!("doctor-linked-backing-{}", std::process::id()));
    let directory = base.join("partition");
    fs::create_dir_all(directory.join("m")).unwrap();
    fs::File::create(directory.join("fixed.dir")).unwrap();
    assert_eq!(root(&directory), Some(directory.join("m")));
    symlink(&directory, base.join("alias")).unwrap();
    assert_eq!(root(&base.join("alias")), None);
    fs::rename(directory.join("fixed.dir"), base.join("anchor")).unwrap();
    symlink(base.join("anchor"), directory.join("fixed.dir")).unwrap();
    assert_eq!(root(&directory), None);
    fs::remove_file(directory.join("fixed.dir")).unwrap();
    fs::rename(base.join("anchor"), directory.join("fixed.dir")).unwrap();
    fs::rename(directory.join("m"), base.join("data")).unwrap();
    symlink(base.join("data"), directory.join("m")).unwrap();
    assert_eq!(root(&directory), None);
    fs::remove_dir_all(&base).unwrap();
}

#[test]
fn observes_only_the_declared_directory_and_publication_facts() {
    let fixture = Json::parse(include_str!("🔣️facts.json")).expect("authored storage facts");
    let base = std::env::var_os("SEMIO_TEST_ARTIFACT_DIR").map_or_else(std::env::temp_dir, PathBuf::from);
    let base = base.join(format!("doctor-storage-{}", std::process::id()));
    let stamp = UNIX_EPOCH + Duration::from_secs(1_700_000_000);
    let now = stamp + Duration::from_secs(11);
    fs::create_dir(&base).unwrap();
    let base = fs::canonicalize(base).unwrap();
    for (index, case) in fixture.g("cases").as_array().iter().enumerate() {
        let directory = base.join(index.to_string());
        for entry in case.g("layout").as_array() {
            let name = entry.s();
            let at = directory.join(name);
            if name.ends_with('/') {
                fs::create_dir_all(at).unwrap();
            } else {
                fs::create_dir_all(at.parent().unwrap()).unwrap();
                let file = fs::File::create(at).unwrap();
                file.set_modified(stamp).unwrap();
            }
        }
        if let Some(receipt) = case.g("imageReceipt").as_str() {
            let workspace = semio_framework_filesystem_workspace::Workspace::new(&directory).unwrap();
            let backing = workspace.entry_facts("fixed.dmg", &|| false).unwrap().unwrap();
            let (dev, ino) = backing.physical_identity();
            let size = backing.byte_length();
            let ancestors: Vec<String> = directory.ancestors().skip(1).map(|path| semio_framework_filesystem_workspace::Workspace::new(path).unwrap().root_identity().unwrap().1.to_string()).collect();
            let mut record = serde_json::json!({"version": 1, "dev": dev, "ino": ino, "size": size, "mountDirectory": {"dev": dev.to_string()}, "ancestry": ancestors});
            match receipt {
                "exact" => (),
                "renumbered" => { record["dev"] = serde_json::json!(dev ^ 1); record["mountDirectory"]["dev"] = serde_json::json!((dev ^ 1).to_string()); },
                "mount-device" => record["mountDirectory"]["dev"] = serde_json::json!((dev ^ 1).to_string()),
                "ancestry" => record["ancestry"][0] = serde_json::json!("0"),
                "missing-ancestry" => { record.as_object_mut().unwrap().remove("ancestry"); },
                "malformed" => record["dev"] = serde_json::json!(dev.to_string()),
                "ino" => record["ino"] = serde_json::json!(ino ^ 1),
                "size" => record["size"] = serde_json::json!(size + 1),
                _ => panic!("unknown image receipt fixture"),
            }
            fs::write(directory.join("image.json"), record.to_string()).unwrap();
        }
        let expected = Json::obj().with("id", Json::str("products")).with("state", case.g("state").clone())
            .with("publication", case.g("publication").clone()).with("publicationAgeSeconds", case.g("age").clone());
        assert_eq!(row("products", &directory, now).compact(), expected.compact(), "{}", case.g("name").s());
    }
    fs::remove_dir_all(&base).unwrap();
}

#[test]
fn existing_backing_and_dependency_recovery_use_the_same_directory_observation() {
    let fixture = Json::parse(include_str!("🔣️binding.json")).expect("authored dependency binding facts");
    let base = std::env::var_os("SEMIO_TEST_ARTIFACT_DIR").map_or_else(std::env::temp_dir, PathBuf::from);
    let base = base.join(format!("doctor-binding-{}", std::process::id()));
    fs::create_dir(&base).unwrap();
    for case in fixture.g("cases").as_array() {
        let directory = base.join(case.g("id").s());
        for entry in case.g("layout").as_array() {
            let at = directory.join(entry.s());
            if entry.s().ends_with('/') {
                fs::create_dir_all(at).unwrap();
            } else {
                fs::create_dir_all(at.parent().unwrap()).unwrap();
                fs::File::create(at).unwrap();
            }
        }
        let current = case.g("disk").s() == "current";
        assert_eq!(root(&directory), current.then(|| directory.join("m")), "{}", case.g("id").s());
        assert_eq!(blocks_opening(&directory), case.g("blocked").compact() == "true", "{}", case.g("id").s());
    }
    fs::remove_dir_all(&base).unwrap();
}

#[test]
fn unknown_partition_never_passes_dependency_admission() {
    assert!(super::super::partition_blocks_opening(Path::new("."), "unknown-partition"));
}
