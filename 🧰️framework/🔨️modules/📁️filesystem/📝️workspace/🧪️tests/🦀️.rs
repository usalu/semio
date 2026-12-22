//! 🧪️ The shared portable contract and actual physical source-command laws.

use super::*;
use serde_json::Value;

fn fixture() -> Value { serde_json::from_str(include_str!("../🧫️fixtures/🔣️.json")).unwrap() }
pub(super) fn root(name:&str)->PathBuf {
    let output=std::env::var_os("SEMIO_TEST_ARTIFACT_DIR").expect("Explicit ticket artifact directory required");
    let root=PathBuf::from(output).join(format!("{:.3}-{:x}-{:x}",name,std::process::id(),SERIAL.fetch_add(1,Ordering::Relaxed)));
    fs::create_dir_all(&root).unwrap();root
}
pub(super) fn journal(root:&Path)->PathBuf{root.join(STATE).join("segments").join("00000000")}
fn code(error:ErrorKind)->&'static str { match error {ErrorKind::InvalidPath=>"invalid-path",ErrorKind::NotText=>"not-text",ErrorKind::TooLarge=>"too-large",_=>"other"} }

#[test]
fn listing_refuses_a_replaced_directory() {
    let scratch = root("list");
    let fixture: Value = serde_json::from_str(include_str!("physical-read.json")).unwrap();
    let row = &fixture["listingRebind"];
    let name = row["name"].as_str().unwrap();
    let children = row["children"].as_array().unwrap();
    let named = scratch.join(name);
    fs::create_dir(&named).unwrap();
    for child in children { fs::write(named.join(child.as_str().unwrap()),b"item").unwrap(); }
    let workspace = Workspace::new(&scratch).unwrap();
    let mut rebound = false;
    let result = workspace.list(name,&AtomicBool::new(false),&mut |progress| {
        if progress.stage == Stage::Listing && progress.completed == 1 {
            match fs::rename(&named,scratch.join("original")) {
                Ok(()) => rebound = true,
                #[cfg(windows)]
                Err(error) if matches!(error.raw_os_error(),Some(5 | 32)) => return,
                Err(error) => panic!("Could not replace fixture directory: {error}"),
            }
            fs::create_dir(&named).unwrap();
            for child in children { fs::create_dir(named.join(child.as_str().unwrap())).unwrap(); }
        }
    });
    fs::remove_dir_all(scratch).unwrap();
    if rebound {
        assert_eq!(format!("{:?}",result.unwrap_err().kind).to_lowercase(),row["result"]);
    } else {
        assert!(cfg!(windows));
        let entries=result.unwrap();
        assert_eq!(entries.len(),children.len());
        assert!(entries.iter().all(|entry| !entry.directory));
    }
}

#[test]
fn source_workspace_shared_portable_contract() {
    let rows=fixture();
    assert_eq!(rows["policy"]["maximumFileBytes"].as_u64(),Some(MAXIMUM_FILE_BYTES as u64));
    assert_eq!(rows["policy"]["maximumDirectoryEntries"].as_u64(),Some(MAXIMUM_DIRECTORY_ENTRIES as u64));
    assert_eq!(rows["policy"]["maximumPathUnits"].as_u64(),Some(MAXIMUM_PATH_UNITS as u64));
    assert_eq!(rows["policy"]["maximumJournalBytes"].as_u64(),Some(MAXIMUM_JOURNAL_BYTES));
    for row in rows["cases"].as_array().unwrap(){
        let result=validate_relative(row["path"].as_str().unwrap()).and_then(|_|validate_text(row["text"].as_str().unwrap()));
        assert_eq!(result.is_ok(),row["valid"].as_bool().unwrap(),"{}",row["name"]);
        if let Err(error)=result{assert_eq!(code(error.kind),row["code"].as_str().unwrap(),"{}",row["name"]);}
    }
}

