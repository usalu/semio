//! 🧪️ Replays the neutral disk admission vectors against the native reader and wait.

use super::*;
use semio_framework_repo_preflight::disk_admission::wait;
use std::cell::{Cell, RefCell};

fn fixture() -> Value {
    serde_json::from_str(include_str!("admission.json")).unwrap()
}

#[test]
fn disk_admission_freshness_and_selection() {
    let source = fixture();
    for row in source["freshness"].as_array().unwrap() {
        let publication = &row["state"];
        let result = if publication.is_null() { Ok(None) } else { freshness(publication.clone(), row["now"].as_u64().unwrap()) };
        assert_eq!(result.as_ref().is_ok_and(Option::is_some), row["fresh"].as_bool().unwrap(), "{}", row["name"]);
        if row["name"] == "invalid" { assert!(result.is_err()); }
    }
    for row in source["selection"].as_array().unwrap() {
        assert_eq!(needs_controller(OsStr::new(row["program"].as_str().unwrap()), row["hasStore"].as_bool().unwrap()), row["result"] == "wait");
    }
}

#[test]
fn disk_admission_wait_laws() {
    let source = fixture();
    for case in source["wait"].as_array().unwrap() {
        let step = Cell::new(0);
        let mode = case["mode"].as_str().unwrap_or_default();
        let notices = RefCell::new(Vec::new());
        let check_notices = &mut |notice: Notice| {
            let code = match &notice {
                Notice::Waiting { progress, .. } => match progress {
                    Progress::Pending => "pending",
                    Progress::Observing => "observing",
                    Progress::Cooling => "cooling",
                    Progress::Starting => "starting",
                    Progress::Running(_) => "running",
                },
                Notice::Done(_) => "done",
                Notice::Timeout(_) => "timeout",
            };
            assert!(!notice_line(&notice,"en").contains('{'));
            assert!(!notice_line(&notice,"de").contains('{'));
            assert_ne!(notice_line(&notice,"en"), notice_line(&notice,"de"));
            notices.borrow_mut().push(code);
        };
        let observed = wait(wait_rules(),&mut || {
            let index = step.get();
            let volume = |name: &str, free| Volume { name: name.into(), free, minimum: 100 };
            case["host"][index].as_u64().map_or(Observation::Unmeasurable, |free| Observation::Measured {
                host: volume("host", free),
            })
        }, &|| {
            if mode == "gone-after-start" && step.get() > 0 { return Ok(None); }
            let mut row = source["state"].clone();
            match mode {
                "observe" => row["mode"] = json!("observe"),
                "disabled" => row["enabled"] = json!(false),
                "cooling" | "running" => row["gc"]["state"] = json!(mode),
                _ => {}
            }
            Ok(Some(progress(&row)))
        }, &|| mode == "aborted-after-start" && step.get() > 0, check_notices,
            &|| if mode == "deadline-after-start" && step.get() > 0 { u64::MAX } else { step.get() as u64 * 1000 },
            &mut |_| step.set(step.get()+1));
        let code = match observed {
            Outcome::Clear => "clear",
            Outcome::Waited => "waited",
            Outcome::NoController => "no-controller",
            Outcome::GaveUp => "gave-up",
            Outcome::Cancelled => "cancelled",
            Outcome::Retained => "retained",
        };
        assert_eq!(json!(code), case["expected"], "{}", case["name"]);
        assert_eq!(json!(notices.into_inner()), case["notices"], "{}", case["name"]);
    }
}

