use super::*;
use semio_framework_schema_validator::{parse_bounded_buffer,JsonBufferBounds};
use serde_json::{json,Value};

#[test]
fn scoped_frames_follow_the_authoritative_owner_graph() {
    let source:Value=serde_json::from_str(include_str!("project-scope.json")).unwrap();
    let mut owners=json!({});
    let mut frames=json!({});
    for (name,root) in source["owners"].as_object().unwrap(){
        owners[name]=json!({"root":root,"kind":if name=="broken" {"unavailable"} else {"project"},"fragment":name});
        let neighbors:BTreeSet<_>=source["edges"][name].as_array().unwrap().iter().filter_map(Value::as_str)
            .filter(|target|*target=="*"||source["owners"].get(*target).is_some()).collect();
        frames[name]=json!({"offset":2,"length":4,"sha256":"1".repeat(64),"neighbors":neighbors});
    }
    let value=json!({"owners":owners,"global":"global","assembly":{"projectFrames":frames,"end":{"offset":6,"length":2,"sha256":"2".repeat(64)}},
        "catalogueUnavailable":source["notices"].as_array().unwrap().iter().map(|root|json!({"root":root})).collect::<Vec<_>>()});
    let parse=|value:&Value|{let data=value.to_string(); parse_bounded_buffer(&data,JsonBufferBounds::for_bytes(data.len()),&||false).unwrap()};
    let manifest=parse(&value);
    for row in source["cases"].as_array().unwrap(){
        let scope=select(&manifest,row["name"].as_str().unwrap(),8,&||false).unwrap();
        assert_eq!(json!(scope.fragments),row["fragments"]);
        assert_eq!((scope.span,scope.digest,scope.end,scope.end_digest),(2..6,"1".repeat(64).as_str(),6..8,"2".repeat(64).as_str()));
        assert_eq!(json!(scope.notices.as_array().unwrap().iter().map(|r|&r["root"]).collect::<Vec<_>>()),row["notices"]);
    }
    assert_eq!(select(&manifest,"broken",8,&||false).err(),Some(HeadError::Unsupported));
    assert_eq!(select(&manifest,"a",5,&||false).err(),Some(HeadError::Corrupt));
    assert_eq!(select(&manifest,"a",8,&||true).err(),Some(HeadError::Cancelled));
    let mut ending=value.clone();
    ending["assembly"]["end"]["offset"]=json!(5);
    assert_eq!(select(&parse(&ending),"a",8,&||false).err(),Some(HeadError::Corrupt));
    let mut undigested=value.clone();
    undigested["assembly"]["projectFrames"]["a"].as_object_mut().unwrap().remove("sha256");
    assert_eq!(select(&parse(&undigested),"a",8,&||false).err(),Some(HeadError::Unsupported));
    let mut invalid=value;
    invalid["assembly"]["projectFrames"]["b"]["neighbors"]=json!(["absent"]);
    assert_eq!(select(&parse(&invalid),"a",8,&||false).err(),Some(HeadError::Corrupt));
}
