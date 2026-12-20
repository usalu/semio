//! 🧪️ Exercises the shared ledger fixture on a real, private filesystem.

use super::*;

pub(super) struct Scratch(pub(super) PathBuf);
impl Drop for Scratch { fn drop(&mut self) { let _=fs::remove_dir_all(&self.0); } }

#[test]
fn partition_use_reports_observed_allocation() {
    let mut row=PartitionRow { id:"test".into(),kind:"partition",directory:PathBuf::new(),state:"mounted",measure:Measured{used_bytes:Some(20),..Measured::UNKNOWN},budget_bytes:None,capacity_bytes:Some(100),owner:String::new(),envelope_bytes:None,declared_bytes:None,recreate:false,host_allocated_bytes:None,reclaimable_bytes:None };
    let measured=partition_use(&row);
    assert_eq!((measured.used_bytes,measured.envelope_bytes,measured.allocated_bytes),(20,Some(100),Some(20)));
    row.host_allocated_bytes=Some(30);
    assert_eq!(partition_use(&row).allocated_bytes,Some(30));
    row.host_allocated_bytes=None;
    row.measure=Measured::UNKNOWN;
    assert_eq!(partition_use(&row).allocated_bytes,None);
}

#[test]
fn shallow_report_preserves_sizes_retires_and_loose_totals() {
    let input: Value = serde_json::from_str(include_str!("🧫️fixtures/shallow-ledger.json")).unwrap();
    let parent=std::env::var_os("SEMIO_TEST_ARTIFACT_DIR").map(PathBuf::from).unwrap_or_else(std::env::temp_dir);
    fs::create_dir_all(&parent).unwrap();
    let scratch=Scratch(parent.join(format!("cache-status-{}-{}",std::process::id(),now_ms())));
    fs::create_dir(&scratch.0).unwrap();
    let repository=scratch.0.join(".🧬semio/🦑️repo/⚡️cache");
    fs::create_dir_all(&repository).unwrap();
    for path in input["directories"].as_array().unwrap() { fs::create_dir_all(scratch.0.join(path.as_str().unwrap())).unwrap(); }
    let file=repository.join(RUNTIME["sizeLedgerFile"].as_str().unwrap());
    fs::write(&file,json!({"version":1,"records":input["records"]}).to_string()).unwrap();
    let args:Vec<String>=serde_json::from_value(input["args"].clone()).unwrap();
    let request=parse(&args).unwrap().unwrap();
    let report=build_report(&scratch.0,&scratch.0.join("home"),&request,&||false,&|_,_|{}).unwrap();
    let partitions:Vec<_>=report.partitions.iter().map(|row|json!([row.id,row.state,row.measure.used_bytes,row.measure.source])).collect();
    let areas:Vec<_>=report.areas.iter().map(|row|json!([row.id,row.measure.used_bytes,row.measure.partial])).collect();
    let totals:Vec<_>=report.roots.iter().map(|row|json!([row.id,row.used_bytes,row.partial])).collect();
    let entries=|rows:&[EntryRow]|rows.iter().map(|row|json!([row.path,row.measure.used_bytes])).collect::<Vec<_>>();
    assert_eq!(json!({"partitions":partitions,"areas":areas,"totals":totals,"retired":entries(&report.retired),"undeclared":entries(&report.undeclared)}),input["expected"]);
    let loose=report.machine.stores.iter().find(|row|row.id=="loose").unwrap();
    assert_eq!(loose.used_bytes,157);
    for language in ["en","de"] {
        let text=render::format(language,&report);
        assert!(text.contains(&render::text(language,"status.partitions",&[])));
        assert!(text.contains(&render::text(language,"status.retired",&[])));
    }
    fs::write(&file,r#"{"version":1,"records":{"fleet-state":{"usedBytes":33,"partial":false,"atMs":0,"bad":true}}}"#).unwrap();
    let malformed=build_report(&scratch.0,&scratch.0.join("home"),&request,&||false,&|_,_|{}).unwrap();
    assert!(malformed.partitions.iter().all(|row|row.measure.used_bytes.is_none()));
    assert!(matches!(build_report(&scratch.0,&scratch.0.join("home"),&request,&||true,&|_,_|{}),Err(ProbeError::Cancelled)));
}


#[cfg(unix)]
#[test]
fn deep_loose_records_physical_bytes_once_and_never_publishes_after_cancellation() {
    use std::{os::unix::fs::{symlink,MetadataExt},sync::atomic::{AtomicBool,Ordering}};
    let input:Value=serde_json::from_str(include_str!("🧫️fixtures/deep-loose.json")).unwrap();
    let parent=std::env::var_os("SEMIO_TEST_ARTIFACT_DIR").map(PathBuf::from).unwrap_or_else(std::env::temp_dir);
    fs::create_dir_all(&parent).unwrap();
    let scratch=Scratch(parent.canonicalize().unwrap().join(format!("cache-deep-{}-{}",std::process::id(),now_ms())));
    fs::create_dir(&scratch.0).unwrap();
    let root=scratch.0.join(".cache").join(input["area"].as_str().unwrap());
    fs::create_dir_all(&root).unwrap();
    for file in input["files"].as_array().unwrap() {
        let path=root.join(file[0].as_str().unwrap());
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path,file[1].as_str().unwrap()).unwrap();
    }
    fs::hard_link(root.join(input["hardlink"][0].as_str().unwrap()),root.join(input["hardlink"][1].as_str().unwrap())).unwrap();
    let outside=scratch.0.join("potential-outside");fs::write(&outside,"file outside charged area").unwrap();
    symlink(outside,root.join(input["symlink"].as_str().unwrap())).unwrap();
    let file=scratch.0.join(LEDGER.roots[0].1.directory.as_str()).join(RUNTIME["sizeLedgerFile"].as_str().unwrap());
    let args=["status".to_owned(),"--deep".into(),format!("--area={}",input["area"].as_str().unwrap()),"--budget=48GiB".into()];
    let request=parse(&args).unwrap().unwrap();
    let stop=AtomicBool::new(false);
    let mark=|_:&str,_|stop.store(true,Ordering::Relaxed);
    let cancelled=||stop.load(Ordering::Relaxed);
    assert!(matches!(build_report(&scratch.0,&scratch.0,&request,&cancelled,&mark),Err(ProbeError::Cancelled)));
    assert!(!file.exists());
    let expected:u64=input["filesToCharge"].as_array().unwrap().iter().map(|name|{
        let facts=root.join(name.as_str().unwrap()).metadata().unwrap();
        if facts.blocks()==0 {facts.len()} else {facts.blocks()*512}
    }).sum();
    let report=build_report(&scratch.0,&scratch.0,&request,&||false,&|_,_|{}).unwrap();
    let row=&report.areas[0];
    assert_eq!(json!(row.entries),input["entries"]);
    assert_eq!(row.measure.used_bytes,Some(expected));
    assert_eq!(row.measure.source,"walked");
    let published=read_sizes(&file);
    assert_eq!(published[input["area"].as_str().unwrap()].used_bytes,expected);
    let shallow=parse(&[args[0].clone(),args[2].clone(),args[3].clone()]).unwrap().unwrap();
    let recorded=build_report(&scratch.0,&scratch.0,&shallow,&||false,&|_,_|{}).unwrap();
    assert_eq!(recorded.areas[0].measure.used_bytes,Some(expected));
    assert_eq!(recorded.areas[0].measure.source,"recorded");
    let guarded=parse(&["status".into(),"--deep".into(),"--area=rust".into()]).unwrap().unwrap();
    assert!(matches!(build_report(&scratch.0,&scratch.0,&guarded,&||false,&|_,_|{}),Err(ProbeError::Unavailable)));
}

