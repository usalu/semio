//! 🔑 Derives the single-flight identity of a command from its directory and literal arguments.
use semio_framework_hash::{hex_lower,sha256_hex,Sha256};
use serde_json::Value;
use std::{fs,io,path::Path,sync::LazyLock,time::{SystemTime,UNIX_EPOCH}};

const SCHEDULER:&str=include_str!("../../../🗓️scheduler/🧬️schema/🔣️.json");
const VIEW:&str=include_str!("../../../📋️queue-view/🧬️schema/🔣️.json");
static POLICY:LazyLock<Value>=LazyLock::new(||serde_json::from_str::<Value>(SCHEDULER).unwrap()["definitions"]["Policy"]["const"].take());
static ARGUMENTS:LazyLock<Value>=LazyLock::new(||serde_json::from_str::<Value>(VIEW).unwrap()["definitions"]["Policy"]["const"].take());

#[path="📜️task-log/🦀️.rs"]
pub mod task_log;

/// 📍 Checks that the checkout and executable use the same fingerprint and normalization rules.
pub fn supports(root:&Path)->bool{
    [(SCHEDULER,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🗓️scheduler/🧬️schema/🔣️.json"),(VIEW,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📋️queue-view/🧬️schema/🔣️.json")].iter()
        .all(|(document,path)|fs::read(root.join(path)).is_ok_and(|bytes|bytes==document.as_bytes()))
}

fn milliseconds(time:SystemTime)->i128{
    match time.duration_since(UNIX_EPOCH){
        Ok(duration)=>duration.as_millis() as i128,
        Err(error)=>-(error.duration().as_nanos().div_ceil(1_000_000) as i128),
    }
}

fn includes(values:&Value,name:&str)->bool{
    values.as_array().expect("scheduler policy strings").iter().any(|value|value==name)
}

fn collect(directory:&Path,policy:&Value,limit:usize,cancelled:&dyn Fn()->bool,progress:&mut dyn FnMut(usize))->io::Result<Option<Vec<String>>>{
    let root=directory.to_str().ok_or(io::ErrorKind::InvalidData)?;
    let mut pending=vec![directory.to_owned()];
    let mut rows=Vec::new();
    while let Some(directory)=pending.pop(){
        if cancelled(){return Err(io::ErrorKind::Interrupted.into());}
        for entry in fs::read_dir(directory)?{
            if cancelled(){return Err(io::ErrorKind::Interrupted.into());}
            let entry=entry?;
            let name=entry.file_name();
            let name=name.to_str().ok_or(io::ErrorKind::InvalidData)?;
            if includes(&policy["fingerprintSkips"],name)||policy["fingerprintSkipPrefixes"].as_array().unwrap().iter().any(|prefix|name.starts_with(prefix.as_str().unwrap())){continue;}
            let path=entry.path();
            if entry.file_type()?.is_dir(){pending.push(path);continue;}
            if rows.len()>=limit{return Ok(None);}
            let metadata=fs::symlink_metadata(&path)?;
            let suffix=path.to_str().and_then(|path|path.get(root.len()..)).ok_or(io::ErrorKind::InvalidData)?;
            rows.push(format!("{suffix}\0{}\0{}",metadata.len(),milliseconds(metadata.modified()?)));
            if rows.len()%256==0{progress(rows.len());}
        }
    }
    rows.sort_unstable_by(|left,right|left.encode_utf16().cmp(right.encode_utf16()));
    Ok(Some(rows))
}

/// 🌳 Computes the directory fingerprint. Unreadable or oversized inputs use this submission’s unique nonce.
pub fn fingerprint(directory:&Path,nonce:&str,cancelled:&dyn Fn()->bool,progress:&mut dyn FnMut(usize))->io::Result<String>{
    let limit=POLICY["fingerprintEntries"].as_u64().unwrap() as usize;
    let rows=match collect(directory,&POLICY,limit,cancelled,progress){
        Ok(Some(rows))=>rows,Ok(None)=>return Ok(format!("unbounded:{nonce}")),
        Err(error) if error.kind()==io::ErrorKind::Interrupted=>return Err(error),
        Err(_)=>return Ok(format!("unreadable:{nonce}")),
    };
    if cancelled(){return Err(io::ErrorKind::Interrupted.into());}
    let mut hash=Sha256::default();
    hash.update(directory.to_str().ok_or(io::ErrorKind::InvalidData)?.as_bytes());
    hash.update(b"\n");
    for (index,row) in rows.into_iter().enumerate(){
        if index%256==0 && cancelled(){return Err(io::ErrorKind::Interrupted.into());}
        if index>0{hash.update(b"\n");}
        hash.update(row.as_bytes());
    }
    Ok(hex_lower(&hash.finalize()))
}

