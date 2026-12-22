//! 🧪️ Reuses the independent native runner vectors at the Rust selector boundary.

use super::{cargo,case_feature,workspace::Evidence,GoManifestObservations,Selection};
use serde_json::{json,Value};

fn read(files:&Value,name:&str) -> Option<Option<String>> {
    Some(files[name].as_str().map(str::to_owned))
}

fn selected(value:Option<Option<Selection>>,refusal:&str)->Value {
    match value{
        Some(Some(selection))=>serde_json::to_value(selection).unwrap(),
        Some(None)=>json!({"refusal":refusal}),
        None=>json!({"deferred":true}),
    }
}

#[test]
fn direct_native_selections_use_the_shared_runner_facts(){
    let retained:Value=serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).unwrap();
    let direct:Value=serde_json::from_str(include_str!("🧫️fixtures/direct-native.json")).unwrap();
    for row in direct["caseFeatures"].as_array().unwrap() {
        assert_eq!(case_feature(row["file"].as_str().unwrap(),"🧪️tests").as_deref(),row["feature"].as_str());
    }
    let rules=&retained["rules"]["native"];
    let mut observations=GoManifestObservations::default();
    let mut observed=std::collections::HashSet::new();
    let go=retained["go"]["cases"].as_array().unwrap().iter().zip(direct["go"].as_array().unwrap());
    for (row,expected)in go.clone().chain(go){
        let test=row["file"].as_str().unwrap();
        let mut observe=|name:&str|{assert!(observed.insert(name.to_owned()),"{name} observed twice");Some(retained["go"]["files"][name].is_string())};
        let selection=observations.select(test,rules["go"]["manifest"].as_str().unwrap(),&mut observe,&||false);
        assert_eq!(&selected(selection,"runner.go-module"),expected);
    }
    assert!(GoManifestObservations::default().select("x_test.go","go.mod",&mut |_|panic!("cancelled observation"),&||true).is_none());
    for row in direct["cargo"].as_array().unwrap(){
        let result=selected(cargo(row["file"].as_str().unwrap(),&rules["cargo"],&mut Evidence::default(),&mut |name|read(&row["files"],name),&|path| !row["files"].as_object().unwrap().keys().any(|file| file == path || file.starts_with(&format!("{path}/"))),&||false),"runner.cargo-manifest");
        let expected=if row["deferred"]==true {json!({"deferred":true})}
            else {row.get("selection").cloned().unwrap_or_else(||json!({"refusal":row["refusal"]}))};
        assert_eq!(result,expected);
    }
    for (group,file)in [("cargo","crates/a/🧪️tests/conditional.rs"),("cargoSibling","domain/tests/feature.rs")]{
        assert!(cargo(file,&rules["cargo"],&mut Evidence::default(),&mut |name|read(&retained[group]["files"],name),&|_| false,&||false).is_none());
    }
}