#[test]
fn a_host_sized_image_below_its_declaration_is_no_recreate_pending() {
    let protocol:Value=serde_json::from_str::<Value>(DIRECTORY_PARTITION_SCHEMA).unwrap()["definitions"]["Protocol"]["const"].clone();
    let parent=std::env::var_os("SEMIO_TEST_ARTIFACT_DIR").map(PathBuf::from).unwrap_or_else(std::env::temp_dir);
    fs::create_dir_all(&parent).unwrap();
    let scratch=Scratch(parent.join(format!("cache-sized-{}-{}",std::process::id(),now_ms())));
    let declared=PARTITIONS["graph"].capacity_bytes;
    let image=scratch.0.join(&PARTITIONS["graph"].directory);
    fs::create_dir_all(image.join(protocol["root"].as_str().unwrap())).unwrap();
    for (actual,expected) in [(declared/2,declared/2),(declared,declared)] {
        fs::write(image.join(protocol["receipt"].as_str().unwrap()),json!({"version":1,"maximumPhysicalBytes":actual}).to_string()).unwrap();
        let request=parse(&["status".to_owned(),"--area=graph".to_owned()]).unwrap().unwrap();
        let report=build_report(&scratch.0,&scratch.0.join("home"),&request,&||false,&|_,_|{}).unwrap();
        let row=report.partitions.iter().find(|row|row.id=="graph").unwrap();
        assert_eq!((row.envelope_bytes,row.declared_bytes,row.recreate),(Some(expected),Some(declared),false));
        for language in ["en","de"] {
            let note=render::text(language,"note.recreate",&[("actual",render::bytes(actual)),("declared",render::bytes(declared))]);
            assert!(!render::format(language,&report).contains(&note),"{language} {actual}");
        }
    }
}

