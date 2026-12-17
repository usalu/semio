from pathlib import Path
import json
import os
import sqlite3
import subprocess
import sys
import tempfile

ticket = Path(__file__).resolve().parent
dashboard = Path("🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard").resolve()
fixture = dashboard / "🧪️tests/🧫️fixtures/📼️replay/replay-read-buffer-sizing.json"
if "--sqlite" in sys.argv:
    cases = json.loads(fixture.read_text(encoding="utf-8"))
    sql = """
    WITH shape AS (SELECT json_extract(:entry,'$.idleSessions') AS idle,
      json_extract(:entry,'$.mode') AS mode,json_extract(:entry,'$.bytes') AS size,
      json_extract(:entry,'$.turns') AS turns
    ), result AS (
      SELECT (idle+(mode<>'idle'))*turns AS reads,
       CASE WHEN mode IN ('idle','lost') THEN 0 ELSE min(size,turns*32768) END AS served
      FROM shape
    )
    SELECT reads,0,served,(served+32767)/32768,served FROM result
    """
    with sqlite3.connect(":memory:") as db:
        for case in cases:
            got=list(db.execute(sql,{"entry":json.dumps(case)}).fetchone())
            assert got==case["expected"],(case["case"],got)
    print(f"SQLite verified {len(cases)} replay demand traces.")
    raise SystemExit(0)