#[test]
fn one_disk_publication_read_enforces_the_cargo_admission_contract() {
    use std::io::Write;
    let rows: Value = serde_json::from_str(include_str!("cargo-publication.json")).unwrap();
    let artifacts = std::env::var_os("SEMIO_TEST_ARTIFACT_DIR").map(PathBuf::from).unwrap_or_else(std::env::temp_dir);
    let directory = artifacts.join(format!("disk-once-{}", std::process::id()));
    fs::create_dir(&directory).unwrap();
    let result = std::panic::catch_unwind(|| {
        let path = directory.join("disk-watermark.json");
        let mut published = fixture()["state"].clone();
        published["volume"] = json!({"partition":"/","totalBytes":1000,"freeBytes":25});
        published["thresholds"] = json!({"softBytes":35,"hardBytes":30,"targetBytes":50});
        for row in rows.as_array().unwrap() {
            let _ = fs::remove_file(&path);
            let mode = row["mode"].as_str().unwrap();
            let mut sample = published.clone();
            if mode == "extra-member" { sample["unexpected"] = json!(1); }
            if mode != "missing" {
                let mut file = fs::File::create(&path).unwrap();
                serde_json::to_writer(&mut file, &sample).unwrap();
                if mode == "oversized" {
                    let chunk = [b' '; 65536];
                    for _ in 0..=read_limit()/chunk.len() { file.write_all(&chunk).unwrap(); }
                }
            }
            assert_eq!(state_once(&directory, row["now"].as_u64().unwrap()).is_some(),
                       row["accepted"].as_bool().unwrap(), "{}",row["name"]);
        }
    });
    fs::remove_dir_all(&directory).unwrap();
    if let Err(payload) = result { std::panic::resume_unwind(payload); }
}

#[test]
fn disk_admission_physical_publication() {
    let artifacts = std::env::var_os("SEMIO_TEST_ARTIFACT_DIR").map(PathBuf::from).unwrap_or_else(std::env::temp_dir);
    let directory = artifacts.join(format!("disk-state-{}", std::process::id()));
    fs::create_dir(&directory).unwrap();
    let result = std::panic::catch_unwind(|| {
        let path = directory.join("disk-watermark.json");
        assert!(read_state(&directory, 40000).unwrap().is_none());
        let published = fixture()["state"].to_string();
        fs::write(&path, &published).unwrap();
        assert_eq!(read_state(&directory, 40000).unwrap().unwrap()["atMs"], 40000);
        assert!(read_state(&directory, 70001).unwrap().is_none());
        fs::write(&path, b"incomplete JSON").unwrap();
        assert!(read_state(&directory, 40000).is_err());
        let large = fs::File::create(&path).unwrap();
        large.set_len(read_limit() as u64 + 1).unwrap();
        assert!(read_state(&directory, 40000).is_err());
        #[cfg(unix)]
        {
            drop(large);
            fs::remove_file(&path).unwrap();
            let target = directory.join("original.json");
            fs::write(&target, published).unwrap();
            std::os::unix::fs::symlink(&target, &path).unwrap();
            assert!(read_state(&directory, 40000).is_err());
            fs::remove_file(&target).unwrap();
            assert!(read_state(&directory, 40000).is_err());
        }
    });
    fs::remove_dir_all(&directory).unwrap();
    if let Err(failure) = result { std::panic::resume_unwind(failure); }
}

#[test]
fn disk_admission_physical_marks() {
    for case in fixture()["marks"].as_array().unwrap(){
        let actual=physical::hard_mark(case["platform"].as_str().unwrap(),case["total"].as_u64().unwrap(),
            case.get("override"));
        assert_eq!(json!(actual),case["expected"],"{case}");
    }
}

#[test]
fn disk_admission_keeps_both_host_and_directory_free_space_limits() {
    let rows: Vec<Value> = serde_json::from_str(include_str!("🔣️binding-volume.json")).unwrap();
    for row in rows {
        let volumes = row["volumes"].as_array().unwrap().iter().map(|volume| Volume {
            name: volume["name"].as_str().unwrap().into(),
            free: volume["free"].as_u64().unwrap(),
            minimum: volume["minimum"].as_u64().unwrap(),
        });
        let actual = physical::limiting_volume(volumes).map(|volume| volume.name);
        assert_eq!(json!(actual), row["binding"]);
    }
}

