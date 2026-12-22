//! 🧪️ Verifies the standalone SDK action and reference assembly receipt boundary.

use super::{digest,execute,project,recognized,CANCELLED};
use serde_json::{json,Value};
use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

#[test]
fn dotnet_plan_retains_explicit_generated_source_without_guessing_inventory(){
    use semio_framework_repo_library_build_unit_planner::{plan,Source};
    let fixture:Value=serde_json::from_str(include_str!("🔣️.json")).unwrap();
    let fixture=&fixture["generatedPlan"];
    let file=fixture["project"].as_str().unwrap();
    let plan=plan(vec![file.to_owned()],Source::Dotnet("dotnet 8.0.421"),|path|{
        assert_eq!(path,file);
        Ok(fixture["text"].as_str().unwrap().to_owned())
    },4194304,128,&||false).unwrap();
    assert_eq!(plan.graph["units"][0]["sources"],fixture["expected"]);
}

#[test]
fn dotnet_configurations_that_widen_the_graph_are_refused(){
    let fixture:Value=serde_json::from_str(include_str!("🔣️.json")).unwrap();
    for row in fixture["configurations"].as_array().unwrap(){
        let (name,text)=(row["name"].as_str().unwrap(),row["text"].as_str().unwrap().as_bytes());
        let expected=if row["refused"].as_bool().unwrap(){Err(super::ACTION_UNSUPPORTED)}else{Ok(())};
        assert_eq!(super::validate_configuration(name,text,&||false),expected,"{row}");
        assert_eq!(super::validate_configuration(name,text,&||true),Err(CANCELLED));
    }
}

#[test]
fn dotnet_action_stages_explicit_inputs_and_hashes_both_assemblies(){
    let fixture:Value=serde_json::from_str(include_str!("🔣️.json")).unwrap();
    let mut unit=json!({"id":fixture["unit"],"language":"dotnet","kind":"library","sources":["lib/Greeter.cs"],"inputs":["global.json","lib/Greeter.csproj"],
        "dependencies":[],"outputs":["Greeter.dll"],"interface":{"kind":"dotnet-reference-assembly"},
        "toolchain":{"id":"dotnet 8.0.421","parts":["frameworks=net8.0","configuration=Release","nullable=","lang="]},
        "action":{"env":{"SEMIO_DOTNET_ASSEMBLY":"Greeter"}}});
    let action=project(&unit).unwrap();
    let mut argv=action.arguments("{out}");
    argv.insert(0,"dotnet".into());
    unit["action"]=json!({"argv":argv,"env":action.environment()});
    assert!(recognized(&unit));
    let mut dependent=unit.clone();
    dependent["dependencies"]=json!([{"unit":"dotnet:base","use":"interface"}]);
    assert!(!recognized(&dependent));
    let paths=fixture["files"].as_object().unwrap();
    let sources=paths.iter().map(|(name,body)|(name.as_str(),body.as_str().unwrap().as_bytes())).collect::<BTreeMap<_,_>>();
    let runner=|cwd:&Path,args:&[String],env:&BTreeMap<&str,String>,version:&str| {
        assert_eq!(version,"8.0.421");
        assert_eq!(&args[..3],["build","lib/Greeter.csproj","-c"]);
        assert_eq!(fs::read(cwd.join("lib/Greeter.cs")).unwrap(),sources["lib/Greeter.cs"]);
        assert_eq!(fs::read(cwd.join("global.json")).unwrap(),sources["global.json"]);
        assert!(Path::new(&env["DOTNET_CLI_HOME"]).is_dir());
        assert!(!cwd.join("bin").exists());
        assert!(args.contains(&"-p:ImportDirectoryBuildProps=false".into()));
        assert!(args.contains(&"-p:ImportDirectoryBuildTargets=false".into()));
        assert!(args.contains(&"-p:ImportDirectoryPackagesProps=false".into()));
        assert!(args.contains(&"-p:EnableSourceControlManagerQueries=false".into()));
        let out=cwd.parent().unwrap().join("out");
        fs::create_dir_all(out.join("bin")).unwrap();
        fs::create_dir_all(out.join("obj/Release/net8.0/ref")).unwrap();
        fs::write(out.join("bin/Greeter.dll"),b"implementation").unwrap();
        fs::write(out.join("obj/Release/net8.0/ref/Greeter.dll"),b"reference").unwrap();
        Ok((true,String::new()))
    };
    let receipt=execute(&unit,&sources,&runner,&||false).unwrap();
    assert!(receipt.success);
    assert_eq!(receipt.outputs,digest(b"implementation"));
    assert_eq!(receipt.interface.unwrap(),digest(b"reference"));
    assert!(matches!(execute(&unit,&sources,&|_,_,_,_|panic!("cancelled action reached SDK"),&||true),Err(CANCELLED)));
    let mut referenced=sources.clone();
    referenced.insert("lib/Greeter.csproj",br#"<Project Sdk="Microsoft.NET.Sdk"><ItemGroup Condition="'x'=='y'"><ProjectReference Include="../Other.csproj" /></ItemGroup></Project>"#);
    assert!(matches!(execute(&unit,&referenced,&|_,_,_,_|panic!("graph-bearing action reached SDK"),&||false),Err(super::ACTION_UNSUPPORTED)));
    unit["kind"]=json!("test");
    unit["interface"]=Value::Null;
    unit["action"]["argv"][1]=json!("test");
    assert!(recognized(&unit));
    for (status,verdict) in [(true,b"ok".as_slice()),(false,b"fail".as_slice())]{
        let result=execute(&unit,&sources,&|_,args,_,_|{
            assert_eq!(args[0],"test");
            Ok((status,"test transcript".into()))
        },&||false).unwrap();
        assert_eq!(result.success,status);
        assert_eq!(result.outputs,digest(verdict));
        assert!(result.interface.is_none());
    }
}
