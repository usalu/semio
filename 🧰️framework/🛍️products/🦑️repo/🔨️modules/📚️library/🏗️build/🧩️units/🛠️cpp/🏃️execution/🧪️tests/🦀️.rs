//! 🪜️ Checks C++ dependency closure and cache replay through the shared native engine.

use super::{RunMode,RunOptions,run};
use crate::Scratch;
use semio_framework_repo_library_build_unit_planner::{plan,Plan,Source};
use serde_json::{json,Value};
use std::fs;
use std::path::Path;
use std::sync::atomic::{AtomicUsize,Ordering};

#[test]
fn cpp_dag_reads_both_closures_and_restores_binary_hits(){
    let cxx:Value=serde_json::from_str(include_str!("../../../⌨️command/🚏️plan/🧪️tests/🛠️cpp.json")).unwrap();
    let fixture:Value=serde_json::from_str(include_str!("🔁️run.json")).unwrap();
    let scratch=Scratch::new().unwrap();
    for (name,text) in cxx["files"].as_object().unwrap(){
        let file=scratch.0.join(name);
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        fs::write(file,text.as_str().unwrap()).unwrap();
    }
    let planner=plan(cxx["files"].as_object().unwrap().keys().cloned().collect(),Source::Cpp(&fixture["project"]),
        |path|fs::read_to_string(scratch.0.join(path)).map_err(|_|2),4194304,128,&||false).unwrap();
    let plan=Plan::from_document(&planner.graph.to_string(),4194304,&||false).unwrap();
    let mut invalid=planner.graph.clone();
    invalid["units"][1]["dependencies"][0]["unit"]=json!("cpp:missing");
    assert!(matches!(Plan::from_document(&invalid.to_string(),4194304,&||false),Err(75)));
    let calls=AtomicUsize::new(0);
    let compiler=|cwd:&Path,program:&str,arguments:&[String],_version:&str|{
        calls.fetch_add(1,Ordering::Relaxed);
        let output=arguments.iter().position(|word|word=="-o").map_or(1,|index|index+1);
        let source=arguments.last().unwrap();
        let mut bytes=source.as_bytes().to_vec();
        if arguments[0]=="-c"{
            assert_ne!(cwd,scratch.0);
            bytes=fs::read(cwd.join(source)).unwrap();
            bytes.extend(fs::read(cwd.join("src/deep.hpp")).unwrap_or_default());
        }else if program=="c++"{
            bytes.clear();
            for path in &arguments[..output-1]{bytes.extend(fs::read(path).unwrap());}
        }
        fs::write(&arguments[output],bytes).unwrap();
        Ok((true,String::new()))
    };
    let mut previous=Vec::new();
    for row in fixture["cases"].as_array().unwrap(){
        if let Some(path)=row["path"].as_str(){fs::write(scratch.0.join(path),row["contents"].as_str().unwrap()).unwrap();}
        let before=calls.load(Ordering::Relaxed);
        let options=RunOptions{only:vec![fixture["only"].as_str().unwrap()],receipts:Some("receipts"),file:Some("report.json"),json:true,concurrency:2};
        let result=run(&scratch.0,&scratch.0,Vec::new(),options,RunMode::Cpp{plan:&plan,runner:&compiler},"en",&||false,&mut |_|{}).unwrap();
        assert_eq!(fs::read_to_string(scratch.0.join("report.json")).unwrap(),result.text);
        let actual:Value=serde_json::from_str(&result.text).unwrap();
        for field in ["ran","hit","cutoff"]{assert_eq!(actual[field],row[field],"{} {field}",row["name"]);}
        let keys=actual["units"].as_array().unwrap().iter().map(|unit|unit["key"].clone()).collect::<Vec<_>>();
        if row["hit"]==2{assert_eq!(calls.load(Ordering::Relaxed),before);assert_eq!(keys,previous);}
        else if !previous.is_empty(){assert!(keys.iter().zip(previous.iter()).all(|(left,right)|left!=right));}
        previous=keys;
    }
    let key=previous[0].as_str().unwrap();
    let path=scratch.0.join("receipts/receipts").join(&key[..2]).join(format!("{key}.json"));
    let mut receipt:Value=serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
    receipt["artifact"]=json!(fixture["invalidArtifact"].to_string());
    fs::write(path,receipt.to_string()).unwrap();
    let options=RunOptions{only:vec![fixture["only"].as_str().unwrap()],receipts:Some("receipts"),file:None,json:true,concurrency:2};
    let result=run(&scratch.0,&scratch.0,Vec::new(),options,RunMode::Cpp{plan:&plan,runner:&compiler},"en",&||false,&mut |_|{}).unwrap();
    let actual:Value=serde_json::from_str(&result.text).unwrap();
    assert_eq!(actual["ran"],1);
    assert_eq!(actual["hit"],1);
}
