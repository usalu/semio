//! 🔁️ The previous-checkpoint WAL replay follows the neutral recovery vectors.
use crate::load::{replay_previous, Memo, Tables};
use semio_framework_replica_state::wal::{self, Record, Verdict};
use serde_json::Value;
use std::{fs, path::Path};

fn write(file:&Path,row:&Value,label:&str){
    if row.is_null(){return;}
    let generation=row["generation"].as_u64().unwrap() as u32;
    let record=Record::Memo{name:"order".into(),value:Some(label.as_bytes().to_vec())};
    wal::append(file,generation,true,&wal::payloads(&[record],1<<20),None).unwrap();
    let mut bytes=fs::read(file).unwrap();
    match row["state"].as_str().unwrap(){
        "torn"=>bytes.push(1),
        "corrupt"=>{let at=wal::header(generation).len();bytes[at]^=1;},
        "clean"=>{},
        _=>panic!("unknown fixture state"),
    }
    fs::write(file,&bytes).unwrap();
    let expected=match row["state"].as_str().unwrap(){"clean"=>Verdict::Clean,"torn"=>Verdict::Torn,_=>Verdict::Corrupt};
    let scan=wal::scan(&bytes);assert_eq!(scan.generation,Some(generation));assert_eq!(scan.verdict,expected);
}

#[test]
fn previous_checkpoint_replay_obeys_the_shared_recovery_vectors(){
    let fixture:Value=serde_json::from_str(include_str!("🔣️.json")).unwrap();
    let generation=fixture["generation"].as_u64().unwrap() as u32;
    for row in fixture["cases"].as_array().unwrap(){
        let root=super::scratch("previous-replay");
        let (previous,current)=(root.join("previous.wal"),root.join("current.wal"));
        write(&previous,&row["previous"],"previous");write(&current,&row["current"],"current");
        let (mut tables,mut memo)=(Tables::default(),Memo::new());
        let result=replay_previous(&previous,&current,generation,&mut tables,&mut memo);
        assert_eq!(result.is_err(),row["error"]==true,"{}",row["id"]);
        if result.is_ok(){assert_eq!(memo.get("order").map(|bytes|std::str::from_utf8(bytes).unwrap()),row["expected"].as_str(),"{}",row["id"]);}
        fs::remove_dir_all(root).unwrap();
    }
}
