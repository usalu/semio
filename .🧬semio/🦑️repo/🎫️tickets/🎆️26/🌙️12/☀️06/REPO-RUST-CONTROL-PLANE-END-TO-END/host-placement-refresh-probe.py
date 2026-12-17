"""🧪 Exercise actual host-disk retry and verdict functions with deterministic lane ports."""
from pathlib import Path
import json
import os
import sqlite3
import subprocess
import tempfile

root = Path("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🦀️cargo/🛤️native/🛤️lanes")
source = (root / "🦀️.rs").read_text()
fixture = json.loads((root / "🧪️tests/🧫️fixtures/host-placement-refresh.json").read_text())
scratch = Path(__file__).resolve().parent / "🗑️generated"
scratch.mkdir(exist_ok=True)
db = sqlite3.connect(":memory:")
cases = []
for case in fixture["cases"]:
    demand = fixture["wantedBytes"] + fixture["floorBytes"]
    predicted = [db.execute(
        """select case when ? > ? or ? > ? + ? then 'refuse'
         when ? > ? then 'wait' else 'place' end""",
        (fixture["wantedBytes"], fixture["capacityBytes"], demand, free,
         fixture["heldBytes"], demand, free)
    ).fetchone()[0] for free in case["freeBytes"]]
    assert predicted == case["verdicts"], case
    cases.append(
        f'check(&root,{json.dumps(case["id"])},&{case["freeBytes"]},'
        f'&{json.dumps(case.get("publication", [True] * len(case["freeBytes"])))},'
        f'{json.dumps(case["outcome"])});'
    )

def item(begin, end):
    """🔍 Select a named implementation verbatim from the production file."""
    return source[source.index(begin):source.index(end, source.index(begin))]

