use super::super::{decode_manifest,document,verified,POINTER};
use semio_framework_io_base64::base64_standard_decode;
use serde_json::Value;

#[test]
fn retained_generation_document_validity_corpus() {
    let source: Value=serde_json::from_str(include_str!("material.json")).unwrap();
    let corpus: Value=serde_json::from_str(include_str!("document-cases.json")).unwrap();
    for case in corpus["cases"].as_array().unwrap() {
        let scope=case["scope"].as_str().unwrap();
        let bytes=base64_standard_decode(source[scope].as_str().unwrap()).unwrap();
        let mut value: Value=serde_json::from_slice(&bytes).unwrap();
        if let Some(name)=case.get("renameOwner").and_then(Value::as_str) {
            let owners=value["owners"].as_object_mut().unwrap();
            let owner=owners.remove("p0").unwrap();
            owners.insert(name.to_owned(),owner);
        }
        for edit in case["sets"].as_array().unwrap() {
            let path=edit["path"].as_array().unwrap();
            let mut cursor=&mut value;
            for key in &path[..path.len()-1] { cursor=&mut cursor[key.as_str().unwrap()]; }
            cursor[path.last().unwrap().as_str().unwrap()]=edit["value"].clone();
        }
        let encoded=serde_json::to_vec(&value).unwrap();
        let actual=if scope=="manifest" { decode_manifest(&encoded,&||false).is_ok() } else {
            document(&encoded,&POINTER,&||false).and_then(|pointer|verified(&pointer)).is_ok()
        };
        assert_eq!(actual,case["expected"].as_bool().unwrap(),"{}",case["id"]);
    }
}
