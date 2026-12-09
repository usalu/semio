use super::*;
use std::fs;
use std::sync::atomic::{AtomicUsize, Ordering};

pub(super) struct Fixture(pub(super) PathBuf);

impl Fixture {
    pub(super) fn new() -> Self {
        static NEXT: AtomicUsize=AtomicUsize::new(0);
        let parent=std::env::var_os("SEMIO_TEST_ARTIFACT_DIR").map(PathBuf::from).unwrap_or_else(std::env::temp_dir);
        let root=parent.canonicalize().unwrap().join(format!("gm-{}-{}",std::process::id(),NEXT.fetch_add(1,Ordering::Relaxed)));
        fs::create_dir(&root).unwrap();
        Self(root)
    }
}

impl Drop for Fixture {
    fn drop(&mut self) { fs::remove_dir_all(&self.0).unwrap(); }
}

#[test]
fn material_observation_refuses_replaced_and_aliased_bytes() {
    let fixture=Fixture::new();
    let path=fixture.0.join("owner.json");
    fs::write(&path,"{\"a\":1}").unwrap();
    let mut authority=MaterialAuthority {
        root:fixture.0.clone(),
        workspace:Workspace::new(&fixture.0).unwrap(),
        ancestry:ancestry(&fixture.0,&||false).unwrap(),
        observations:BTreeMap::new(),rows:Vec::new(),graph_rows:0,protocol:String::new(),
    };
    let mut remaining=10;
    let seen=authority.observe("owner.json",true,&mut remaining,&||false).unwrap();
    assert_eq!(seen.digest,sha256_hex(b"{\"a\":1}"));
    assert_eq!(remaining,3);
    assert_eq!(authority.recheck(&||true),Err(RegistryError::Cancelled));
    assert!(matches!(authority.observe("absent",false,&mut remaining,&||false),Err(Missing)));
    let alias=fixture.0.join("alias");
    fs::hard_link(&path,&alias).unwrap();
    assert!(matches!(authority.observe("alias",false,&mut remaining,&||false),Err(Unavailable)));
    assert_eq!(authority.recheck(&||false),Err(Changed));
    fs::remove_file(alias).unwrap();
    fs::rename(&path,fixture.0.join("old")).unwrap();
    fs::write(path,"{\"a\":1}").unwrap();
    assert_eq!(authority.recheck(&||false),Err(Changed));
}

#[test]
fn sectional_rows_match_independent_json_order_and_ignored_sections() {
    let fixture=Fixture::new();
    let expected: serde_json::Value=serde_json::from_str(include_str!("🔣️.json")).unwrap();
    for row in expected["cases"].as_array().unwrap() {
        let path=fixture.0.join("row.json");
        fs::write(&path,row["text"].as_str().unwrap()).unwrap();
        let workspace=Workspace::new(&fixture.0).unwrap();
        let facts=workspace.entry_facts("row.json",&||false).unwrap().unwrap();
        let proof=Observation{facts,digest:String::new(),text:Some(fs::read_to_string(path).unwrap())};
        let ignore=row["ignore"].as_array().unwrap().iter().map(|value|value.as_str().unwrap()).collect::<Vec<_>>();
        let result=section_digest(&proof,&ignore,&||false);
        if let Some(digest)=row["digest"].as_str() {
            assert_eq!(result.unwrap(),digest,"{}",row["id"]);
        } else {
            assert!(result.is_err(),"{}",row["id"]);
        }
    }
}

#[test]
#[ignore = "observes the actual physical checkout and its independently computed roster"]
fn material_rows_match_original_node_oracle() {
    let root=PathBuf::from(std::env::var_os("SEMIO_WORKSPACE_ROOT").unwrap());
    let oracle=fs::read_to_string(std::env::var_os("SEMIO_TEST_MATERIAL_ORACLE").unwrap()).unwrap();
    let expected: serde_json::Value=serde_json::from_str(&oracle).unwrap();
    for sample in 0..5 {
        let start=std::time::Instant::now();
        let actual=MaterialAuthority::capture(&root,&||false).unwrap();
        let elapsed=start.elapsed().as_secs_f64()*1000.0;
        assert_eq!(actual.graph_rows() as u64,expected["graphRows"].as_u64().unwrap());
        assert_eq!(actual.protocol_digest(),expected["protocol"].as_str().unwrap());
        let rows=expected["rows"].as_array().unwrap();
        assert_eq!(actual.rows().len(),rows.len());
        for (row,expected) in actual.rows().iter().zip(rows) {
            assert_eq!(row.path,expected["path"].as_str().unwrap());
            assert_eq!(row.digest,expected["digest"].as_str().unwrap(),"{}",row.path);
        }
        eprintln!("{sample} {} {elapsed:.3}",rows.len());
    }
}

#[test]
#[ignore = "observes actual current Source and real private retained conformance records"]
fn native_derived_receipts_match_retained_current_source() {
    let root=PathBuf::from(std::env::var_os("SEMIO_WORKSPACE_ROOT").unwrap());
    let oracle=fs::read_to_string(std::env::var_os("SEMIO_TEST_CONFORMANCE_RECEIPTS").unwrap()).unwrap();
    let expected: serde_json::Value=serde_json::from_str(&oracle).unwrap();
    let directory=PathBuf::from(expected["directory"].as_str().unwrap());
    for sample in 0..5 {
        let start=std::time::Instant::now();
        let authority=CurrentSourceAuthority::capture(&root,&directory,&||false).unwrap();
        let time=start.elapsed().as_secs_f64()*1000.0;
        for (row,wanted) in authority.derived().iter().zip(expected["stamps"].as_array().unwrap()) {
            assert_eq!(row.id,wanted["id"].as_str().unwrap());
            assert_eq!(row.key,wanted["key"].as_str().unwrap());
            assert_eq!(row.stamp.as_deref(),wanted["stamp"].as_str());
        }
        assert_eq!(authority.derived().len(),expected["stamps"].as_array().unwrap().len());
        assert_eq!(authority.recheck(&||true),Err(RegistryError::Cancelled));
        eprintln!("conformance sample {sample}: {} stamps, {} rows, {time:.3} ms",authority.derived().len(),authority.rows().len());
    }
    let authority=CurrentSourceAuthority::capture(&root,&directory,&||false).unwrap();
    let stamp=&authority.derived()[0];
    let path=directory.join(&stamp.id).join(format!("{}.json",stamp.key));
    let bytes=fs::read(&path).unwrap();
    let wrong=directory.join("replacement.json");
    fs::write(&wrong,&bytes).unwrap();
    fs::rename(&wrong,&path).unwrap();
    assert_eq!(authority.recheck(&||false),Err(Changed));
    let modified=String::from_utf8(bytes.clone()).unwrap().replace(stamp.stamp.as_deref().unwrap(),&"f".repeat(64));
    fs::write(&path,modified).unwrap();
    let refused=CurrentSourceAuthority::capture(&root,&directory,&||false);
    fs::write(&path,bytes).unwrap();
    assert!(matches!(refused,Err(RegistryError::Invalid)|Err(Changed)));
    let empty=directory.with_file_name("missing-receipts");
    fs::create_dir_all(&empty).unwrap();
    let unproven=CurrentSourceAuthority::capture(&root,&empty,&||false).unwrap();
    fs::remove_dir_all(&empty).unwrap();
    assert!(unproven.derived().iter().all(|row|row.stamp.is_none()));
}