#[test]
fn source_workspace_unicode_save_reopen_and_retained_event_predecessor() {
    let root=root("save");let name="Grüße 🦑.txt";let before="first\r\n🦑\r\n";fs::write(root.join(name),before).unwrap();
    let workspace=Workspace::new(&root).unwrap();let cancel=AtomicBool::new(false);let mut events=Vec::new();
    let loaded=workspace.load(name,&cancel,&mut |p|events.push(p.stage)).unwrap();
    let saved=workspace.save(name,&loaded.revision,"second\r\n🦑\r\n",&cancel,&mut |p|events.push(p.stage)).unwrap();
    assert_eq!(saved.text,"second\r\n🦑\r\n");assert_ne!(saved.revision,loaded.revision);
    assert_eq!(workspace.load(name,&cancel,&mut |_|{}).unwrap().text,saved.text);
    let history=fs::read_dir(journal(&root)).unwrap().map(|e|e.unwrap().path()).collect::<Vec<_>>();
    let outcome=history.iter().find(|p|p.extension().is_some_and(|e|e=="outcome")).unwrap();let receipt=fs::read_to_string(outcome).unwrap();let prior=root.join(receipt.lines().nth(3).unwrap());assert_eq!(fs::read_to_string(&prior).unwrap(),before);
    let recovered=workspace.load_recovery(prior.to_str().unwrap(),&cancel,&mut |_|{}).unwrap();assert_eq!(recovered.text,before);assert!(workspace.save(&recovered.path,&recovered.revision,"forbidden",&cancel,&mut |_|{}).is_err());
    assert!(history.iter().any(|p|p.extension().is_some_and(|e|e=="outcome")));
    assert!(events.contains(&Stage::Staging)&&events.contains(&Stage::Publishing)&&events.contains(&Stage::Complete));
}

#[test]
fn source_workspace_foreign_revision_and_final_checkpoint_edits_are_preserved() {
    for final_checkpoint in [false,true]{
        let root=root("conflict");fs::write(root.join("a.txt"),"before").unwrap();let workspace=Workspace::new(&root).unwrap();let cancel=AtomicBool::new(false);
        let doc=workspace.load("a.txt",&cancel,&mut |_|{}).unwrap();
        if !final_checkpoint{fs::write(root.join("a.txt"),"foreign").unwrap();}
        let mut changed=false;
        let result=workspace.save("a.txt",&doc.revision,"local",&cancel,&mut |p|{if final_checkpoint&&p.stage==Stage::Publishing&&!changed{fs::write(root.join("a.txt"),"foreign").unwrap();changed=true;}});
        assert_eq!(result.unwrap_err().kind,ErrorKind::Conflict);assert_eq!(fs::read_to_string(root.join("a.txt")).unwrap(),"foreign");
    }
}

#[test]
fn source_workspace_cancellation_at_publication_never_publishes() {
    let root=root("cancel");fs::write(root.join("a.txt"),"before").unwrap();let workspace=Workspace::new(&root).unwrap();let cancel=AtomicBool::new(false);let doc=workspace.load("a.txt",&cancel,&mut |_|{}).unwrap();
    let result=workspace.save("a.txt",&doc.revision,"local",&cancel,&mut |p|{if p.stage==Stage::Publishing{cancel.store(true,Ordering::Release);}});
    assert_eq!(result.unwrap_err().kind,ErrorKind::Cancelled);assert_eq!(fs::read_to_string(root.join("a.txt")).unwrap(),"before");
    assert!(!fs::read_dir(journal(&root)).unwrap().any(|p|p.unwrap().path().extension().is_some_and(|e|e=="new")));
}

#[test]
fn source_workspace_committed_save_survives_late_cancellation() {
    let root=root("late");fs::write(root.join("a.txt"),"before").unwrap();let workspace=Workspace::new(&root).unwrap();let cancel=AtomicBool::new(false);let doc=workspace.load("a.txt",&cancel,&mut |_|{}).unwrap();
    let saved=workspace.save("a.txt",&doc.revision,"local",&cancel,&mut |p|{if p.stage==Stage::Complete{cancel.store(true,Ordering::Release);}}).unwrap();assert_eq!(saved.text,"local");assert_eq!(fs::read_to_string(root.join("a.txt")).unwrap(),"local");
}

