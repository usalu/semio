use super::*;
use serde_json::{json, Value};

#[test]
fn exact_resident_task_slice_matches_neutral_vectors() {
    let fixture:Value=serde_json::from_str(include_str!("🔣️.json")).unwrap();
    for row in fixture["rows"].as_array().unwrap() {
        let task=TaskInputSelection::parse(row["target"].as_str().unwrap()).unwrap();
        let change=row["change"].as_str().unwrap();
        let mut graph=fixture["graph"].clone();
        match change {
            "configuration"=>graph["admission"]["selection"]["tasks"][0]["configuration"]=json!("dev"),
            "all"=>graph["admission"]["selection"]=json!({"kind":"all"}),
            "owners"=>graph["admission"]["selection"]=json!({"kind":"owners","projects":["app"],"exclude":[]}),
            "compound"=>graph["admission"]["selection"]["tasks"].as_array_mut().unwrap().push(json!({"project":"lib","target":"build"})),
            "dependencies"=>graph["admission"]["selection"]["excludeDependencies"]=false.into(),
            "missing"=>{graph.as_object_mut().unwrap().remove("admission");}
            "bad-edge"=>graph["dependencies"][0]["target"]=json!("missing"),
            "external-edge" | "missing-external-source" => {
                graph["externalNodes"] = fixture["externalNodes"].clone();
                let source = if change == "external-edge" { "npm:outside" } else { "npm:missing" };
                graph["dependencies"].as_array_mut().unwrap().push(json!({"source":source,"target":"app","type":"static"}));
            }
            "bad-name"=>graph["projects"]["lib"]["name"]=json!("wrong"),
            "bad-root"=>graph["projects"]["lib"]["root"]=json!("app"),
            "exact"|"wrong-hash"|"wrong-size"|"cancelled"=>(),
            _=>panic!("unknown fixture: {row}"),
        }
        let source=serde_json::to_vec(&json!({"graph":graph})).unwrap();
        let mut hash=semio_framework_hash::sha256_hex(&source);
        if change=="wrong-hash"{hash="f".repeat(64);}
        let size=source.len() as u64+u64::from(change=="wrong-size");
        let projected=project(&source,&hash,size,&task,&||change=="cancelled");
        let header=json!({"version":1,"operation":transport().1,"target":row["target"],"hash":hash,"size":size}).to_string();
        let body=format!("{},\"slice\":{}}}",&header[..header.len()-1],std::str::from_utf8(&source).unwrap());
        assert_eq!(project_request(&body,&||change=="cancelled"),projected,"wire {row}");
        if row["accept"]==true {
            for field in fixture["escapedRequestFields"].as_array().unwrap() {
                let field=field.as_str().unwrap();
                let prefix=format!("\"{field}\":\"");
                let start=body.find(&prefix).unwrap()+prefix.len();
                let mut escaped=body.clone();
                escaped.replace_range(start..start+1,&format!("\\u{:04x}",body.as_bytes()[start]));
                assert_eq!(project_request(&escaped,&||false),projected,"escaped {field}");
            }
            let escaped_graph=std::str::from_utf8(&source).unwrap().replacen("graph",fixture["escapedGraphKey"].as_str().unwrap(),1);
            let bytes=escaped_graph.as_bytes();
            assert_eq!(project(bytes,&hash,bytes.len() as u64,&task,&||false),Err(75));
            let escaped_hash=semio_framework_hash::sha256_hex(bytes);
            assert_eq!(project(bytes,&escaped_hash,bytes.len() as u64,&task,&||false),projected);
            let raw:Value=serde_json::from_slice(&projected.unwrap_or_else(|code|panic!("{row}: {code}"))).unwrap();
            let document:Value=serde_json::from_str(raw["document"].as_str().unwrap_or_else(||panic!("{row}: {raw}"))).unwrap();
            assert_eq!(document,fixture["expected"],"{row}");
        } else {
            assert_eq!(projected,Err(if change=="cancelled"{130}else{75}),"{row}");
        }
    }
}

#[test]
fn rejects_open_or_ambiguous_resident_requests() {
    for source in [
        r#"{"version":2,"operation":"resident-task-inputs","target":"app:build","hash":"x","size":2,"slice":{}}"#,
        r#"{"version":1,"operation":"other","target":"app:build","hash":"x","size":2,"slice":{}}"#,
        r#"{"version":1,"operation":"resident-task-inputs","target":"app:build","target":"lib:build","hash":"x","size":2,"slice":{}}"#,
        r#"{"version":1,"operation":"resident-task-inputs","target":"app:build","hash":"x","size":2,"slice":{},"path":"/tmp/slice"}"#,
    ] {
        assert_eq!(project_request(source,&||false),Err(75),"{source}");
    }
}
