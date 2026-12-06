//! 🧪️ Exercises successful worker selection and refusals from the closed fixture.

use super::{prepare,DOMAIN,POLICY_SOURCE};
use serde_json::{json,Value};
use std::{fs,path::PathBuf,time::{SystemTime,UNIX_EPOCH}};

#[test]
fn original_go_module_and_command_are_exact() {
    let fixture:Value=serde_json::from_str(include_str!("🔣️.json")).unwrap();
    let base=PathBuf::from(std::env::var_os("SEMIO_TEST_ARTIFACT_DIR").expect("test artifact directory"));
    let root=base.canonicalize().unwrap().join(format!("g-{}",SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos()));
    let write=|name:&str,text:&str|{
        let path=root.join(name);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path,text).unwrap();
    };
    write(&format!("{DOMAIN}/🔣️.json"),POLICY_SOURCE);
    for (name,text) in fixture["files"].as_object().unwrap() { write(name,text.as_str().unwrap()); }
    let results=fixture["cases"].as_array().unwrap().iter().map(|row|{
        let request=json!({"version":1,"file":row["file"],"selection":{
            "directory":row["directory"],"manifest":row["manifest"],"program":"go","arguments":["test",row["argument"]]
        }}).to_string();
        (row,prepare(&root,&request,&||false),prepare(&root,&request,&||true).is_none())
    }).collect::<Vec<_>>();
    fs::remove_dir_all(&root).unwrap();
    for (row,command,cancelled) in results {
        assert!(cancelled);
        assert_eq!(command.is_some(),row["valid"].as_bool().unwrap(),"{row}");
        if let Some(command)=command {
            assert_eq!(command.directory,root.join(row["directory"].as_str().unwrap()));
            assert_eq!(command.arguments,["test",row["argument"].as_str().unwrap()]);
        }
    }
}

#[test]
fn public_go_cohort_selects_exact_physical_package_routes() {
    let source = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let root = source.ancestors().find(|path| path.join("MODULE.bazel").is_file()).unwrap().canonicalize().unwrap();
    let fixture: Value = serde_json::from_str(include_str!("outer-plan.json")).unwrap();
    let base = PathBuf::from(std::env::var_os("SEMIO_TEST_ARTIFACT_DIR").expect("test artifact directory"));
    let trial = base.canonicalize().unwrap().join(format!("g-{}",std::process::id()));
    struct Trial(PathBuf);
    impl Drop for Trial { fn drop(&mut self) { let _ = fs::remove_dir_all(&self.0); } }
    let trial = Trial(trial);
    let prefix = trial.0.strip_prefix(&root).expect("private generated test input inside selected checkout");
    for (name, text) in fixture["materials"].as_object().unwrap() {
        let path = trial.0.join(name);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text.as_str().unwrap()).unwrap();
    }
    for (index,row) in fixture["cases"].as_array().unwrap().iter().enumerate() {
        let mut request = json!({"version":1,"cwd":trial.0.join(row["cwd"].as_str().unwrap()),"files":row["files"],"language":if index%2==0 {"en"} else {"de"}});
        if let Some(extra) = row.get("extra") { request["extra"] = extra.clone(); }
        let request = request.to_string();
        let reply = super::outer_plan(&root,&request,&||false);
        assert!(super::outer_plan(&root,&request,&||true).is_none());
        assert_eq!(reply.is_none(),row["declined"]==true,"{}",row["id"]);
        if let Some(reply) = reply {
            let reply: Value = serde_json::from_str(&reply).unwrap();
            assert_eq!(reply["version"],1);
            let plan = &reply["plan"];
            let used = reply["used"].as_array().unwrap();
            let paths = |value: &Value| prefix.join(value.as_str().unwrap()).to_str().unwrap().replace('\\',"/");
            let expected: Vec<_> = row["routes"].as_array().unwrap().iter().map(|route| {
                json!([paths(&route[0]),paths(&route[1]),route[2]])
            }).collect();
            let actual: Vec<_> = plan["files"].as_array().unwrap().iter().map(|route| {
                json!([route["file"],route["selection"]["directory"],route["selection"]["arguments"][1]])
            }).collect();
            assert_eq!(actual, expected,"{}",row["id"]);
            for route in plan["files"].as_array().unwrap() {
                assert!(used.contains(&route["file"]) && used.contains(&route["selection"]["manifest"]));
            }
            assert!(used.contains(&Value::from(super::SUITE_SCHEMA_PATH)));
        }
    }
}