fn literal_argument(arg:&std::ffi::OsStr)->Value{
    if let Some(text)=arg.to_str(){return Value::String(text.to_owned());}
    #[cfg(unix)]
    {
        use std::os::unix::ffi::OsStrExt;
        serde_json::json!({"unixBytes":arg.as_bytes()})
    }
    #[cfg(windows)]
    {
        use std::os::windows::ffi::OsStrExt;
        serde_json::json!({"windowsWide":arg.encode_wide().collect::<Vec<_>>()})
    }
}

/// 🪪 Binds normalized options and lossless literal arguments to the directory fingerprint.
pub fn key<T:AsRef<std::ffi::OsStr>>(args:&[T],fingerprint:&str)->String{
    let mut normalized=Vec::with_capacity(args.len());
    let mut words=args.iter().map(AsRef::as_ref).peekable();
    let mut literal=false;
    while let Some(word)=words.next(){
        if word=="--"{literal=true;}
        if !literal{
            if let Some(text)=word.to_str(){
                let flag=text.split('=').next().unwrap();
                if includes(&ARGUMENTS["presentationFlags"],flag){
                    if !text.contains('=') && includes(&ARGUMENTS["valueFlags"],flag) && words.peek().is_some_and(|arg|!arg.to_string_lossy().starts_with("--")){words.next();}
                    continue;
                }
            }
        }
        normalized.push(word);
    }
    let label=normalized.iter().copied().take_while(|arg|*arg!="--").take(2).map(|arg|arg.to_string_lossy()).collect::<Vec<_>>().join(" ");
    let label:String=label.chars().take(200).collect();
    let data=if let Some(text)=normalized.iter().map(|word|word.to_str()).collect::<Option<Vec<_>>>(){
        serde_json::to_vec(&(text,fingerprint))
    }else{
        let arguments:Vec<_>=normalized.into_iter().map(literal_argument).collect();
        serde_json::to_vec(&(arguments,fingerprint))
    }.expect("scheduler identity JSON");
    format!("{label}#{}",sha256_hex(&data))
}

#[cfg(test)]
mod tests{
    use super::*;
    #[test]
    fn complete_keys_match_the_external_digest_vectors(){
        let cases:Value=serde_json::from_str(include_str!("../../../🗓️scheduler/🧪️tests/🛫️single-flight/key-identity.json")).unwrap();
        for row in cases.as_array().unwrap(){
            let args:Vec<String>=serde_json::from_value(row["args"].clone()).unwrap();
            assert_eq!(key(&args,row["fingerprint"].as_str().unwrap()),row["key"]);
        }
    }
    #[test]
    fn literal_os_arguments_match_independent_digest_vectors(){
        use std::ffi::OsString;
        let cases:Value=serde_json::from_str(include_str!("../../../🗓️scheduler/🧪️tests/🛫️single-flight/key-os-arguments.json")).unwrap();
        for row in cases.as_array().unwrap(){
            let literal=&row["literal"];
            let value=if let Some(word)=literal.as_str(){OsString::from(word)}
            else{
                #[cfg(unix)]
                {
                    use std::os::unix::ffi::OsStringExt;
                    let Some(bytes)=literal.get("unixBytes") else{continue};
                    OsString::from_vec(serde_json::from_value(bytes.clone()).unwrap())
                }
                #[cfg(windows)]
                {
                    use std::os::windows::ffi::OsStringExt;
                    let Some(wide)=literal.get("windowsWide") else{continue};
                    OsString::from_wide(&serde_json::from_value::<Vec<u16>>(wide.clone()).unwrap())
                }
            };
            let mut args=["capacity","--language=de","run","--","child"].map(OsString::from).to_vec();
            args.push(value);
            assert_eq!(key(&args,"checkout"),row["key"]);
        }
    }
    #[test]
    fn bounded_walk_declines_before_selecting_a_shared_identity(){
        let directory=Path::new(env!("CARGO_MANIFEST_DIR"));
        assert!(collect(directory,&POLICY,0,&||false,&mut |_|{}).unwrap().is_none());
        assert_eq!(collect(directory,&POLICY,1,&||true,&mut |_|{}).unwrap_err().kind(),io::ErrorKind::Interrupted);
    }
}

#[path="worker.rs"]
pub mod worker;
