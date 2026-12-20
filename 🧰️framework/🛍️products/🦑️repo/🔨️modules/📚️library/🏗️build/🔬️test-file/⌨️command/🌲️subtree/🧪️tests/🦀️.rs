use super::*;
use std::{fs, path::PathBuf, time::{SystemTime, UNIX_EPOCH}};

struct Scratch(PathBuf);
impl Drop for Scratch {
    fn drop(&mut self) { let _ = fs::remove_dir_all(&self.0); }
}

fn fixture() -> Value {
    serde_json::from_str(include_str!("🔣️.json")).unwrap()
}

#[test]
fn declares_only_one_dry_run_subtree() {
    for row in fixture()["arguments"].as_array().unwrap() {
        let mut args = vec!["test-file".to_owned()];
        args.extend(serde_json::from_value::<Vec<String>>(row["args"].clone()).unwrap());
        assert_eq!(super::super::arguments(&args).unwrap().is_ok(), row["native"].as_bool().unwrap(), "{row}");
    }
}

#[test]
fn physical_members_match_the_neutral_subtree() {
    let data = fixture();
    let parent = std::env::var_os("SEMIO_TEST_ARTIFACT_DIR").map(PathBuf::from).unwrap_or_else(std::env::temp_dir);
    let scratch = Scratch(parent.join(format!("tf-{}-{}", std::process::id(),
        SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos())));
    fs::create_dir(&scratch.0).unwrap();
    let root = scratch.0.canonicalize().unwrap();
    for (name, value) in data["files"].as_object().unwrap() {
        let path = root.join(name);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, value.as_str().unwrap()).unwrap();
    }
    for directory in data["directories"].as_array().unwrap() {
        fs::create_dir(root.join(directory.as_str().unwrap())).unwrap();
    }
    #[cfg(unix)]
    for (name, target) in data["links"].as_object().unwrap() {
        std::os::unix::fs::symlink(root.join(target.as_str().unwrap()), root.join(name)).unwrap();
    }
    let encoded = data["table"].to_string();
    let table = super::super::parse_bounded_buffer(&encoded, super::super::JsonBufferBounds::for_bytes(encoded.len()), &|| false).unwrap();
    let policy = Value::Null;
    let tables = [("area", &policy, table)];
    let workspace = Workspace::new(&root).unwrap();
    for row in data["cases"].as_array().unwrap() {
        let selected = select(&root, &root, row["path"].as_str().unwrap(), &workspace, &tables, &|| false);
        if row["refusal"] == "boundary" {
            assert_eq!(selected, Err(Refusal::Boundary), "{row}");
        } else {
            assert_eq!(serde_json::to_value(selected.unwrap()).unwrap(), row["files"], "{row}");
        }
    }
}

#[test]
fn never_returns_partial_selection_when_work_is_refused() {
    for row in fixture()["budget"].as_array().unwrap() {
        let limits = Limits {
            maximum_entries: row["maximumEntries"].as_u64().unwrap() as usize,
            maximum_directories: row["maximumDirectories"].as_u64().unwrap() as usize,
            maximum_classification_bytes: 64,
        };
        let mut list = |directory: &str| -> Result<Vec<Entry>, Refusal> {
            let rows: &[(&str, bool)] = if directory == "area" { &[("a", false), ("b", false), ("dir", true)] } else { &[] };
            Ok(rows.iter().map(|(name, directory_entry)| Entry {
                path: format!("{directory}/{name}"), name: (*name).into(), directory: *directory_entry,
            }).collect())
        };
        let wanted = if row["refusal"] == "too-wide" { Refusal::TooWide } else { Refusal::Unavailable };
        let selected = files("area", &limits, row["maximumFiles"].as_u64().unwrap() as usize,
            &mut list, &mut |_| Ok(true), &|| row["cancelled"].as_bool().unwrap());
        assert_eq!(selected, Err(wanted), "{row}");
    }
}
