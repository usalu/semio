//! 📡 Executes the directory identity observation of a scheduler submission.
use std::{ffi::OsString,io::{self,Write},path::Path,time::{Duration,Instant}};

pub const ARGUMENT:&str="--fingerprint-scheduled-directory-v1";
pub const ENVIRONMENT:&str="SEMIO_SCHEDULER_DIRECTORY_FINGERPRINT";

fn valid_nonce(nonce:&str)->bool{
    nonce.len()==36 && nonce.bytes().enumerate().all(|(at,byte)|{
        if matches!(at,8|13|18|23){byte==b'-'}else{byte.is_ascii_hexdigit()}
    })
}

/// 🧮 Emits a single result, keeping diagnostics and progress on the error stream.
pub fn run(args:&[OsString],cancelled:&dyn Fn()->bool)->i32{
    let [directory,nonce,requested,reserved,boundary,args @ ..]=args else{return 2};
    let Some(nonce)=nonce.to_str().filter(|nonce|valid_nonce(nonce)) else{return 2};
    let Some(requested)=requested.to_str().and_then(|text|text.parse::<u64>().ok()) else{return 2};
    let reserved=match reserved.to_str(){Some("-")=>None,Some(text)=>match text.parse::<u64>(){Ok(paid)=>Some(paid),Err(_)=>return 2},None=>return 2};
    let directory=Path::new(directory);
    if !directory.is_absolute() || boundary!="--" {return 2;}
    let mut notice=Instant::now();
    let result=super::fingerprint(directory,nonce,requested,reserved,cancelled,&mut |count|{
        if notice.elapsed()>=Duration::from_secs(2){
            eprintln!("Read {count} files / {count} Dateien gelesen");
            notice=Instant::now();
        }
    });
    match result{
        Ok(_) if cancelled()=>130,
        Ok(fingerprint)=>{
            let fingerprint=fingerprint.unwrap_or_else(||format!("unresolved:{nonce}"));
            let result=serde_json::json!({"key":super::key(args,&fingerprint),"fingerprint":fingerprint});
            writeln!(io::stdout().lock(),"{result}").map_or(1,|_|0)
        }
        Err(error) if error.kind()==io::ErrorKind::Interrupted=>130,
        Err(error)=>{eprintln!("{error}");1}
    }
}
