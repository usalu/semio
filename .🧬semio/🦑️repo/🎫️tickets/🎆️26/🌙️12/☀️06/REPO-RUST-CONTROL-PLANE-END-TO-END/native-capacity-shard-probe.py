"""🧩 Compare complete shard history against Python JSON and exercise the exact native image gate."""
import json
import os
from pathlib import Path
import re
import subprocess
import sys
import tempfile

ticket = Path(__file__).parent
rows = json.loads((ticket / "native-capacity-shard-vectors.json").read_text())
physical, schema = map(Path, sys.argv[1:3])
policy_path = physical.parent.parent / "🧹️disk-watermark" / "🔣️.json"
watermark = json.loads(policy_path.read_bytes())
emergency = watermark["admission"]["hostEmergencyBytes"]
contract = json.loads(schema.read_bytes())["definitions"]
bounds = contract["Protocol"]["const"]


def oracle(text):
    if not text:
        return "base"
    if not text.endswith("\n"):
        return "retained"
    lines = [line for line in text.split("\n") if line]
    if len(lines) > bounds["maximumLedgerEvents"]:
        return "retained"
    live = {}
    try:
        for line in lines:
            if len(line.encode()) >= bounds["maximumLedgerLineBytes"]:
                return "retained"
            event = json.loads(line)
            rule = next(rule for rule in contract["Event"]["oneOf"]
                        if rule["properties"]["type"]["const"] == event["type"])
            if set(event) != set(rule["required"]):
                return "retained"
            for key, value in event.items():
                policy = rule["properties"][key]
                if "pattern" in policy and not re.fullmatch(policy["pattern"], value):
                    return "retained"
                if "minimum" in policy and (type(value) is not int or value < policy["minimum"]):
                    return "retained"
                if "maximum" in policy and value > policy["maximum"]:
                    return "retained"
                if "minLength" in policy and not policy["minLength"] <= len(value) <= policy["maxLength"]:
                    return "retained"
            id = event["id"]
            match event["type"]:
                case "born":
                    if live.setdefault(id, event["key"]) != event["key"]:
                        return "retained"
                case "retired":
                    del live[id]
                case "grown" | "shrunk":
                    if id not in live:
                        return "retained"
    except (KeyError, StopIteration, ValueError, TypeError):
        return "retained"
    return "live" if live else "base"


records = {row["id"]: row["record"] for row in rows["ledger"]}
for row in rows["ledger"]:
    assert oracle(row["record"]) == row["status"], row
for row in rows["race"]:
    predicted = oracle(records[row["initial"]]) in {"base", "live"} and row["during"] == "stable"
    assert predicted == row["expect"], row

