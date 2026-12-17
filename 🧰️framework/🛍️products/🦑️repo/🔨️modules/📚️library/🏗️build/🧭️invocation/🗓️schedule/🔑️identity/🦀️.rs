//! 🔑 Derives the single-flight identity of a command from its directory and literal arguments.
use semio_framework_hash::sha256_hex;
use serde_json::Value;
use std::{fs,path::Path,sync::LazyLock};

mod directory;
pub mod worker;
use directory::SCHEDULER;
pub use directory::{fingerprint,fingerprint_reservation};
const VIEW:&str=include_str!("../../../📋️queue-view/🧬️schema/🔣️.json");
static ARGUMENTS:LazyLock<Value>=LazyLock::new(||serde_json::from_str::<Value>(VIEW).unwrap()["definitions"]["Policy"]["const"].take());

#[path="📜️task-log/🦀️.rs"]
pub mod task_log;

/// 📍 Checks that the checkout and executable use the same fingerprint and normalization rules.
pub fn supports(root:&Path)->bool{
    [(SCHEDULER,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🗓️scheduler/🧬️schema/🔣️.json"),(VIEW,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📋️queue-view/🧬️schema/🔣️.json")].iter()
        .all(|(document,path)|fs::read(root.join(path)).is_ok_and(|bytes|bytes==document.as_bytes()))
}

fn includes(values:&Value,name:&str)->bool{
    values.as_array().expect("scheduler policy strings").iter().any(|value|value==name)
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
}
