from pathlib import Path
from hashlib import sha256
import json
ticket=Path(__file__).parent
stage=ticket/"🗑️generated"/"cargo-target-evidence-rust"
stage.mkdir(parents=True,exist_ok=True)
prior=ticket/"🗑️generated"/"cargo-target-evidence"
previous=json.loads((prior/"stage.json").read_text())
ts=(prior/"target.ts").read_bytes()
assert sha256(ts).hexdigest()==next(v["sha256"] for k,v in previous["candidates"].items() if k.endswith("/🎯️target-evidence/🟦️.ts"))
base=Path(next(k for k in previous["candidates"] if k.endswith("/🎯️target-evidence/🟦️.ts"))).parent
rust_path=base/"🦀️.rs"
fixture_path=base/"🧪️tests"/"🔣️.json"
assert not rust_path.exists() and not fixture_path.exists()
key=["path+file:///work/pkg#p@1.2.3","test","mounted_store","wasm32-wasip2","test","c"*64,16,"off","/work/pkg/tests/☃.rs"]
second=key.copy();second[3]="host"
third=key.copy();third[2]="packet-original"
compact=lambda x:json.dumps(x,ensure_ascii=False,separators=(",",":"))
record=lambda k,n:compact({"version":1,"identity":k,"megabytes":n})
fourth=key.copy();fourth[0]='quote"slash\\line\n☃';fourth[6]=None;fourth[7]=None
cases=[
 {"name":"same-key-maximum","key":key,"entries":[{"name":"11111111-1111-4111-8111-111111111111.json","content":record(key,112)},{"name":"22222222-2222-4222-8222-222222222222.json","content":record(key,900)},{"name":"33333333-3333-4333-8333-333333333333.json","content":record(second,9000)},{"name":"44444444-4444-4444-8444-444444444444.json","content":"{"},{"name":"not-a-record.json","content":record(key,99999)}],"expected":900},
 {"name":"other-target-no-record","key":second,"entries":[],"expected":None},
 {"name":"invalid-numeric-and-partial","key":third,"entries":[{"name":"aaaaaaaa-aaaa-4aaa-8aaa-aaaaaaaaaaaa.json","content":record(third,0)},{"name":"bbbbbbbb-bbbb-4bbb-8bbb-bbbbbbbbbbbb.json","content":record(third,9007199254740992)},{"name":"cccccccc-cccc-4ccc-8ccc-cccccccccccc.json","content":compact({"version":1,"identity":third,"megabytes":"22"})},{"name":"dddddddd-dddd-4ddd-8ddd-dddddddddddd.json","content":record(third,24)},{"name":"eeeeeeee-eeee-4eee-8eee-eeeeeeeeeeee.json","content":"x"*16385}],"expected":24}
,
 {"name":"escaped-and-null-key","key":fourth,"entries":[{"name":"ffffffff-ffff-4fff-8fff-ffffffffffff.json","content":record(fourth,33)}],"expected":33}
]
for case in cases:
 case["canonical"]=compact(case["key"])
 case["hash"]=sha256(case["canonical"].encode()).hexdigest()