#[cfg(unix)]
#[test]
fn disk_admission_physical_scope() {
    let source=std::env::var_os("SEMIO_WORKSPACE_ROOT").map(PathBuf::from).or_else(||std::path::Path::new(env!("CARGO_MANIFEST_DIR")).ancestors().find(|root|root.join(".🧬semio").is_dir()).map(std::path::Path::to_path_buf)).expect("selected source");
    let artifacts=std::env::var_os("SEMIO_TEST_ARTIFACT_DIR").map_or_else(std::env::temp_dir,PathBuf::from);
    let directory=artifacts.join(format!("disk-scope-{}",std::process::id()));
    fs::create_dir(&directory).unwrap();
    let result=std::panic::catch_unwind(||{
        let cas=directory.join("cas");
        fs::create_dir(&cas).unwrap();
        let scope=physical::Scope::from_source(&source,&directory,cas,&|_|None).expect("authorized scope");
        assert!(matches!(scope.observe(&||false,&mut |_|{}),Observation::Measured {..}));
        let budget=directory.join(".🧬semio/🦑️repo/⚡️cache");
        fs::create_dir_all(&budget).unwrap();
        fs::write(budget.join("🎚️machine-budget.json"), r#"{"diskWatermarks":{"hard":{"bytes":1048576}}}"#).unwrap();
        let Observation::Measured{host}=scope.observe(&||false,&mut |_|{}) else {panic!("host probe")};
        assert_eq!(host.minimum,1048576);
        assert!(host.free>0&&!host.name.is_empty());
        let target=budget.join("🎚️machine-budget.json");
        fs::rename(&target,budget.join("other.json")).unwrap();
        std::os::unix::fs::symlink(budget.join("other.json"),target).unwrap();
        assert!(matches!(scope.observe(&||false,&mut |_|{}),Observation::Retained));
    });
    fs::remove_dir_all(&directory).unwrap();
    if let Err(failure)=result{std::panic::resume_unwind(failure);}
}

#[cfg(target_os="macos")]
#[test]
#[ignore="uses the ticket-owned private mounted APFS fixture"]
fn disk_admission_physical_image() {
    let source=PathBuf::from(std::env::var_os("SEMIO_WORKSPACE_ROOT").unwrap());
    let workspace=PathBuf::from(std::env::var_os("SEMIO_DISK_TEST_MOUNTED").unwrap());
    let cas=workspace.join("cas");
    let budget=workspace.join(".🧬semio/🦑️repo/⚡️cache");
    fs::create_dir(&cas).unwrap();
    fs::create_dir_all(&budget).unwrap();
    fs::write(budget.join("🎚️machine-budget.json"),r#"{"diskWatermarks":{"hard":{"bytes":1},"images":{"hard":{"bytes":16777216}}}}"#).unwrap();
    let capacity=workspace.join("capacity");
    let warden=host_capacity::warden_directory(&capacity);
    fs::create_dir_all(&warden).unwrap();
    let mut row=fixture()["state"].clone();
    row["atMs"]=json!(session_store::now());
    row["mode"]=json!("observe");
    fs::write(warden.join("disk-watermark.json"),row.to_string()).unwrap();
    let Selection::Wait(admission)=select(&source,&capacity,OsStr::new("python"),true,session_store::now()) else {panic!("fresh authorized wait")};
    let scope=physical::Scope::from_source(&source,&workspace,cas,&|_|None).expect("authorized physical scope");
    let data=workspace.join(".cache/b/r/m/fill");
    let notices=RefCell::new(Vec::new());
    let result=admission.wait(&mut ||scope.observe(&||false,&mut |_|{}),&||false,&mut |event|{
        let line=notice_line(&event,"de");
        match event {
            Notice::Waiting{volume,progress:Progress::Observing,..}=>{
                assert_eq!(volume.name,"image rust");
                assert!(volume.free<volume.minimum);
                fs::remove_file(&data).unwrap();
                notices.borrow_mut().push("waiting");
            }
            Notice::Done(_)=>notices.borrow_mut().push("done"),
            _=>panic!("{line}"),
        }
        println!("{line}");
    });
    assert_eq!(result,Outcome::Waited);
    assert_eq!(notices.into_inner(),["waiting","done"]);
}

#[test]
fn disk_admission_routes_fresh_publication_through_live_contract() {
    let artifacts = std::env::var_os("SEMIO_TEST_ARTIFACT_DIR").map(PathBuf::from).unwrap_or_else(std::env::temp_dir);
    let directory = artifacts.join(format!("disk-contract-{}", std::process::id()));
    let capacity = directory.join("capacity");
    let empty_source = directory.join("empty");
    let source = Path::new(env!("CARGO_MANIFEST_DIR")).ancestors()
        .find(|root| root.join(ROOT).is_dir()).expect("original disk policy checkout");
    let warden = host_capacity::warden_directory(&capacity);
    fs::create_dir_all(&warden).unwrap();
    fs::create_dir(&empty_source).unwrap();
    let result = std::panic::catch_unwind(|| {
        let cases = fixture();
        let publication = warden.join(POLICY["state"]["file"].as_str().unwrap());
        for case in cases["contractSelection"].as_array().unwrap() {
            let source = match case["contract"].as_str().unwrap() {
                "matching" => source,
                "absent" => &empty_source,
                "tuned" => continue,
                other => panic!("unexpected fixture contract {other}"),
            };
            let _ = fs::remove_file(&publication);
            let now = match case["publication"].as_str().unwrap() {
                "fresh" | "stale" => {
                    fs::write(&publication, cases["state"].to_string()).unwrap();
                    if case["publication"] == "fresh" { 40_000 } else { 70_001 }
                }
                "malformed" => {
                    fs::write(&publication, b"{}").unwrap();
                    40_000
                }
                "absent" => 40_000,
                other => panic!("unexpected fixture publication {other}"),
            };
            let actual = match select(source, &capacity, OsStr::new(case["program"].as_str().unwrap()), case["hasStore"].as_bool().unwrap(), now) {
                Selection::Proceed => "proceed",
                Selection::Retained => "retained",
                Selection::Wait(_) => "wait",
            };
            assert_eq!(json!(actual), case["expect"], "{}", case["id"]);
        }
    });
    fs::remove_dir_all(&directory).unwrap();
    if let Err(failure) = result { std::panic::resume_unwind(failure); }
}

#[test]
fn disk_contract_ignores_prose_and_refuses_shape_edits() {
    let (policy, schema) = ((*POLICY).clone(), (*SCHEMA).clone());
    assert!(contract_holds(&policy, &schema));
    let mut prose = schema.clone();
    prose["title"] = Value::from("reworded");
    prose["$comment"] = Value::from("reworded");
    prose["$defs"]["Messages"]["const"]["id"] = Value::from("reworded");
    assert_ne!(prose, schema);
    assert!(contract_holds(&policy, &prose));
    let mut shape = schema.clone();
    shape["$defs"]["State"]["required"].as_array_mut().unwrap().pop();
    assert!(!contract_holds(&policy, &shape));
    let mut tuned = policy.clone();
    tuned["alignBytes"] = Value::from(1);
    assert!(!contract_holds(&tuned, &schema));
}

#[test]
fn cargo_host_room_measures_every_required_root() {
    use semio_framework_repo_cas_status::DiskAdmissionPartition;

    let cases: Value = serde_json::from_str(include_str!("cargo-host-room.json")).unwrap();
    let roots = ["cas", "workspace", "machine"].map(Path::new);
    let gib = 1 << 30;
    for case in cases.as_array().unwrap() {
        let volume = physical::host_room(roots, "linux", &Value::Null, |path| {
            let at = roots.iter().position(|root| *root == path).unwrap();
            let facts = &case["volumes"][at];
            Ok(facts.as_array().map(|facts| DiskAdmissionPartition {
                mount: path.display().to_string(),
                total_bytes: facts[0].as_u64().unwrap() * gib,
                free_bytes: facts[1].as_u64().unwrap() * gib,
            }))
        });
        assert_eq!(json!(volume.as_ref().map(|volume| volume.name.as_str())), case["selected"], "{}", case["name"]);
        if let Some(volume) = volume {
            let at = roots.iter().position(|root| *root == Path::new(&volume.name)).unwrap();
            assert_eq!(volume.free, case["volumes"][at][1].as_u64().unwrap() * gib);
            assert_eq!(volume.minimum, case["volumes"][at][2].as_u64().unwrap() * gib);
        }
    }
}
