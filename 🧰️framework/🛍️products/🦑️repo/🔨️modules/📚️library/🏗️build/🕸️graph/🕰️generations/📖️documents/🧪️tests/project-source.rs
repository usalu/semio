use super::*;
use semio_framework_io_base64::base64_standard_decode;
use semio_framework_schema_validator::{parse_bounded_buffer,JsonBufferBounds};
use std::collections::BTreeMap;

#[test]
fn projects_only_the_required_exact_fragments() {
    let source:Value=serde_json::from_str(include_str!("project-source.json")).unwrap();
    let make_path=|row:&Value|format!("o/{}.json.br",row["sha256"].as_str().unwrap());
    let member=make_path(&source["member"]);
    let global=make_path(&source["global"]);
    let dependency=make_path(&source["dependency"]);
    let name=source["name"].as_str().unwrap();
    let membership="f".repeat(64);
    let manifest=json!({"membership":membership,"owners":{
        name:{"kind":"project","root":source["root"],"fragment":source["member"]["sha256"]},
        "dependency":{"kind":"project","root":"pkg/dependency","fragment":source["dependency"]["sha256"]},
    },"global":source["global"]["sha256"]}).to_string();
    let head=CatalogueHead{digest:"a".repeat(64),stale:false,document:parse_bounded_buffer(&manifest,JsonBufferBounds::for_bytes(manifest.len()),&||false).unwrap()};
    let data=|row:&Value|base64_standard_decode(row["base64"].as_str().unwrap()).unwrap();
    let mut files=BTreeMap::from([(member.clone(),data(&source["member"])),(global.clone(),data(&source["global"])),
        (dependency.clone(),data(&source["dependency"]))]);
    let expected=json!({"root":source["root"],"membership":membership,"member":source["member"],"global":source["global"]});
    let read=|name:&str,limit,cancelled:&dyn Fn()->bool,files:&BTreeMap<String,Vec<u8>>,seen:&mut Vec<String>| {
        read_fragments(&head,name,limit,cancelled,&mut |path,maximum,retain|{
            seen.push(path.into());
            let Some(bytes)=files.get(path) else{return Ok(false);};
            if bytes.len() as u64>maximum{return Err(HeadError::Unsupported);}
            for chunk in bytes.chunks(7){retain(chunk);}
            Ok(true)
        })
    };
    let mut seen=Vec::new();
    assert_eq!(read(name,1024,&||false,&files,&mut seen),Ok(expected));
    assert_eq!(seen,[member.clone(),global]);
    seen.clear();
    assert_eq!(read("unknown",1024,&||false,&files,&mut seen),Err(HeadError::Unsupported));
    assert!(seen.is_empty());
    assert_eq!(read(name,1024,&||true,&files,&mut seen),Err(HeadError::Cancelled));
    assert!(seen.is_empty());
    assert_eq!(read(name,1,&||false,&files,&mut seen),Err(HeadError::Unsupported));
    let attest=|expected:&str,files:&BTreeMap<String,Vec<u8>>,seen:&mut Vec<String>| {
        attest_fragments(&head,name,expected,&["dependency"],1024,&||false,&mut |path,_,visit|{
            seen.push(path.into());
            let Some(bytes)=files.get(path) else{return Ok(false);};
            visit(bytes);
            Ok(true)
        })
    };
    seen.clear();
    assert_eq!(attest(&"b".repeat(64),&files,&mut seen),Err(HeadError::Changed));
    assert!(seen.is_empty());
    assert_eq!(attest(&head.digest,&files,&mut seen),Ok(()));
    assert_eq!(seen.len(),3);
    seen.clear();
    let batch=read_member_batch(&head,&["dependency"],1024,1024,&||false,&mut |path,_,visit|{
        seen.push(path.into());
        visit(&files[path]);
        Ok(true)
    });
    assert_eq!(batch,Ok(json!([{"name":"dependency","root":"pkg/dependency","member":source["dependency"]}])));
    assert_eq!(seen,[dependency.clone()]);
    files.get_mut(&dependency).unwrap().push(0);
    assert_eq!(attest(&head.digest,&files,&mut seen),Err(HeadError::Corrupt));
    files.insert(dependency,data(&source["dependency"]));
    files.get_mut(&member).unwrap().push(0);
    assert_eq!(attest(&head.digest,&files,&mut seen),Err(HeadError::Corrupt));
    assert_eq!(read(name,1024,&||false,&files,&mut seen),Err(HeadError::Corrupt));
    files.remove(&member);
    assert_eq!(read(name,1024,&||false,&files,&mut seen),Err(HeadError::Incomplete));
}