fixture_port = f"""
const FLOOR:u64={fixture["floorBytes"]};
const CAPACITY:u64={fixture["capacityBytes"]};
const WANTED:u64={fixture["wantedBytes"]};
const HELD:u64={fixture["heldBytes"]};
"""
ports = r'''
use std::{cell::Cell, collections::BTreeSet, path::{Path,PathBuf}, time::Duration};
struct Number(u64);
impl Number { fn as_u64(&self)->Option<u64> {Some(self.0)} fn as_str(&self)->Option<&str> {Some("p")} }
struct Policy;
impl Policy { fn as_str(&self)->Option<&str> {Some("catalog")} }
static POLICY:Policy=Policy;
impl std::ops::Index<&str> for Policy {type Output=Policy;fn index(&self,_:&str)->&Policy{self}}
fn policy()->&'static Policy {&POLICY}
fn layout(_: &str)->&str {"lanes"}
fn protocol(k:&str)->Number {Number(if k=="waitBackoffBasisPoints" {10000} else {1})}
fn rule(_: &str)->u64 {0}
fn now_ms()->u64 {0}
fn crate_key(_: &[String])->String {String::new()}
fn workspace_key(_: &Path)->String {String::new()}
fn nonce()->String {"abcdef".into()}
struct PoolBounds {maximum_live_lanes:usize}
fn pool_bounds(_:u64)->PoolBounds{PoolBounds{maximum_live_lanes:32}}
struct PoolLane{held:bool,id:String}
impl Clone for PoolLane {fn clone(&self)->Self{Self{held:self.held,id:self.id.clone()}}}
fn read_pool(_: &Path,_:u64)->Vec<PoolLane>{vec![]}
fn bounded_pool(_: &[PoolLane])->Vec<PoolLane>{vec![]}
fn lane_holders(_: &Path,_:&[String])->String{String::new()}
struct Owner;
impl Owner {fn key(&self)->String{String::new()}}
struct Request{workspace:Option<String>,crate_key:String,owner:Option<String>,flavour:Option<String>,share:bool}
enum Choice{New,Busy(Option<String>),Warm(String),Kin(String),Lru(String)}
impl Choice{fn kind(&self)->&'static str {"new"}}
fn plan_acquire(_: &[PoolLane],_:&Request,_:&PoolBounds,_:&BTreeSet<String>)->Choice{Choice::New}
struct Claim;
impl Claim{fn release(self){}}
fn try_claim(_: &Path,_:&str,_:Option<Owner>)->Option<Claim>{Some(Claim)}
fn unwritable(_: &Path)->Option<String>{None}
struct Shed{said:Vec<String>}
fn reap_orphan_lanes(_: &Path,_:u64)->Shed{Shed{said:vec![]}}
fn enforce_workspace_cap(_: &Path,_:u64,_:&[String])->Shed{Shed{said:vec![]}}
struct Entered{paths:PathBuf}
fn enter_lane(root:&Path,id:&str,_:Option<&Owner>,_:Option<&[String]>,_:Option<&str>,_:Option<&Path>)->std::io::Result<Entered>{
    Ok(Entered{paths:root.join(id)})
}
struct PooledLane {
    paths:PathBuf, choice:String, entered:Entered, claim:Option<Claim>, root:PathBuf, bounds:PoolBounds,
    capacity_bytes:u64, flavour:Option<String>, crate_key:String, ledger:Option<PathBuf>, since_ms:u64,
}
struct HostDisk{free_bytes:u64,floor_bytes:u64}
struct Settle<'a>{
    root:&'a Path,bounds:&'a PoolBounds,capacity_bytes:u64,flavour:Option<&'a str>,crate_key:Option<&'a str>,
    ledger:Option<&'a Path>,host:Option<HostDisk>,
}
#[derive(Clone,Copy,PartialEq,Eq)]
enum Verdict{Place,Wait,Refuse}
#[derive(Default)]
struct Made{said:Option<String>,waiting:Option<()>,refused:Option<()>}
fn make_room(settle:&Settle<'_>,_:u64,_:&[String],placing:bool)->Made{
    if !placing {
        assert!(settle.host.is_none());
        return Made::default();
    }
    let disk=settle.host.as_ref().unwrap();
    match room_verdict(WANTED,HELD,0,settle.capacity_bytes,Some(disk.free_bytes),disk.floor_bytes) {
        Verdict::Place=>Made::default(),
        Verdict::Wait=>Made{said:Some("wait".into()),waiting:Some(()),refused:None},
        Verdict::Refuse=>Made{said:Some("refuse".into()),waiting:None,refused:Some(())},
    }
}
fn check(root:&Path,id:&str,free:&[u64],published:&[bool],outcome:&str){
    let reads=Cell::new(0);
    let prepares=Cell::new(0);
    let last_floor=Cell::new(None);
    let observe=||{
        let at=reads.get();
        reads.set(at+1);
        let publication=published[at].then_some(HostDisk{free_bytes:free[at],floor_bytes:FLOOR});
        host_disk_for_placement(&last_floor,publication,||Some(free[at]))
    };
    let request=Acquire{share:false,workspace:None,crates:&[],quota_bytes:CAPACITY,capacity_bytes:CAPACITY,
        ledger:None,owner:None,flavour:None,fresh:false,host:&observe};
    let mut take=|| acquire_pooled_lane_prepared(root,&request,&mut |_| prepares.set(prepares.get()+1),
        &||outcome=="cancelled" && reads.get()==free.len(),&mut |_|{});
    let result=take();
    let placed=match outcome {
        "placed"=>result.unwrap().is_some(),
        "retried"=>{
            assert_eq!(result.err().unwrap().kind(),std::io::ErrorKind::StorageFull,"{id}");
            assert_eq!(prepares.get(),0,"{id}");
            take().unwrap().is_some()
        }
        "refused"=>{
            assert_eq!(result.err().unwrap().kind(),std::io::ErrorKind::StorageFull,"{id}");
            false
        }
        "cancelled"=>{assert!(result.unwrap().is_none(),"{id}");false}
        _=>panic!("{id}")
    };
    assert_eq!(prepares.get(),usize::from(placed),"{id}");
    assert_eq!(reads.get(),free.len(),"{id}");
    println!("{id}: exact placement route matched the SQLite oracle");
}
'''
harness = "\n".join((
    "#![allow(dead_code, unused_mut)]", fixture_port, ports,
    item("pub fn room_verdict", "/// ⏳️ What a running lane"),
    item("pub fn host_disk_for_placement", "/// 💽️ The host disk by the publication file"),
    item("pub enum Report", "/// 🔐️ Takes a lane for one Cargo process"),
    item("pub fn acquire_pooled_lane_prepared", "/// 🌱️ The one environment entry"),
    "fn main(){let root=PathBuf::from(std::env::args_os().nth(1).unwrap());"
    + "\n".join(cases) + "}",
))
with tempfile.TemporaryDirectory(prefix="host-placement-refresh-", dir=scratch) as temporary:
    executable = Path(temporary) / ("probe.exe" if os.name == "nt" else "probe")
    subprocess.run(["repo", "tools", "exec", "--light", "rustc", "--", "--edition=2021", "-",
                    "-o", str(executable)], input=harness, text=True, check=True)
    subprocess.run([executable, Path(temporary) / "fixture"], check=True)