def image_hard(size):
    alignment = watermark["alignBytes"]
    rule = watermark["images"]["hard"]
    return min(rule["bytes"], max(alignment, size * rule["percent"] // (100 * alignment) * alignment))


for row in rows["fixedSharded"]:
    expected = (row["hostApfs"] and not row["authoredOverride"] and row["mountBytes"] > 0
                and row["hostFree"] >= min(row["hostHard"], emergency)
                and min(row["mountBytes"], row["mountFree"]) >= image_hard(row["mountBytes"]))
    assert expected == row["accept"], row


if len(sys.argv) == 9 and sys.argv[7] == "--live-retired-journal":
    live = Path(sys.argv[8])
    text = live.read_bytes().decode("utf-8")
    assert oracle(text) == "base"
    assert live.parent.stat().st_dev != (live.parent / "m").stat().st_dev
    assert (live.parent / "fixed.dmg").is_file()
    rows["ledger"].append({"id": "live-physical-readonly", "record": text, "baseOnly": True, "status": "base"})
    records["live-physical-readonly"] = text
    rows["race"].append({"id": "live-physical-readonly", "initial": "live-physical-readonly",
                         "during": "stable", "expect": True})

if os.environ.get("SEMIO_VECTORS_ONLY") == "1":
    print(f'{len(rows["ledger"])} journal, {len(rows["race"])} ingress and {len(rows["fixedSharded"])} sharded threshold cases matched Python')
    raise SystemExit(0)



def literal(text):
    return json.dumps(text, ensure_ascii=False)


def boolean(value):
    return str(value).lower()


disk = physical.read_text()
image = disk[disk.index("    fn image("):disk.index("    pub(super) fn supports(")]
image_policy = disk[disk.index("struct ImageMeasure"):disk.index("pub(super) struct Scope")]
image_policy_checks = []
for row in rows["fixedSharded"]:
    size,free = row["mountBytes"],row["mountFree"]
    default = boolean(not row["authoredOverride"])
    volume = f"Volume{{name:String::new(),free:{min(size, free)},minimum:{image_hard(size)}}}"
    host = f'Volume{{name:String::new(),free:{row["hostFree"]},minimum:{row["hostHard"]}}}'
    observed = f"({size}u64!=0 && sharded_host_minimum(&{host},&{volume},{emergency},{boolean(row['hostApfs'])},{default}).is_ok())"
    image_policy_checks.append(f'assert_eq!({observed},{boolean(row["accept"])},{literal(row["id"])});')

race_vectors = []
for row in rows["race"]:
    data = records[row["initial"]]
    record = "None" if data is None else "Some(" + literal(data) + ")"
    race_vectors.append(f'({literal(row["id"])},{record},{literal(row["during"])},{boolean(row["expect"])},{boolean(row.get("sharded", False))})')
def journal_state(row):
    return {"base": "Some(false)", "live": "Some(true)", "retained": "None"}[row["status"]]

checks = []
for row in rows["ledger"]:
    if row["record"] is not None:
        checks.append(f'assert_eq!(shard_history::complete_snapshot_has_live({literal(row["record"])}.as_bytes(),&||false),{journal_state(row)},{literal(row["id"])});')

harness = r"""
use std::{cell::{Cell, RefCell},io,path::{Path,PathBuf}};
use serde_json::Value;
use semio_framework_native_image_shard_growth as shard_history;
thread_local! {
    static LEDGER: RefCell<Option<(Vec<u8>, EntryFacts)>> = const { RefCell::new(None) };
    static DURING: Cell<&'static str> = const { Cell::new("stable") };
    static CANCELLED: Cell<bool> = const { Cell::new(false) };
}
#[derive(Clone,Debug,PartialEq)]
struct EntryFacts(u64);
impl EntryFacts { fn byte_length(&self)->u64 { 100 } }
struct Workspace(PathBuf);
impl Workspace {
    fn new(path:&Path)->Result<Self,()> { Ok(Self(path.into())) }
    fn root_identity(&self)->Result<(u64,u64),()> { Ok(if self.0.ends_with("m") {(2,1)} else {(1,1)}) }
    fn with_indexed_entry<T>(&self,_:&str,_:u64,cancelled:&dyn Fn()->bool,read:impl FnOnce(&EntryFacts)->T)->Result<T,()> {
        if cancelled(){return Err(());}
        Ok(read(&EntryFacts(1)))
    }
    fn observe_owned_file_bytes(&self,_:&str,maximum:u64,device:Option<u64>,cancelled:&dyn Fn()->bool,read:&mut dyn FnMut(&[u8]))->Result<Option<EntryFacts>,()> {
        assert_eq!(device,Some(1));
        if cancelled(){return Err(());}
        LEDGER.with_borrow(|slot| {
            let Some((bytes,facts))=slot.as_ref() else { return Ok(None); };
            if bytes.len() as u64>maximum{return Err(());}
            read(bytes);
            Ok(Some(facts.clone()))
        })
    }
    fn entry_facts(&self,_:&str,cancelled:&dyn Fn()->bool)->Result<Option<EntryFacts>,()> {
        if cancelled(){return Err(());}
        Ok(LEDGER.with_borrow(|slot|slot.as_ref().map(|(_,facts)|facts.clone())))
    }
}
fn absent(path:&Path)->bool{
    if path.ends_with("shards.jsonl") { return LEDGER.with_borrow(Option::is_none); }
    path.ends_with("fixed.dir")
}
fn read_limit()->usize{65_536}
struct Space{available_bytes:u64,total_bytes:u64}
#[cfg(target_os="macos")]
fn apfs_mount_space(_: &Path)->Result<Option<Space>,io::Error>{
    if DURING.get()=="unknown" {return Ok(None);}
    change_ledger();
    Ok(Some(Space{available_bytes:102,total_bytes:90}))
}
fn change_ledger(){
    match DURING.get() {
        "born"|"replace" => LEDGER.with_borrow_mut(|slot|{
            let mut bytes=slot.take().map_or_else(Vec::new,|(bytes,_)|bytes);
            if DURING.get()=="born" {
                bytes.extend_from_slice(br#"{"type":"born","id":"q003","key":"q003","root":0,"path":"u/l/q003","capacityBytes":6442450944,"atMs":3}"#);
                bytes.push(b'\n');
            }
            *slot=Some((bytes,EntryFacts(2)));
        }),
        "remove" => LEDGER.with_borrow_mut(|slot|*slot=None),
        "cancel" => CANCELLED.set(true),
        _=>{},
    }
}
fn volume(_: &Path)->Result<Space,io::Error>{
    change_ledger();
    Ok(Space{available_bytes:102,total_bytes:100})
}
struct Volume { name:String,free:u64,minimum:u64 }
""" + image_policy + r"""
fn hard_mark(_: &str,size:u64,image:bool,_:Option<&Value>)->u64{assert!(image);size/2}
fn platform()->&'static str{"darwin"}
struct Scope{image:PathBuf,mount:String,anchor:String,shards:String,backing:String,shard_schema_matches:bool}
#[cfg(target_os="linux")]
struct DirectorySpace{attached:bool,free_bytes:u64,declared_bytes:u64}
impl Scope{
#[cfg(target_os="linux")]
fn declared(&self,_:&Path,_:&dyn Fn()->bool,_:&mut dyn FnMut(u64))->Result<DirectorySpace,()>{unreachable!()}
""" + image + r"""
}
fn main(){
""" + "\n".join(checks + image_policy_checks) + r"""
    let cases=[
""" + ",\n".join(race_vectors) + r"""
    ];
    for (id,record,during,expected,sharded) in cases {
        LEDGER.with_borrow_mut(|slot|*slot=record.map(|value|(value.as_bytes().to_vec(),EntryFacts(1))));
        DURING.set(during);
        CANCELLED.set(false);
        let scope=Scope{image:"root".into(),mount:"m".into(),anchor:"fixed.dir".into(),shards:"shards.jsonl".into(),backing:"fixed.dmg".into(),shard_schema_matches:during!="schema"};
        let result=scope.image(&Value::Null,&||CANCELLED.get(),&mut |_|{}).ok().flatten();
        let wanted=if sharded { (expected && cfg!(target_os="macos")).then(||("image rust".to_owned(),90,45,true)) }
            else{expected.then(||("image rust".to_owned(),100,50,false))};
        assert_eq!(result.map(|row|(row.volume.name,row.volume.free,row.volume.minimum,row.sharded)),wanted,"{id}");
        println!("{id}: {expected}");
    }
}
"""
generated = ticket / "🗑️generated"
generated.mkdir(exist_ok=True)
if len(sys.argv) != 7 and not (len(sys.argv) == 9 and sys.argv[7] == "--live-retired-journal"):
    raise SystemExit("Pass physical gate, schema, release archives, serde JSON archive, shard-growth archive and pinned rustc.")
cache, serde_json, growth, rustc = (Path(arg).resolve(strict=True) for arg in sys.argv[3:7])
externs = []
for name, archive in (("serde_json", serde_json), ("semio_framework_native_image_shard_growth", growth)):
    metadata = archive.with_suffix(".rmeta")
    assert archive.is_relative_to(cache) and metadata.is_file()
    for artifact in (metadata, archive):
        externs.extend(("--extern", f"{name}={artifact}"))
with tempfile.TemporaryDirectory(prefix="shard-select-", dir=generated) as scratch:
    work = Path(scratch)
    for artifact in cache.glob("*/*/out/*"):
        if artifact.suffix in (".rlib", ".rmeta", ".dylib", ".so", ".dll"):
            link = work / artifact.name
            if not link.exists():
                link.symlink_to(artifact)
    executable = work / ("probe.exe" if os.name == "nt" else "probe")
    environment, linkage = {**os.environ}, []
    if sys.platform == "darwin":
        rust_lld = rustc.parent.parent / "lib/rustlib/aarch64-apple-darwin/bin/rust-lld"
        environment["SDKROOT"] = "/Library/Developer/CommandLineTools/SDKs/MacOSX26.5.sdk"
        linkage = ["-Zunstable-options", "-Clinker-flavor=darwin-lld", f"-Clinker={rust_lld}"]
    subprocess.run([rustc, "--edition=2021", "-A", "dead_code", "-L", f"dependency={work}",
                    *linkage, *externs, "-", "-o", executable],
                   input=harness,text=True,check=True,env=environment)
    subprocess.run([executable],check=True)
print(f'{len(rows["ledger"])} ledger rows and {len(rows["race"])} physical ingress rows and {len(rows["fixedSharded"])} sharded host checks matched')