#[test]
fn source_workspace_partial_publication_retains_readonly_recovery() {
    let root=root("partial");fs::write(root.join("a.txt"),"foreign predecessor").unwrap();let workspace=Workspace::new(&root).unwrap();let cancel=AtomicBool::new(false);let doc=workspace.load("a.txt",&cancel,&mut |_|{}).unwrap();let mut blocked=false;
    let result=workspace.save("a.txt",&doc.revision,"local",&cancel,&mut |p|{if p.stage==Stage::Publishing&&!blocked{
        let intent=fs::read_dir(journal(&root)).unwrap().map(|e|e.unwrap().path()).find(|p|p.extension().is_some_and(|e|e=="intent")).unwrap();fs::create_dir(intent.with_extension("outcome")).unwrap();blocked=true;
    }}).unwrap_err();assert_eq!(result.kind,ErrorKind::Io);assert_eq!(fs::read_to_string(root.join("a.txt")).unwrap(),"local");assert!(workspace.load_recovery(result.recovery_path.as_deref().unwrap(),&cancel,&mut |_|{}).is_err());let observed=workspace.inspect_history(&cancel,&mut |_|{}).unwrap();workspace.reconcile_history(&observed,&cancel,&mut |_|{}).unwrap();let recovered=workspace.load_recovery(result.recovery_path.as_deref().unwrap(),&cancel,&mut |_|{}).unwrap();assert_eq!(recovered.text,"foreign predecessor");
}

#[test]
fn source_workspace_read_limits_binary_and_foreign_revision_refuse() {
    let root=root("limits");fs::write(root.join("a.txt"),"before").unwrap();fs::write(root.join("binary"),[0xff,0xfe]).unwrap();let large=File::create(root.join("large")).unwrap();large.set_len(MAXIMUM_FILE_BYTES as u64+1).unwrap();
    let workspace=Workspace::new(&root).unwrap();let cancel=AtomicBool::new(false);assert_eq!(workspace.load("binary",&cancel,&mut |_|{}).unwrap_err().kind,ErrorKind::NotText);assert_eq!(workspace.load("large",&cancel,&mut |_|{}).unwrap_err().kind,ErrorKind::TooLarge);
    let doc=workspace.load("a.txt",&cancel,&mut |_|{}).unwrap();fs::write(root.join("b.txt"),"before").unwrap();assert_eq!(workspace.save("b.txt",&doc.revision,"local",&cancel,&mut |_|{}).unwrap_err().kind,ErrorKind::Conflict);
}

#[test]
fn source_workspace_browser_is_ordered_and_cancellable() {
    let root=root("browser");fs::create_dir(root.join("folder")).unwrap();fs::write(root.join("z.txt"),"z").unwrap();fs::write(root.join("a.txt"),"a").unwrap();let workspace=Workspace::new(&root).unwrap();let cancel=AtomicBool::new(false);
    let rows=workspace.list("",&cancel,&mut |_|{}).unwrap();assert_eq!(rows.iter().map(|e|e.name.as_str()).collect::<Vec<_>>(),["folder","a.txt","z.txt"]);assert_eq!(workspace.list("",&cancel,&mut |_|{}).unwrap(),rows);
    let result=workspace.list("",&cancel,&mut |_|cancel.store(true,Ordering::Release));assert_eq!(result.unwrap_err().kind,ErrorKind::Cancelled);
}

#[cfg(unix)]
#[test]
fn source_workspace_never_follows_source_or_store_links() {
    use std::os::unix::fs::symlink;
    let outside=root("outside");let root=root("links");fs::write(outside.join("foreign"),"untouched").unwrap();symlink(outside.join("foreign"),root.join("link")).unwrap();symlink(&outside,root.join(STATE)).unwrap();fs::write(root.join("a.txt"),"before").unwrap();let workspace=Workspace::new(&root).unwrap();let cancel=AtomicBool::new(false);
    assert_eq!(workspace.load("link",&cancel,&mut |_|{}).unwrap_err().kind,ErrorKind::Boundary);let doc=workspace.load("a.txt",&cancel,&mut |_|{}).unwrap();assert_eq!(workspace.save("a.txt",&doc.revision,"local",&cancel,&mut |_|{}).unwrap_err().kind,ErrorKind::Boundary);assert_eq!(fs::read_to_string(outside.join("foreign")).unwrap(),"untouched");
}

#[cfg(unix)]
#[test]
fn source_workspace_ancestry_replacement_cannot_redirect_a_save() {
    use std::os::unix::fs::symlink;
    let outside=root("foreign");fs::write(outside.join("a.txt"),"foreign").unwrap();let root=root("ancestry");fs::create_dir(root.join("folder")).unwrap();fs::write(root.join("folder/a.txt"),"before").unwrap();let workspace=Workspace::new(&root).unwrap();let cancel=AtomicBool::new(false);let doc=workspace.load("folder/a.txt",&cancel,&mut |_|{}).unwrap();let mut replaced=false;
    let result=workspace.save("folder/a.txt",&doc.revision,"local",&cancel,&mut |p|{if p.stage==Stage::Publishing&&!replaced{fs::rename(root.join("folder"),root.join("moved")).unwrap();symlink(&outside,root.join("folder")).unwrap();replaced=true;}});
    assert!(result.is_err());assert_eq!(fs::read_to_string(outside.join("a.txt")).unwrap(),"foreign");assert_eq!(fs::read_to_string(root.join("moved/a.txt")).unwrap(),"before");
}

