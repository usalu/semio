//! 🔏️ Identifies an exact typecheck selection and its owned cache paths.

use semio_framework_hash::sha256_hex;
use serde_json::{json,Value};
use std::path::{Path,PathBuf};
use std::sync::LazyLock;

pub(super) const SCHEMA:&str=include_str!("🔣️.json");
static CONTRACT:LazyLock<Value>=LazyLock::new(||serde_json::from_str(SCHEMA).expect("typecheck configuration layout"));

fn rule(key:&str)->&'static Value{&CONTRACT["definitions"]["Layout"]["const"][key]}

pub(super) fn variant(project:&Value,files:&[&str],type_roots:&str,paths:&Value)->String{
    let mut aliases=paths.as_object().into_iter().flatten().collect::<Vec<_>>();
    aliases.sort_unstable_by(|(left,_),(right,_)|left.encode_utf16().cmp(right.encode_utf16()));
    let record=json!([rule("version"),project["tsconfig"],files,type_roots,aliases]);
    let digest=sha256_hex(record.to_string().as_bytes());
    digest[..rule("identifierCharacters").as_u64().unwrap() as usize].to_owned()
}

pub(super) fn config(cache:&Path,project:&str,selection:&str)->PathBuf{
    cache.join(format!("{project}-{selection}{}",rule("configurationSuffix").as_str().unwrap()))
}

pub(super) fn incremental(cache:&Path,project:&str,selection:&str)->PathBuf{
    cache.join(format!("{project}-{selection}{}",rule("buildInfoSuffix").as_str().unwrap()))
}

pub(super) fn attempt(cache:&Path,identifier:&str)->PathBuf{
    cache.join(format!("{}{identifier}{}",rule("attemptPrefix").as_str().unwrap(),rule("buildInfoSuffix").as_str().unwrap()))
}

#[test]
fn selection_fingerprints_match_neutral_vectors(){
    let vectors:Value=serde_json::from_str(include_str!("🧪️tests/🔣️.json")).unwrap();
    let type_roots=vectors["typeRoots"].as_str().unwrap();
    for row in vectors["selections"].as_array().unwrap(){
        let files=[row["file"].as_str().unwrap()];
        assert_eq!(variant(&vectors["project"],&files,type_roots,&row["aliases"]),row["fingerprint"].as_str().unwrap());
    }
}
