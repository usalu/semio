from pathlib import Path
import json
import os
import sqlite3
import subprocess
import sys
import tempfile

ticket = Path(__file__).resolve().parent
dashboard = Path("🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard").resolve()
fixture = dashboard / "🧪️tests/🧫️fixtures/✉️ipc/shared-broadcast-payloads.json"
if "--sqlite" in sys.argv:
    cases = json.loads(fixture.read_text(encoding="utf-8"))
    sql = """
    WITH RECURSIVE arguments AS (
      SELECT json_extract(:entry,'$.views') AS views,json_extract(:entry,'$.privateReply') AS private,
      json_extract(:entry,'$.dropSlow') AS dropped
    ), sockets(id) AS (
      SELECT 1 UNION ALL SELECT id+1 FROM sockets,arguments WHERE id<views
    ), routes AS (
      SELECT id,'broadcast' AS packet FROM sockets
      UNION ALL SELECT 1,'private' FROM arguments WHERE private
    )
    SELECT count(distinct packet),count(distinct case when id<>2 then packet end),
      (SELECT views-dropped FROM arguments),1
    FROM routes
    """
    with sqlite3.connect(":memory:") as db:
        for case in cases:
            before,after,delivered,released=db.execute(sql,{"entry":json.dumps(case)}).fetchone()
            observed=[before,after,delivered,bool(released)]
            assert observed==case["expected"],(case["case"],observed)
    print(f"SQLite verified {len(cases)} immutable-payload delivery traces.")
    raise SystemExit(0)

s=(dashboard/"🌀️daemon/👥️clients/🦀️.rs").read_text(encoding="utf-8")
queue_type=""
if "enum OutboundFrame" in s:
    queue_type=s[s.index("enum OutboundFrame"):s.index("/// 🖥️ One attached view.")]
fields="\n".join(line for line in s.splitlines() if line.startswith(("    front:","    control:")))
limits="\n".join(line for line in s.splitlines() if line.startswith(("const PUMP_BYTES:","const CONTROL_FRAMES:")))
owned=s[s.index("    pub fn tell("):s.index("    /// 📃️ Queues the listing")]
pump=s[s.index("    pub fn pump("):s.index("    fn next_frame(")]
s=(dashboard/"🌀️daemon/🧠️supervisor/🦀️.rs").read_text(encoding="utf-8")
broadcast=s[s.index("    fn broadcast("):s.index("    fn handle(")]
s=(dashboard/"🌀️daemon/✉️ipc/🦀️.rs").read_text(encoding="utf-8")
encoder="\n".join(line for line in s.splitlines() if line.startswith(("pub const MAX_FRAME_BYTES:", "pub const KIND_CONTROL:")))
encoder+="\n"+s[s.index("fn frame_body_length("):s.index("/// 🧵️ One output or input frame")]

