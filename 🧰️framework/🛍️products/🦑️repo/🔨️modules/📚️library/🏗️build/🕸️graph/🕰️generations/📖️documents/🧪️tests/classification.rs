use super::*;

fn packet(sources:Vec<JsonValue>,derived:Vec<JsonValue>)->JsonValue{
    let mut packet=JsonValue::Object(Default::default());
    let fields=packet.as_object_mut().unwrap();
    fields.insert("schemaSha256",LAW.digest.clone().into());
    fields.insert("sources",JsonValue::Array(sources));
    fields.insert("derived",JsonValue::Array(derived));
    packet
}

fn derived(stamp:&dyn Fn(&Group)->JsonValue)->Vec<JsonValue>{
    LAW.groups.iter().filter(|group|group.derived)
        .map(|group|JsonValue::Array(vec![group.id.clone().into(),stamp(group)])).collect()
}

#[test]
fn rejects_stale_protocol_and_incomplete_or_duplicate_settlement(){
    let unavailable=||derived(&|_|JsonValue::Null);
    let valid=packet(vec![],unavailable());
    assert!(project(&valid,&||false).is_ok());
    assert_eq!(project(&valid,&||true),Err(HeadError::Cancelled));
    assert_eq!(project(&packet(vec![],vec![]),&||false),Err(HeadError::Corrupt));
    let mut duplicate=unavailable();
    duplicate.push(duplicate[0].clone());
    assert_eq!(project(&packet(vec![],duplicate),&||false),Err(HeadError::Corrupt));
    let invalid=derived(&|group|format!("{}+xyz",group.stamp).into());
    assert_eq!(project(&packet(vec![],invalid),&||false),Err(HeadError::Corrupt));
    let mut stale=valid;
    stale.as_object_mut().unwrap().insert("schemaSha256","f".repeat(64).into());
    assert_eq!(project(&stale,&||false),Err(HeadError::Unsupported));
}

#[test]
#[ignore = "reads the independently produced full checkout classification corpus"]
fn matches_retained_capture_fact_sets_and_digests(){
    let fixture=std::env::var_os("SEMIO_GRAPH_CAPTURE_CORPUS").unwrap();
    let data=std::fs::read_to_string(fixture).unwrap();
    let rows=parse_bounded_buffer(&data,JsonBufferBounds::for_bytes(data.len()),&||false).unwrap();
    assert_eq!(rows["protocolSha256"].as_str(),Some(LAW.digest.as_str()));
    for case in rows["cases"].as_array().unwrap() {
        let sources=rows["raw"].as_array().unwrap().iter().enumerate().map(|(index,row)|{
            let change=case["changes"].as_array().unwrap().iter().find(|change|change["index"].as_u64()==Some(index as u64));
            let sha=change.map(|change|&change["sha256"]).unwrap_or(&row["fact"]["sha256"]);
            JsonValue::Array(vec![row["path"].clone(),sha.clone()])
        }).collect();
        let stamps=derived(&|group|case["active"][group.id.as_str()].clone());
        let facts=project(&packet(sources,stamps),&||false).unwrap();
        let order=|value:&JsonValue|{
            let mut rows=value.as_array().unwrap().iter().map(|row|{
                let fields=row.as_array().unwrap();
                (fields[1].as_str().unwrap().to_owned(),fields[2].as_str().unwrap().to_owned(),fields[0].as_str().unwrap().to_owned())
            }).collect::<Vec<_>>();
            rows.sort();
            rows
        };
        assert_eq!(order(&facts),order(&case["facts"]),"{}",case["name"]);
        assert_eq!(super::super::implementation::digest(&facts,&||false).unwrap(),case["sha256"].as_str().unwrap(),"{}",case["name"]);
    }
}