#[test]
fn anchored_byte_observation_verifies_extent_revision_and_cancellation() {
    let root = root("observation");
    let source = root.join("bytes.txt");
    let initial = b"binary\x00\xff\r\n";
    fs::write(&source, initial).unwrap();
    let workspace = Workspace::new(&root).unwrap();
    let mut observed = Vec::new();
    workspace.observe_bytes("bytes.txt", 1024, &|| false, &mut |chunk| observed.extend_from_slice(chunk)).unwrap();
    assert_eq!(observed, initial);
    assert_eq!(workspace.observe_bytes("bytes.txt", 1, &|| false, &mut |_| {}).unwrap_err().kind, ErrorKind::TooLarge);
    assert_eq!(workspace.observe_bytes("bytes.txt", 1024, &|| true, &mut |_| {}).unwrap_err().kind, ErrorKind::Cancelled);
    assert_eq!(workspace.observe_bytes("../outside", 1024, &|| false, &mut |_| {}).unwrap_err().kind, ErrorKind::InvalidPath);
    let failure = workspace.observe_bytes("bytes.txt", 1024, &|| false, &mut |_| fs::write(&source, b"short").unwrap()).unwrap_err();
    assert_eq!(failure.kind, ErrorKind::Conflict);
    fs::remove_dir_all(&root).unwrap();
}

#[cfg(unix)]
#[test]
fn anchored_file_observation_refuses_chmod_during_the_byte_visit() {
    use std::os::unix::fs::PermissionsExt;
    let root = root("observation-mode");
    let source = root.join("tool");
    fs::write(&source, b"unchanged").unwrap();
    fs::set_permissions(&source, fs::Permissions::from_mode(0o644)).unwrap();
    let workspace = Workspace::new(&root).unwrap();
    let failure = workspace.observe_file_bytes("tool", 1024, &|| false, &mut |_| {
        fs::set_permissions(&source, fs::Permissions::from_mode(0o645)).unwrap();
    }).unwrap_err();
    assert_eq!(failure.kind, ErrorKind::Conflict);
    let facts = workspace.observe_file_bytes("tool", 1024, &|| false, &mut |_| {}).unwrap();
    assert_eq!(facts.native_mode() & 0o111, 1);
    fs::remove_dir_all(&root).unwrap();
}

