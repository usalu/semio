use super::*;
use std::{cell::Cell,fs};

#[test]
fn a_refused_commit_keeps_the_previous_bytes_and_removes_only_its_staging_name() {
    let root=std::env::var_os("SEMIO_TEST_ARTIFACT_DIR").map(std::path::PathBuf::from).unwrap_or_else(std::env::temp_dir)
        .join(format!("owned-file-{}",std::process::id()));
    fs::create_dir(&root).unwrap();
    let root=fs::canonicalize(root).unwrap();
    let workspace=Workspace::new(&root).unwrap();
    fs::write(root.join("report.json"),b"prior\n").unwrap();
    let original=workspace.entry_facts("report.json",&||false).unwrap().unwrap();
    let calls=Cell::new(0);
    let refuse=|| { calls.set(calls.get()+1); calls.get()==3 };
    let error=workspace.publish_owned_file("report.json","temporary",b"current\n",Some(&original),&refuse,&||Ok(())).unwrap_err();
    assert!(!error.committed);
    assert_eq!(error.error.kind,ErrorKind::Cancelled);
    assert_eq!(fs::read(root.join("report.json")).unwrap(),b"prior\n");
    assert!(!root.join("temporary").exists());
    workspace.publish_owned_file("report.json","temporary",b"current\n",Some(&original),&||false,&||Ok(())).unwrap();
    assert_eq!(fs::read(root.join("report.json")).unwrap(),b"current\n");
    fs::remove_dir_all(root).unwrap();
}
