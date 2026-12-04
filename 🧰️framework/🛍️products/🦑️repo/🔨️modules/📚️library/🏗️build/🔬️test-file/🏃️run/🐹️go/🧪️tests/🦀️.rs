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