#[cfg(unix)]
#[test]
fn nested_reads_stay_anchored_and_refuse_link_components() {
    use std::os::unix::fs::symlink;
    let case: Value = serde_json::from_str(include_str!("physical-read.json")).unwrap();
    let root = root("anchored");
    for name in case["directories"].as_array().unwrap() { fs::create_dir(root.join(name.as_str().unwrap())).unwrap(); }
    let path = case["file"].as_str().unwrap();
    let contents = case["contents"].as_str().unwrap();
    fs::write(root.join(path), contents).unwrap();
    for (link, target) in case["aliases"].as_object().unwrap() { symlink(target.as_str().unwrap(),root.join(link)).unwrap(); }
    let workspace = Workspace::new(&root).unwrap();
    let mut bytes = Vec::new();
    workspace.observe_bytes(path, 1024, &|| false, &mut |chunk| bytes.extend_from_slice(chunk)).unwrap();
    assert_eq!(bytes, contents.as_bytes());
    for name in case["refused"].as_array().unwrap() {
        let mut read = false;
        assert!(workspace.observe_bytes(name.as_str().unwrap(),1024,&|| false,&mut |_| read=true).is_err());
        assert!(workspace.observe_owned_file_bytes(name.as_str().unwrap(),1024,None,&|| false,&mut |_| read=true).is_err());
        assert!(!read);
        assert!(workspace.observe_optional_file_facts(name.as_str().unwrap(),1024,&|| false).is_err());
    }
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn optional_file_facts_separate_absent_entries_from_refused_ones() {
    let case: Value = serde_json::from_str(include_str!("physical-read.json")).unwrap();
    let root = root("optional-facts");
    for name in case["directories"].as_array().unwrap() { fs::create_dir(root.join(name.as_str().unwrap())).unwrap(); }
    let contents = case["contents"].as_str().unwrap();
    fs::write(root.join(case["file"].as_str().unwrap()), contents).unwrap();
    let workspace = Workspace::new(&root).unwrap();
    for row in case["optionalFacts"].as_array().unwrap() {
        let path = row["path"].as_str().unwrap();
        let maximum = row["maximum"].as_u64().unwrap();
        let outcome = match workspace.observe_optional_file_facts(path, maximum, &|| false) {
            Ok(Some(facts)) => { assert_eq!(facts.byte_length(), contents.len() as u64); "present".into() }
            Ok(None) => "missing".into(),
            Err(error) => format!("{:?}", error.kind),
        };
        assert_eq!(outcome, row["expected"].as_str().unwrap(), "{row}");
        assert_eq!(workspace.observe_optional_file_facts(path, maximum, &|| true).unwrap_err().kind, ErrorKind::Cancelled);
    }
    drop(workspace);
    fs::remove_dir_all(root).unwrap();
}

#[cfg(any(windows,unix))]
#[test]
fn owned_optional_read_checks_original_entry_before_delivery_and_at_settlement() {
    let contract:Value=serde_json::from_str(include_str!("physical-read.json")).unwrap();
    let contents=contract["contents"].as_str().unwrap();
    for row in contract["owned"].as_array().unwrap(){
        let root=root("owned-read");
        let path=root.join("source");
        let change=row["change"].as_str().unwrap();
        if change!="missing"{fs::write(&path,contents).unwrap();}
        if change=="alias"{fs::hard_link(&path,root.join("alias")).unwrap();}
        let workspace=Workspace::new(&root).unwrap();
        let device=workspace.root_identity().unwrap().0;
        let device=if change=="wrongDevice"{device^1}else{device};
        let cancelled=std::cell::Cell::new(change=="cancel");
        let mut bytes=Vec::new();
        let result=workspace.observe_owned_file_bytes("source",row["maximum"].as_u64().unwrap(),Some(device),
            &||cancelled.get(),&mut |chunk|{
                bytes.extend_from_slice(chunk);
                match change {
                    "append"=>fs::write(&path,format!("{contents}!")).unwrap(),
                    "replace"=>{
                        let moved=fs::rename(&path,root.join("previous"));
                        #[cfg(unix)]
                        {
                            moved.unwrap();
                            fs::write(&path,contents).unwrap();
                        }
                        #[cfg(windows)]
                        assert!(matches!(moved.unwrap_err().raw_os_error(),Some(5|32)));
                    }
                    "cancelAfter"=>cancelled.set(true),
                    _=>{},
                }
            });
        let outcome=match result{
            Ok(Some(facts))=>{
                assert_eq!(facts.physical_identity().0,device);
                assert_eq!(facts.byte_length(),contents.len() as u64);
                "present".into()
            }
            Ok(None)=>"missing".into(),
            Err(error)=>format!("{:?}",error.kind),
        };
        let expected=if cfg!(windows) {row["expectedOnWindows"].as_str()} else {None};
        assert_eq!(outcome,expected.unwrap_or_else(||row["expected"].as_str().unwrap()),"{row}");
        assert_eq!(!bytes.is_empty(),row["offered"].as_bool().unwrap(),"{row}");
        if outcome=="present"{assert_eq!(bytes,contents.as_bytes());}
        if outcome=="Conflict"{assert!(bytes.starts_with(contents.as_bytes()));}
        drop(workspace);
        fs::remove_dir_all(root).unwrap();
    }
}

#[cfg(any(windows,unix))]
#[test]
fn owned_retirement_compares_the_original_before_removing_the_leaf() {
    let rows: Vec<Value> = serde_json::from_str(include_str!("../🧫️fixtures/owned-retirement.json")).unwrap();
    for row in rows {
        let root = root("retirement");
        let name = "publication";
        let path = root.join(name);
        let case = row["case"].as_str().unwrap();
        if case == "directory" { fs::create_dir(&path).unwrap(); }
        else { fs::write(&path, b"publication").unwrap(); }
        if case == "linked" { fs::hard_link(&path, root.join("alias")).unwrap(); }
        let workspace = Workspace::new(&root).unwrap();
        let original = workspace.entry_facts(name, &|| false).unwrap().unwrap();
        if case == "replaced" {
            fs::rename(&path, root.join("previous")).unwrap();
            fs::write(&path, b"publication").unwrap();
        }
        let removed = row["removed"].as_bool().unwrap();
        assert_eq!(workspace.retire_owned_file(name, &original).is_ok(), removed, "{case}");
        assert_eq!(path.exists(), !removed, "{case}");
        drop(workspace);
        fs::remove_dir_all(root).unwrap();
    }
}

#[cfg(unix)]
#[test]
fn copy_private_stage_never_publishes_or_removes_a_replaced_leaf() {
    let source = root("source");
    let target = root("target");
    fs::write(source.join("item"), b"original").unwrap();
    fs::write(target.join("item"), b"previous").unwrap();
    let from = Workspace::new(&source).unwrap();
    let to = Workspace::new(&target).unwrap();
    let substituted = std::cell::RefCell::new(None);
    let watch = || {
        if substituted.borrow().is_none() {
            if let Some(stage) = fs::read_dir(&target).unwrap().flatten()
                .find(|item| item.file_name().to_string_lossy().starts_with(".copy-")) {
                let name = stage.path();
                fs::rename(&name,target.join("held")).unwrap();
                fs::write(&name,b"concurrent").unwrap();
                substituted.replace(Some(name));
            }
        }
        false
    };
    assert!(from.copy_regular_to(&to,"item",&watch).is_err());
    assert_eq!(fs::read(target.join("item")).unwrap(),b"previous");
    assert_eq!(fs::read(substituted.into_inner().unwrap()).unwrap(),b"concurrent");
    fs::remove_dir_all(source).unwrap();
    fs::remove_dir_all(target).unwrap();
}


#[cfg(unix)]
#[test]
fn copy_and_hash_refuse_same_size_edits_while_the_private_file_is_held() {
    for mutate_source in [true,false] {
        let source=root("source");
        let target=root("target");
        let input=source.join("item");
        let output=target.join("item");
        fs::write(&input,vec![b'a';131072]).unwrap();
        fs::write(&output,b"previous").unwrap();
        let from=Workspace::new(&source).unwrap();
        let to=Workspace::new(&target).unwrap();
        let changed=std::cell::Cell::new(false);
        let watch=|| {
            if !changed.get() {
                if let Some(stage)=fs::read_dir(&target).unwrap().flatten()
                    .find(|item| item.file_name().to_string_lossy().starts_with(".copy-") &&
                        item.metadata().is_ok_and(|facts|facts.len()==131072)) {
                    let path=if mutate_source {input.clone()} else {stage.path()};
                    let modified=fs::metadata(&path).unwrap().modified().unwrap();
                    fs::write(&path,vec![b'b';131072]).unwrap();
                    fs::File::options().write(true).open(&path).unwrap().set_modified(modified).unwrap();
                    changed.set(true);
                }
            }
            false
        };
        let rejected=from.copy_regular_to(&to,"item",&watch).unwrap_err();
        assert_eq!(rejected.kind,ErrorKind::Conflict);
        assert!(changed.get());
        assert_eq!(fs::read(&output).unwrap(),b"previous");
        assert_eq!(fs::read_dir(&target).unwrap().count(),1);
        let (_,digest)=from.copy_regular_to(&to,"item",&||false).unwrap().unwrap();
        let bytes=fs::read(&output).unwrap();
        assert_eq!(bytes,fs::read(&input).unwrap());
        assert_eq!(digest,semio_framework_hash::sha256_hex(&bytes));
        fs::remove_dir_all(&source).unwrap();
        fs::remove_dir_all(&target).unwrap();
    }
}

#[test]
fn opened_record_length_matches_the_held_file_after_reading() {
    let cases: Value = serde_json::from_str(include_str!("physical-read.json")).unwrap();
    let root = root("record");
    let workspace = Workspace::new(&root).unwrap();
    for row in cases["openedRecordLengths"].as_array().unwrap() {
        let initial = row["initial"].as_u64().unwrap() as usize;
        let append = row["append"].as_u64().unwrap() as usize;
        let path = root.join("record");
        fs::write(&path, vec![0; initial]).unwrap();
        let checks = std::cell::Cell::new(0);
        let actual = workspace.read_opened_record("record", initial, &|| {
            checks.set(checks.get() + 1);
            if checks.get() == 3 && append > 0 {
                OpenOptions::new().append(true).open(&path).unwrap().write_all(&vec![0; append]).unwrap();
            }
            false
        });
        match row["expected"].as_str().unwrap() {
            "Conflict" => assert_eq!(actual.unwrap_err().kind, ErrorKind::Conflict),
            "present" => assert_eq!(actual.unwrap().unwrap().len(), initial),
            other => panic!("unknown outcome {other}"),
        }
    }
    drop(workspace);
    fs::remove_dir_all(root).unwrap();
}

#[cfg(any(unix,windows))]
#[test]
fn scoped_inventory_reads_exact_physical_mutations() {
    let contract:Value=serde_json::from_str(include_str!("../🧫️fixtures/scoped-inventory.json")).unwrap();
    let root=root("inventory"); let name=contract["scope"].as_str().unwrap();
    for row in contract["before"].as_array().unwrap() {
        let path=root.join(row["path"].as_str().unwrap());
        if row["directory"].as_bool().unwrap(){fs::create_dir_all(path).unwrap();}
        else{fs::write(path,"source").unwrap();}
    }
    let repo=Workspace::new(&root).unwrap();
    let scope=repo.open_inventory_scope(name,&||false).unwrap();
    let projection=|rows:Vec<super::ScopedInventoryEntry>|serde_json::Value::Array(rows.into_iter().map(|row|
        serde_json::json!({"path":row.path,"directory":row.directory})).collect());
    let mut progress=Vec::new();
    assert_eq!(projection(scope.read_paths(32,&||false,&mut |event|progress.push(event)).unwrap()),contract["before"]);
    assert_eq!(progress.first().unwrap().stage,Stage::Listing);
    assert_eq!(progress.last().unwrap().stage,Stage::Complete);
    assert_eq!(scope.read_paths(2,&||false,&mut |_|{}).unwrap_err().kind,ErrorKind::TooManyEntries);
    assert_eq!(scope.read_paths(32,&||true,&mut |_|{}).unwrap_err().kind,ErrorKind::Cancelled);
    let interrupted = AtomicBool::new(false);
    let cancelled = scope.read_paths(32, &|| interrupted.load(Ordering::Acquire), &mut |event| {
        if event.completed == 1 {
            interrupted.store(true, Ordering::Release);
        }
    });
    assert_eq!(cancelled.unwrap_err().kind, ErrorKind::Cancelled);
    for row in contract["renames"].as_array().unwrap(){
        fs::rename(root.join(row["from"].as_str().unwrap()),root.join(row["to"].as_str().unwrap())).unwrap();
    }
    assert_eq!(projection(scope.read_paths(32,&||false,&mut |_|{}).unwrap()),contract["after"]);
    for key in contract["unavailable"].as_array().unwrap(){
        assert!(repo.open_inventory_scope(key.as_str().unwrap(),&||false).is_err(),"{key}");
    }
    drop(scope);drop(repo);fs::remove_dir_all(root).unwrap();
}

#[cfg(unix)]
#[test]
fn scoped_inventory_rejects_a_replacement_during_the_read_and_symlinks() {
    let root=root("inventory-swap");fs::create_dir(root.join("src")).unwrap();
    fs::create_dir(root.join("outside")).unwrap();fs::write(root.join("src/a.rs"),"original").unwrap();
    fs::write(root.join("outside/foreign.rs"),"foreign").unwrap();
    let repo=Workspace::new(&root).unwrap();
    let scope=repo.open_inventory_scope("src",&||false).unwrap();
    let mut changed=false;
    let result=scope.read_paths(32,&||false,&mut |event|{
        if event.completed==1&&!changed{
            fs::rename(root.join("src"),root.join("removed")).unwrap();
            std::os::unix::fs::symlink(root.join("outside"),root.join("src")).unwrap();
            changed=true;
        }
    });
    assert!(changed);
    assert_eq!(result.unwrap_err().kind,ErrorKind::Conflict);
    assert!(repo.open_inventory_scope("src",&||false).is_err());
    assert_eq!(scope.verify_named_scope(&||false).unwrap_err().kind,ErrorKind::Conflict);
    let old=repo.open_inventory_scope("removed",&||false).unwrap();
    std::os::unix::fs::symlink(root.join("outside"),root.join("removed/link")).unwrap();
    assert!(old.read_paths(32,&||false,&mut |_|{}).is_err());
    drop(old);drop(scope);drop(repo);fs::remove_dir_all(root).unwrap();
}
