//! 🔐️ The checkpoint retention crash and rotation vectors.
use super::{checkpoint,small,Error};
use serde_json::Value;
use std::fs;

fn generation(path:&std::path::Path)->Option<u32>{checkpoint::read_checkpoint(path,&|_|true).unwrap().map(|(header,_)|header.generation)}

#[test]
fn kept_checkpoints_follow_the_neutral_rotation_and_failure_vectors(){
    let fixture:Value=serde_json::from_str(include_str!("🔣️.json")).unwrap();
    let first=fixture["firstGeneration"].as_u64().unwrap() as u32;
    let second=fixture["secondGeneration"].as_u64().unwrap() as u32;
    let next=fixture["nextGeneration"].as_u64().unwrap() as u32;
    for row in fixture["cases"].as_array().unwrap(){
        let mode=row["mode"].as_str().unwrap();
        let root=super::scratch(&format!("kept-{mode}"));
        let (file,previous,tmp)=(root.join("state.ckp"),root.join("state.ckp.prev"),root.join("tmp"));
        let mut checkpoint=small();checkpoint.generation=first;
        checkpoint::write_checkpoint_kept(&file,&tmp,&checkpoint,None,&||false,Some(&previous)).unwrap();
        assert_eq!(generation(&file),Some(first),"{mode}");assert_eq!(generation(&previous),None,"{mode}");
        if mode=="first"{fs::remove_dir_all(root).unwrap();continue;}
        checkpoint.generation=second;checkpoint::write_checkpoint_kept(&file,&tmp,&checkpoint,None,&||false,Some(&previous)).unwrap();
        assert_eq!(generation(&file),Some(second),"{mode}");assert_eq!(generation(&previous),Some(first),"{mode}");
        let (current_before,previous_before)=(fs::read(&file).unwrap(),fs::read(&previous).unwrap());checkpoint.generation=next;
        match mode{
            "rotation"=>{checkpoint::write_checkpoint_kept(&file,&tmp,&checkpoint,None,&||false,Some(&previous)).unwrap();assert_eq!(generation(&file),Some(next));assert_eq!(fs::read(&previous).unwrap(),current_before);},
            "killed"=>for kill in fixture["kills"].as_array().unwrap(){assert!(matches!(checkpoint::write_checkpoint_kept(&file,&tmp,&checkpoint,Some(kill.as_u64().unwrap()),&||false,Some(&previous)),Err(Error::Killed)));assert_eq!(fs::read(&file).unwrap(),current_before);assert_eq!(fs::read(&previous).unwrap(),previous_before);assert!(tmp.exists());},
            "cancelled"=>{assert!(matches!(checkpoint::write_checkpoint_kept(&file,&tmp,&checkpoint,None,&||true,Some(&previous)),Err(Error::Cancelled)));assert_eq!(fs::read(&file).unwrap(),current_before);assert_eq!(fs::read(&previous).unwrap(),previous_before);assert!(!tmp.exists());},
            "keep-rename-fails"=>{let blocked=root.join("occupied");fs::create_dir(&blocked).unwrap();fs::write(blocked.join("sentinel"),b"kept").unwrap();assert!(checkpoint::write_checkpoint_kept(&file,&tmp,&checkpoint,None,&||false,Some(&blocked)).is_err());assert_eq!(fs::read(&file).unwrap(),current_before);assert_eq!(fs::read(&previous).unwrap(),previous_before);assert_eq!(fs::read(blocked.join("sentinel")).unwrap(),b"kept");assert!(!tmp.exists());},
            _=>panic!("unknown fixture mode"),
        }
        fs::remove_dir_all(root).unwrap();
    }
}
