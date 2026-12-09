//! 🧪️ The authored generated-input fixture exercises real filesystem metadata.

use super::*;
use std::time::Duration;

fn time(ms: u64) -> fs::FileTimes {
    fs::FileTimes::new().set_modified(UNIX_EPOCH + Duration::from_millis(ms))
}

fn directory_times(path: &Path, time: fs::FileTimes) -> io::Result<()> {
    #[cfg(windows)]
    {
        use std::os::windows::fs::OpenOptionsExt;
        fs::OpenOptions::new().access_mode(0x100).custom_flags(0x0200_0000).open(path)?.set_times(time)
    }
    #[cfg(not(windows))]
    fs::File::open(path)?.set_times(time)
}

fn paths(value: &Value) -> Vec<&str> {
    value.as_array().unwrap().iter().map(|value| value.as_str().unwrap()).collect()
}

#[test]
fn observes_pattern_deletion_inputs_dependency_sources_and_output_stamps() {
    let fixture: Value = serde_json::from_str(include_str!("vectors.json")).unwrap();
    let parent = PathBuf::from(std::env::var_os("SEMIO_TEST_ARTIFACT_DIR").expect("owned test artifact root"));
    let root = parent.join(format!("owners-{}", std::process::id()));
    fs::create_dir(&root).unwrap();
    let _scratch = Cleanup(root.clone());
    let mut directories = std::collections::BTreeSet::new();
    for file in fixture["files"].as_array().unwrap() {
        let path = root.join(file["path"].as_str().unwrap());
        let directory = path.parent().unwrap();
        fs::create_dir_all(directory).unwrap();
        fs::File::create(path.clone()).unwrap().set_times(time(file["modifiedMs"].as_u64().unwrap())).unwrap();
        directories.extend(directory.ancestors().take_while(|path| path.starts_with(&root)).map(Path::to_path_buf));
    }
    for directory in directories {
        directory_times(&directory,time(fixture["directoriesModifiedMs"].as_u64().unwrap())).unwrap();
    }
    let candidates: Vec<_> = fixture["candidates"].as_array().unwrap().iter().map(|row| Candidate {
        target: row["target"].as_str().unwrap(), roots: paths(&row["roots"]), patterns: paths(&row["patterns"]),
        sources: paths(&row["sources"]), asked: row["asked"].as_f64().unwrap(),
    }).collect();
    let actual = stale(&root, &candidates, &|| false).unwrap();
    let actual = actual.into_iter().map(|row| (row.target, row.newest_input)).collect::<Vec<_>>();
    let expected = fixture["stale"].as_array().unwrap().iter().map(|row| (row["target"].as_str().unwrap(), row["newestInput"].as_f64().unwrap())).collect::<Vec<_>>();
    assert_eq!(actual, expected);
    let expected = &fixture["stamp"];
    let stamp = output_stamp(&root, &paths(&expected["roots"]), &|| false).unwrap();
    assert_eq!(stamp, Stamp { count: expected["count"].as_u64().unwrap() as usize, newest: expected["newest"].as_f64().unwrap() });
    assert_eq!(stale(&root, &candidates, &|| true).err().unwrap().kind(), io::ErrorKind::Interrupted);
    #[cfg(unix)]
    {
        std::os::unix::fs::symlink(&root,root.join("generated/cycle")).unwrap();
        assert_eq!(output_stamp(&root,&["generated"],&||false).unwrap(),stamp);
        assert!(output_stamp(&root,&["generated/cycle/generated"],&||false).unwrap().count==0);
    }
    assert!(output_stamp(&root,&["../outside"],&||false).is_err());
}

struct Cleanup(PathBuf);

impl Drop for Cleanup { fn drop(&mut self) { let _ = fs::remove_dir_all(&self.0); } }

#[test]
fn discovers_authored_wasm_outputs_in_physical_project_roots() {
    let fixture: Value = serde_json::from_str(include_str!("wasm.json")).unwrap();
    let parent = PathBuf::from(std::env::var_os("SEMIO_TEST_ARTIFACT_DIR").expect("owned test artifact root"));
    let root = parent.join(format!("wasm-{}",std::process::id()));
    fs::create_dir(&root).unwrap();
    let _scratch = Cleanup(root.clone());
    for project in fixture["projects"].as_array().unwrap() {
        let path = root.join(project["directory"].as_str().unwrap());
        fs::create_dir_all(&path).unwrap();
        fs::write(path.join("📋️project.json"),project["project"].to_string()).unwrap();
    }
    #[cfg(unix)]
    std::os::unix::fs::symlink(root.join("elsewhere"),root.join("projects/linked")).unwrap();
    let found = wasm::discover(&root,&paths(&fixture["roots"]),&paths(&fixture["skip"]),&||false).unwrap();
    assert_eq!(found.len(),2);
    for expected in fixture["expected"].as_array().unwrap() {
        let producer = &found[expected["specifier"].as_str().unwrap()];
        assert_eq!(producer.target,expected["target"].as_str().unwrap());
        assert_eq!(producer.record,expected["record"].as_str().unwrap());
        assert_eq!(producer.declarations.as_deref(),expected["declarations"].as_str());
        assert_eq!(
            producer.managed_declaration.as_ref().map(|(owner, file)| (owner.as_str(),file.as_str())),
            expected["managedDeclaration"]["sourceOwner"].as_str().zip(expected["managedDeclaration"]["file"].as_str())
        );
    }
    assert_eq!(wasm::discover(&root,&paths(&fixture["roots"]),&[],&||true).err().unwrap().kind(),io::ErrorKind::Interrupted);
}