#[test]
fn the_unit_cache_lives_in_the_funded_lane_on_darwin_and_in_the_rust_partition_elsewhere() {
    let input:Value=serde_json::from_str(include_str!("../../../../⚡️caching/💾️storage/🧾️ledger/🧪️tests/🧫️fixtures/funded-lane.json")).unwrap();
    let area=LEDGER.areas.iter().find(|area|area.id==input["area"].as_str().unwrap()).expect("the unit cache is a declared area");
    let funded=area.funded.as_ref().expect("the unit cache declares a funded layout");
    assert_eq!((funded.platforms.as_slice(),funded.parent.as_str(),area.partition.as_deref()),(&["darwin".to_owned()][..],"darwinCompilerParent",Some("rust")));
    let mount=observe::mount_name();
    let expected:Vec<&str>=input["expected"].as_array().unwrap().iter().map(|row|row.as_str().unwrap()).collect();
    for (case,expected) in input["cases"].as_array().unwrap().iter().zip(expected) {
        let live=case["live"].as_str().map(str::to_owned);
        let chosen=case["chosen"].as_str().unwrap().to_owned();
        let env=|name:&str|if name==short_base::override_name() {Some(chosen.clone())} else if name=="SEMIO_SOURCE_SNAPSHOT_LIVE_ROOT" {live.clone()} else {None};
        let image=funded::image_directory(Path::new(case["workspace"].as_str().unwrap()),Path::new("/home/nobody"),case["platform"].as_str().unwrap(),area,&PARTITIONS,&env).unwrap();
        assert_eq!(image.join(mount).join(area.directory.as_ref().unwrap()),Path::new(expected),"{}",case["id"]);
    }
}

#[test]
fn a_funded_lane_is_observed_as_its_own_image_and_the_rust_partition_is_not_asked_for_the_unit_cache() {
    let area=LEDGER.areas.iter().find(|area|area.id=="unit-cache").unwrap();
    let workspace=Path::new("/work/semio");
    let env=|name:&str|if name==short_base::override_name() {Some("/Volumes/short".to_owned())} else {None};
    let lane=funded::image_directory(workspace,Path::new("/home/nobody"),"darwin",area,&PARTITIONS,&env).unwrap();
    let rust=funded::image_directory(workspace,Path::new("/home/nobody"),"linux",area,&PARTITIONS,&env).unwrap();
    assert!(lane.starts_with("/Volumes/short/o") && lane.to_str().unwrap().contains("/x/p-"));
    assert_eq!(rust,workspace.join(&PARTITIONS["rust"].directory));
    assert_ne!(lane,rust);
}