fixture=json.dumps({"cases":cases},ensure_ascii=False,indent=2)+"\n"
rust='''//! 🎯 Reads immutable Cargo target peak evidence without changing admission.
use serde_json::{json, Value};
use std::path::Path;

const MAX_SAFE_INTEGER: f64 = 9_007_199_254_740_991.0;

/// 🧾 A target identity in the exact order shared with the portable writer.
#[derive(Clone, Debug)]
pub struct CargoTargetEvidenceKey<'a> {
    pub package_id: &'a str,
    pub target_name: &'a str,
    pub target_triple: &'a str,
    pub profile: &'a str,
    pub configuration_sha256: &'a str,
    pub codegen_units: Option<u32>,
    pub lto: Option<&'a str>,
    pub source: &'a str,
}

impl CargoTargetEvidenceKey<'_> {
    /// 🔤 Serializes the identity as compact UTF-8 JSON for SHA-256.
    pub fn canonical(&self) -> String {
        json!([self.package_id,"test",self.target_name,self.target_triple,self.profile,self.configuration_sha256,self.codegen_units,self.lto,self.source]).to_string()
    }
}

fn valid_name(name: &str) -> bool {
    name.strip_suffix(".json").is_some_and(|stem| stem.len()==36 && stem.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b) || b==b'-'))
}

fn safe_integer(value: &Value) -> Option<u64> {
    let n=value.as_f64()?;
    (n.is_finite() && n.fract()==0.0 && n>0.0 && n<=MAX_SAFE_INTEGER).then_some(n as u64)
}

fn same_identity(value: &Value, expected: &Value) -> bool {
    let (Some(a),Some(b))=(value.as_array(),expected.as_array()) else{return false};
    a.len()==b.len() && a.iter().zip(b).all(|(left,right)| {
        if let (Some(x),Some(y))=(left.as_f64(),right.as_f64()) {x==y} else {left==right}
    })
}

/// 🏔 Returns the largest valid record for this exact target identity; sha256 returns lowercase hex.
pub fn read_cargo_target_peak(directory:&Path,key:&CargoTargetEvidenceKey<'_>,sha256:impl Fn(&[u8])->String)->Option<u64> {
    let canonical=key.canonical();
    let expected:Value=serde_json::from_str(&canonical).ok()?;
    let hash=sha256(canonical.as_bytes());
    if hash.len()!=64 || !hash.bytes().all(|b|b.is_ascii_digit()||(b'a'..=b'f').contains(&b)){return None;}
    let entries=std::fs::read_dir(directory.join("cargo-target-peaks-v1").join(hash)).ok()?;
    entries.flatten().filter_map(|entry| {
        let name=entry.file_name();
        if !valid_name(name.to_str()?) {return None;}
        let text=std::fs::read_to_string(entry.path()).ok()?;
        if text.encode_utf16().count()>16384 {return None;}
        let row:Value=serde_json::from_str(&text).ok()?;
        if row.get("version")?.as_f64()!=Some(1.0) || !same_identity(row.get("identity")?,&expected) {return None;}
        safe_integer(row.get("megabytes")?)
    }).max()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn reads_portable_immutable_corpus() {
        let fixture:Value=serde_json::from_str(include_str!("🧪️tests/🔣️.json")).unwrap();
        for row in fixture["cases"].as_array().unwrap() {
            let identity=row["key"].as_array().unwrap();
            let text=|i:usize|identity[i].as_str().unwrap();
            let key=CargoTargetEvidenceKey{package_id:text(0),target_name:text(2),target_triple:text(3),profile:text(4),configuration_sha256:text(5),codegen_units:identity[6].as_u64().map(|n|n as u32),lto:identity[7].as_str(),source:text(8)};
            assert_eq!(key.canonical(),row["canonical"].as_str().unwrap());
            let root=std::path::PathBuf::from(std::env::var_os("SEMIO_TARGET_PEAK_TEST_ROOT").expect("ticket generated directory")).join(format!("target-peak-{}-{}",std::process::id(),row["name"].as_str().unwrap()));
            let folder=root.join("cargo-target-peaks-v1").join(row["hash"].as_str().unwrap());
            std::fs::create_dir_all(&folder).unwrap();
            for entry in row["entries"].as_array().unwrap() {std::fs::write(folder.join(entry["name"].as_str().unwrap()),entry["content"].as_str().unwrap()).unwrap();}
            let actual=read_cargo_target_peak(&root,&key,|bytes|{assert_eq!(bytes,row["canonical"].as_str().unwrap().as_bytes());row["hash"].as_str().unwrap().to_string()});
            assert_eq!(actual,row["expected"].as_u64(),"{}",row["name"]);
            std::fs::remove_dir_all(root).unwrap();
        }
    }
}
'''
(stage/"reader.rs").write_text(rust)
(stage/"cases.json").write_text(fixture)
manifest={"bases":previous["bases"],"priorCandidates":previous["candidates"],"newPaths":[str(rust_path),str(fixture_path)],"candidates":{str(rust_path):{"file":"reader.rs","sha256":sha256(rust.encode()).hexdigest()},str(fixture_path):{"file":"cases.json","sha256":sha256(fixture.encode()).hexdigest()}}}
(stage/"stage.json").write_text(json.dumps(manifest,ensure_ascii=False,indent=2)+"\n")
print(stage)