s=(dashboard/"🌀️daemon/👥️clients/🦀️.rs").read_text(encoding="utf-8")
first=s.index("#[derive(Debug, Clone, Copy, PartialEq, Eq)]")
phases=s[first:s.index("enum OutboundFrame",first)]
begin=s.index("    fn next_frame(")
tail="\n        Ok(None)\n    }"
next_frame=s[begin:s.index(tail,begin)+len(tail)]
chunk=next(line for line in s.splitlines() if line.startswith("pub const CHUNK_BYTES:"))
s=(dashboard/"🌀️daemon/📼️replay/🦀️.rs").read_text(encoding="utf-8")
first=s.index("    pub fn read(&mut self, offset:")
read=s[first:s.index("    /// 🔚 The last",first)]
read=read.replace("pub fn read(","fn source_read(",1)
segment=next(line for line in s.splitlines() if line.startswith("pub const SEGMENT_BYTES:"))
rust=r'''
#![allow(dead_code)]
use serde_json::{json,Value};
use std::cell::Cell;
use std::collections::{BTreeMap,VecDeque};
use std::fs::File;
use std::io::{self,Read,Seek,SeekFrom};
use std::path::{Path,PathBuf};

thread_local! { static COUNTS:Cell<[usize;3]>=const { Cell::new([0;3]) }; }
LIVE_LIMITS
LIVE_PHASES
enum Fetch { Current,Data,Lost }
struct SessionLog {
    end:u64,hot:bool,ring_start:u64,ring:VecDeque<u8>,reader:Option<(u64,File)>,
    may_open_path:bool,directory:PathBuf,stem:String,
}
impl SessionLog {
    fn end(&self)->u64 { self.end }
    fn replay(&mut self)->(u64,Vec<u8>,bool) { (0,Vec::new(),false) }
    fn flush(&mut self) {}
    fn read(&mut self,offset:u64,limit:usize,output:&mut Vec<u8>)->Fetch {
        let before=output.capacity();
        let reply=self.source_read(offset,limit,output);
        let [calls,a,b]=COUNTS.get();
        COUNTS.set([calls+1,a+before,b+output.capacity()]);
        reply
    }
LIVE_READ
}
fn segment_path(directory:&Path,stem:&str,segment:u64)->PathBuf { directory.join(format!("{stem}-{segment}")) }
enum ServerMsg { ReplayStart{session_id:String,truncated:bool}, ReplayComplete{session_id:Option<String>} }
enum OutboundFrame { Owned(Vec<u8>) }
mod ipc {
    use super::{io,ServerMsg};
    pub const KIND_OUTPUT:u8=1;
    pub fn control_frame(_:&ServerMsg)->io::Result<Vec<u8>> { panic!("unexpected replay control") }
    pub fn chunk_frame(_kind:u8,_id:&str,data:&[u8])->io::Result<Vec<u8>> { Ok(data.to_vec()) }
}
trait Outputs { fn log(&mut self,id:&str)->Option<&mut SessionLog>; }
struct Source(BTreeMap<String,SessionLog>);
impl Outputs for Source { fn log(&mut self,id:&str)->Option<&mut SessionLog> { self.0.get_mut(id) } }
struct Client { subs:BTreeMap<String,Sub>,control:VecDeque<OutboundFrame>,rotation:usize,replaying_all:bool }
impl Client {
LIVE_NEXT
}
fn session(directory:&Path)->SessionLog {
    SessionLog{end:0,hot:true,ring_start:0,ring:VecDeque::new(),reader:None,may_open_path:false,
       directory:directory.to_path_buf(),stem:"synthetic".into()}
}

#[test]
fn the_exact_replay_reader_only_allocates_for_available_bytes() {
    let path=std::env::var("SEMIO_DASHBOARD_REPLAY_READ_FIXTURE").unwrap();
    let scratch=PathBuf::from(std::env::var("SEMIO_DASHBOARD_REPLAY_READ_SCRATCH").unwrap());
    let cases:Value=serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap();
    let mut divergence=Vec::new();
    for case in cases.as_array().unwrap() {
        let get=|key:&str|case[key].as_u64().unwrap() as usize;
        let mode=case["mode"].as_str().unwrap();
        let payload:Vec<u8>=(0..get("bytes")).map(|index|(index%251) as u8).collect();
        let mut client=Client{subs:BTreeMap::new(),control:VecDeque::new(),rotation:0,replaying_all:false};
        let mut source=Source(BTreeMap::new());
        let idle=get("idleSessions");
        for index in 0..idle+usize::from(mode!="idle") {
            let id=format!("task-{index:04}");
            let mut log=session(&scratch);
            if index==idle {
                log.end=payload.len() as u64;
                match mode {
                    "hot"=>log.ring.extend(payload.iter().copied()),
                    "wrapped"=>{
                        let mut ring=VecDeque::with_capacity(payload.len()*2);
                        let split=payload.len()/2;
                        let pad=ring.capacity()-split;
                        ring.extend(std::iter::repeat_n(0,pad));
                        ring.extend(payload[..split].iter().copied());
                        for _ in 0..pad { ring.pop_front(); }
                        ring.extend(payload[split..].iter().copied());
                        assert!(!ring.as_slices().1.is_empty());
                        log.ring=ring;
                    }
                    "archive"=>{
                        let file=scratch.join("segment");
                        std::fs::write(&file,&payload).unwrap();
                        log.hot=false;
                        log.reader=Some((0,File::open(file).unwrap()));
                    }
                    "lost"=>log.hot=false,
                    invalid=>panic!("invalid source {invalid}"),
                }
            }
            client.subs.insert(id.clone(),Sub{cursor:0,phase:Phase::Live,truncated:false,preamble:Vec::new()});
            source.0.insert(id,log);
        }
        let mut served=Vec::new();
        let mut frames=0;
        COUNTS.set([0;3]);
        for _ in 0..get("turns") {
            if let Some(bytes)=client.next_frame(&mut source).unwrap() {
                served.extend(bytes);
                frames+=1;
            }
        }
        assert_eq!(served,&payload[..served.len()]);
        let [reads,reserved_before,reserved_after]=COUNTS.get();
        let got=json!([reads,reserved_before,reserved_after,frames,served.len()]);
        println!("{} reads={reads} reserved_before={reserved_before} reserved_after={reserved_after}",case["case"]);
        if got!=case["expected"] {
            divergence.push(format!("{} expected {}, got {got}",case["case"],case["expected"]));
        }
    }
    assert!(divergence.is_empty(),"{}",divergence.join("\n"));
}
'''.replace("LIVE_LIMITS",chunk+"\n"+segment).replace("LIVE_PHASES",phases).replace("LIVE_READ",read).replace("LIVE_NEXT",next_frame)
archive = ticket / "🗑️generated/ia-U7YPEZ/files"
toolchain = Path.home() / ".rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin"
linker = toolchain / "lib/rustlib/aarch64-apple-darwin/bin/rust-lld"
with tempfile.TemporaryDirectory(prefix="read-buffer-", dir=ticket / "🗑️generated") as scratch:
    path = Path(scratch) / "probe"
    args = [
        str(toolchain / "bin/rustc"), "--edition=2021", "--test",
        "-Zunstable-options", "-Clinker-flavor=darwin-lld", f"-Clinker={linker}",
        f"-Ldependency={archive}", "-o", str(path), "-",
        *[f"--extern=serde_json={archive}/libserde_json-456b6909a53a04c5.{suffix}" for suffix in ("rlib","rmeta")],
    ]
    env = {**os.environ,"SDKROOT":"/Library/Developer/CommandLineTools/SDKs/MacOSX26.5.sdk","SEMIO_DASHBOARD_REPLAY_READ_FIXTURE":str(fixture),"SEMIO_DASHBOARD_REPLAY_READ_SCRATCH":scratch}
    subprocess.run(args,input=rust,text=True,env=env,check=True)
    raise SystemExit(subprocess.run([path,"--nocapture"],env=env,check=False).returncode)