rust=r'''
#![allow(dead_code,unused_imports)]
use serde_json::{json,Value};

mod ipc {
use serde::Serialize;
LIVE_ENCODER
}
mod native {
use super::ipc;
use serde::Serialize;
use serde_json::{json,Value};
use std::collections::{BTreeMap,VecDeque};
use std::sync::Arc;
use std::io;

#[derive(Serialize)]
struct ServerMsg { text:String }
struct Stream { accepted:Vec<u8>,left:usize }
impl Stream {
    fn try_write(&mut self, data:&[u8])->io::Result<usize> {
        let amount=data.len().min(self.left);
        self.accepted.extend_from_slice(&data[..amount]);
        self.left-=amount;
        Ok(amount)
    }
}
pub trait Outputs { fn infos(&self)->Vec<ServerMsg>; }
struct NoLogs;
impl Outputs for NoLogs { fn infos(&self)->Vec<ServerMsg> { Vec::new() } }
LIVE_LIMITS
LIVE_QUEUE_TYPE
struct Client {
LIVE_FIELDS
    agent_jobs_frame:Option<Vec<u8>>, sent:usize, resync:bool, stream:Stream,
}
impl Client {
    fn new()->Self {
        Self{front:Default::default(),control:VecDeque::new(),agent_jobs_frame:None,sent:0,resync:false,
             stream:Stream{accepted:Vec::new(),left:usize::MAX}}
    }
    fn list(&mut self,_:Vec<ServerMsg>) {}
    fn next_frame(&mut self,_:&mut dyn Outputs)->io::Result<Option<Vec<u8>>> { Ok(None) }
LIVE_OWNED
LIVE_PUMP
}
struct Supervisor { clients:BTreeMap<u64,Client> }
impl Supervisor {
LIVE_BROADCAST
    fn pending_payloads(&self)->BTreeMap<usize,usize> {
        self.clients.values().flat_map(|client|{
            std::iter::once(&client.front[..]).chain(client.control.iter().map(|frame|&frame[..]))
        }).filter(|frame|!frame.is_empty()).map(|frame|(frame.as_ptr() as usize,frame.len())).collect()
    }
}
fn drain(client:&mut Client) {
    client.stream.left=usize::MAX;
    while client.pump(&mut NoLogs).unwrap() {}
}

#[test]
fn the_exact_broadcast_queues_share_bytes_without_sharing_send_cursors() {
    let path=std::env::var("SEMIO_DASHBOARD_SHARED_FRAME_FIXTURE").unwrap();
    let cases:Value=serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap();
    let mut divergence=Vec::new();
    for case in cases.as_array().unwrap() {
        let existing=case["views"].as_u64().unwrap();
        let mut daemon=Supervisor{clients:(1..=existing).map(|id|(id,Client::new())).collect()};
        let packet=ServerMsg{text:"x".repeat(case["payloadKiB"].as_u64().unwrap() as usize*1024)};
        let bytes=ipc::control_frame(&packet).unwrap();
        let private=ServerMsg{text:"private reply".into()};
        let private_reply=case["privateReply"].as_bool().unwrap();
        daemon.broadcast(&packet);
        if private_reply { daemon.clients.get_mut(&1).unwrap().tell(&private); }
        let allocations=daemon.pending_payloads();
        let before=allocations.len();
        println!("{} backed by {before} allocation(s) and {} bytes",case["case"],allocations.values().sum::<usize>());
        let slow=daemon.clients.get_mut(&1).unwrap();
        slow.stream.left=case["firstWriteBytes"].as_u64().unwrap() as usize;
        assert!(!slow.pump(&mut NoLogs).unwrap());
        assert_eq!(slow.stream.accepted,&bytes[..case["firstWriteBytes"].as_u64().unwrap() as usize]);
        if let Some(fast)=daemon.clients.get_mut(&2) { drain(fast); assert_eq!(fast.stream.accepted,bytes); }
        let after=daemon.pending_payloads().len();
        if case["dropSlow"].as_bool().unwrap() { daemon.clients.remove(&1); }
        for (id,client) in &mut daemon.clients {
            drain(client);
            if *id==1 && private_reply {
                let mut expected=bytes.clone();
                expected.extend(ipc::control_frame(&private).unwrap());
                assert_eq!(client.stream.accepted,expected);
            } else {
                assert_eq!(client.stream.accepted,bytes);
            }
        }
        let observed=json!([before,after,daemon.clients.len(),daemon.pending_payloads().is_empty()]);
        if observed!=case["expected"] {
            divergence.push(format!("{} expected {}, got {observed}",case["case"],case["expected"]));
        }
    }
    assert!(divergence.is_empty(),"{}",divergence.join("\n"));
}
}
'''.replace("LIVE_ENCODER",encoder).replace("LIVE_FIELDS",fields).replace("LIVE_LIMITS",limits)
rust=rust.replace("LIVE_OWNED",owned).replace("LIVE_PUMP",pump).replace("LIVE_BROADCAST",broadcast).replace("LIVE_QUEUE_TYPE",queue_type)
archive = ticket / "🗑️generated/ia-U7YPEZ/files"
toolchain = Path.home() / ".rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin"
linker = toolchain / "lib/rustlib/aarch64-apple-darwin/bin/rust-lld"
with tempfile.TemporaryDirectory(prefix="broadcast-shared-", dir=ticket / "🗑️generated") as scratch:
    path = Path(scratch) / "probe"
    args = [
        str(toolchain / "bin/rustc"), "--edition=2021", "--test",
        "-Zunstable-options", "-Clinker-flavor=darwin-lld", f"-Clinker={linker}",
        f"-Ldependency={archive}", "-o", str(path), "-",
        *[f"--extern=serde={archive}/libserde-840d814a47448221.{suffix}" for suffix in ("rlib","rmeta")],
        *[f"--extern=serde_json={archive}/libserde_json-456b6909a53a04c5.{suffix}" for suffix in ("rlib","rmeta")],
    ]
    env = {**os.environ,"SDKROOT":"/Library/Developer/CommandLineTools/SDKs/MacOSX26.5.sdk","SEMIO_DASHBOARD_SHARED_FRAME_FIXTURE":str(fixture)}
    subprocess.run(args,input=rust,text=True,env=env,check=True)
    raise SystemExit(subprocess.run([path,"--nocapture"],env=env,check=False).returncode)
