use super::*;
use semio_framework_schema_validator::{parse_bounded_buffer,JsonBufferBounds};
use std::cell::Cell;

#[test]
fn verifies_exact_inventory_bytes_and_rechecks_before_acceptance() {
    let source:Value=serde_json::from_str(include_str!("project-inventory.json")).unwrap();
    let cases=source["cases"].as_array().unwrap();
    let keys=serde_json::to_string(&cases.iter().map(|row|json!({
        "namespace":row["namespace"],"digest":row["digest"],
    })).collect::<Vec<_>>()).unwrap();
    let keys=parse_bounded_buffer(&keys,JsonBufferBounds::for_bytes(keys.len()),&||false).unwrap();
    let inputs=references(&keys,cases.len()).unwrap();
    assert_eq!(references(&keys,inputs.len()-1).err(),Some(2));

    let mut payloads:Vec<Vec<u8>>=cases.iter().map(|row|row["text"].as_str().unwrap().as_bytes().to_vec()).collect();
    let limits=Limits{leaf:1024,total:4096};
    let read=|payloads:&[Vec<u8>],limits,retain|{
        read_verified(&inputs,limits,&||false,&mut |input,bound,visit|{
            let index=cases.iter().position(|row|row["digest"].as_str()==Some(input.digest)).unwrap();
            assert_eq!(input.namespace.directory(),cases[index]["namespace"].as_str().unwrap());
            let Some(payload)=payloads.get(index) else {return Ok(false);};
            if payload.len() as u64>bound {return Err(HeadError::Unsupported);}
            for chunk in payload.chunks(7) {visit(chunk);}
            Ok(true)
        },retain)
    };
    assert_eq!(read(&payloads,limits,true),Ok(payloads.clone()));
    assert_eq!(read(&payloads,limits,false),Ok(Vec::new()));
    assert_eq!(read(&payloads,Limits{leaf:1024,total:40},true),Err(HeadError::Unsupported));
    payloads[0].push(b' ');
    assert_eq!(read(&payloads,limits,false),Err(HeadError::Corrupt));
    payloads[0].pop();
    assert_eq!(read(&payloads[..payloads.len()-1],limits,true),Err(HeadError::Incomplete));

    let interrupted=Cell::new(false);
    let cancel=||interrupted.get();
    let result=read_verified(&inputs,limits,&cancel,&mut |_,_,visit|{
        visit(&payloads[0]);
        interrupted.set(true);
        Ok(true)
    },true);
    assert_eq!(result,Err(HeadError::Cancelled));
}
