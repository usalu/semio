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
    drop(workspace);
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn owned_file_publication_matches_portable_effects() {
    let rows:serde_json::Value=serde_json::from_str(include_str!("cases.json")).unwrap();
    for row in rows.as_array().unwrap() {
        let root=super::super::tests::root(row["case"].as_str().unwrap());
        let workspace=Workspace::new(&root).unwrap();
        workspace.ensure_owned_directory("reports").unwrap();
        let reports=Workspace::new(root.join("reports")).unwrap();
        let name="Bericht-🦑.json";
        let target=root.join("reports").join(name);
        let stage=root.join("reports").join("stage");
        if let Some(before)=row["before"].as_str() { fs::write(&target,before).unwrap(); }
        let expected=reports.entry_facts(name,&||false).unwrap();
        let checks=Cell::new(0);
        let admissible=|| {
            checks.set(checks.get()+1);
            if checks.get()==2 {
                if let Some(value)=row["intervening"].as_str() { fs::write(&target,value).unwrap(); }
            }
            Ok(())
        };
        let polls=Cell::new(0);
        let cancelled=|| {
            polls.set(polls.get()+1);
            row["cancel"].as_bool().unwrap() && polls.get()==3
        };
        let result=reports.publish_owned_file(name,"stage",b"candidate",expected.as_ref(),&cancelled,&admissible);
        let status=match result {
            Ok(facts)=>{
                let named=reports.entry_facts(name,&||false).unwrap().unwrap();
                assert_eq!(facts.physical_identity(),named.physical_identity());
                "published"
            },
            Err(failure)=>{
                assert!(!failure.committed);
                match failure.error.kind {
                    ErrorKind::Cancelled=>"cancelled",
                    ErrorKind::Conflict=>"conflict",
                    other=>panic!("Unexpected publication error {other:?}"),
                }
            },
        };
        assert_eq!(row["status"],status,"{}",row["case"]);
        assert_eq!(row["after"],fs::read_to_string(target).unwrap(),"{}",row["case"]);
        assert!(!stage.exists());
        drop((reports,workspace));
        fs::remove_dir_all(root).unwrap();
    }
}
