from pathlib import Path
import json
import os
import sqlite3
import subprocess
import sys
import tempfile

ticket = Path(__file__).resolve().parent
dashboard = Path("🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard").resolve()
fixture = dashboard / "🧪️tests/🧫️fixtures/📊️fleet/status-watch-delivery.json"

fanout = fixture.with_name("status-fanout-encoding.json")
if "--sqlite-fanout" in sys.argv:
    cases = json.loads(fanout.read_text(encoding="utf-8"))
    sql = """
    WITH shape AS (SELECT json_extract(:entry,'$.existing') AS existing,
      json_extract(:entry,'$.joining') AS joining, json_extract(:entry,'$.prior') AS prior,
      json_extract(:entry,'$.reports') AS reports
    ), horizon AS (
      SELECT *,coalesce((select value from json_each(reports) order by key desc limit 1),prior) AS last,
          exists(select 1 from json_each(reports) r where r.value is not
                 case r.key when 0 then prior else json_extract(reports,'$['||(r.key-1)||']') end) AS changed
      FROM shape
    ), due AS (
      SELECT *,CASE WHEN last IS NULL THEN 0 ELSE joining+CASE WHEN prior IS NULL OR changed THEN existing ELSE 0 END END AS count
      FROM horizon
    )
    SELECT count>0,count>0,CASE WHEN last>0 THEN count ELSE 0 END,
           CASE WHEN count>0 AND last>0 THEN last END,existing+joining=0
    FROM due
    """
    with sqlite3.connect(":memory:") as db:
        for case in cases:
            encodes,clones,delivered,view,cancelled=db.execute(sql,{"entry":json.dumps(case)}).fetchone()
            observed=[encodes,clones,delivered,view,bool(cancelled)]
            assert observed==case["expected"],(case["case"],observed)
    print(f"SQLite verified {len(cases)} status fan-out projections.")
    raise SystemExit(0)

if "--sqlite" in sys.argv:
    cases = json.loads(fixture.read_text(encoding="utf-8"))
    with sqlite3.connect(":memory:") as db:
        db.executescript("""
        create table clients(id integer primary key, watch integer);
        create table snapshot(revision integer primary key, view integer);
        create table delivered(id integer, watch integer, revision integer, primary key(id,watch,revision));
        """)
        stopped = False
        for seq, case in enumerate(cases,1):
            for fact in case["actions"]:
                action, id_text = fact.split(":")
                id = int(id_text)
                if action == "join":
                    db.execute("insert into clients(id) values (?)",(id,))
                elif action == "watch":
                    db.execute("update clients set watch=? where id=?",(seq,id))
                elif action == "unwatch":
                    db.execute("update clients set watch=null where id=?",(id,))
                else:
                    db.execute("delete from clients where id=?",(id,))
            stopped = stopped or db.execute("select not exists(select 1 from clients where watch is not null)").fetchone()[0] == 1
            if case["report"] is not None and not stopped:
                db.execute("""
                insert into snapshot select ?,? where ? is not
                (select view from snapshot order by revision desc limit 1)
                """,(seq,case["report"],case["report"]))
            pending = db.execute("""
            select c.id,s.view,c.watch,s.revision
            from (select revision,view from snapshot order by revision desc limit 1) s, clients c
            where c.watch is not null and not exists(
                select 1 from delivered d where d.id=c.id and d.watch=c.watch and d.revision=s.revision
            ) order by c.id
            """).fetchall()
            assert [[id,view] for id,view,_,_ in pending] == case["expected"],case["case"]
            assert stopped == case["stopped"],case["case"]
            db.executemany("insert into delivered values(?,?,?)",
                [(id,watch,revision) for id,_,watch,revision in pending])
    print(f"SQLite verified {len(cases)} subscription delivery turns.")
    raise SystemExit(0)

s = (dashboard / "🌀️daemon/📡️status/🦀️.rs").read_text(encoding="utf-8")
status = s[s.index("use super::clients"):s.index("#[cfg(test)]")]
s = (dashboard / "🌀️daemon/📊️fleet/🦀️.rs").read_text(encoding="utf-8")
watch = s[s.index("pub struct Watch {"):s.index("#[derive(Clone, Debug, Default")]
s = (dashboard / "🌀️daemon/🧠️supervisor/🦀️.rs").read_text(encoding="utf-8")
intake = "\n".join(line for line in s.splitlines() if any(token in line for token in
    ("ClientMsg::FleetWatch { request } =>","ClientMsg::FleetUnwatch {} =>")))
assert len(intake.splitlines())==2

s=(dashboard/"🌀️daemon/✉️ipc/🦀️.rs").read_text(encoding="utf-8")
wire="\n".join(line for line in s.splitlines() if line.startswith(("pub const MAX_FRAME_BYTES:", "pub const KIND_CONTROL:")))
wire+="\n"+s[s.index("fn frame_body_length("):s.index("/// 🧵️ One output or input frame")]
rust = r'''
#![allow(dead_code)]
extern crate self as dashboard_fleet;
extern crate self as fleet_readers;

thread_local! {
    static CLONES:std::cell::Cell<usize>=const { std::cell::Cell::new(0) };
    static ENCODED:std::cell::Cell<usize>=const { std::cell::Cell::new(0) };
}
#[derive(PartialEq,Eq)]
pub struct StatusView(u64,Vec<String>);
impl StatusView {
    fn new(revision:u64)->Self { Self(revision,vec!["observed".repeat(32);64]) }
}
impl Clone for StatusView {
    fn clone(&self)->Self {
        CLONES.set(CLONES.get()+1);
        Self(self.0,self.1.clone())
    }
}
impl serde::Serialize for StatusView {
    fn serialize<S:serde::Serializer>(&self, serializer:S)->Result<S::Ok,S::Error> {
        ENCODED.set(ENCODED.get()+1);
        if self.0==0 { return Err(serde::ser::Error::custom("fixture cannot encode")); }
        serde::Serialize::serialize(&(&self.0,&self.1),serializer)
    }
}
pub struct Policy { heartbeat_ms:u64, preview_milliseconds:u64 }
impl Policy {
    fn get()->&'static Self { &Self{heartbeat_ms:100,preview_milliseconds:10} }
}
pub struct Snapshot;
pub struct Range;
impl Range { fn refresh_ms(&self)->u64 { 100 } }
pub struct Request { range:Range }
impl Request { fn clamped(self)->Self { self } }

pub mod live {
    use super::StatusView;
    use std::{path::Path,sync::{atomic::AtomicBool,Arc},time::Duration};
    pub struct Base { pub cancelled:Arc<AtomicBool> }
    pub fn base(_: &Path,_:u64,_:Arc<AtomicBool>)->Base { panic!("unexpected reader spawn") }
    pub fn timeout()->Duration { Duration::ZERO }
    #[derive(Clone)]
    pub struct Model;
    impl Model {
        pub fn new()->Self { Self }
        pub fn view(&self)->StatusView { unreachable!() }
        pub fn refresh(&mut self,_:&Base,_:Option<()>,_:Duration,_:&mut dyn FnMut(&Self)) { unreachable!() }
    }
}
mod fleet {
    use crate::{Request,Snapshot};
    use std::{sync::Arc,time::Instant};
LIVE_WATCH
}
mod transport {
    #[derive(Clone)]
    pub struct Waker;
    impl Waker { pub fn wake(&self) {} }
}
mod ipc {
    use crate::{Request,StatusView};
    pub enum ClientMsg { FleetWatch{request:Request},FleetUnwatch{} }
    use serde::Serialize;
    #[derive(Serialize)]
    #[serde(tag="type",rename_all="snake_case")]
    pub enum ServerMsg { FleetStatus{status:Box<StatusView>} }
LIVE_ENCODER
    pub fn now_ms()->u64 { 0 }
}
mod clients {
    use super::{fleet::Watch,ipc::ServerMsg};
    use std::sync::Arc;
    #[derive(Default)]
    pub struct Client { pub fleet:Option<Watch>,pub delivered:Vec<u64>,pub wire:Vec<Arc<Vec<u8>>> }
    impl Client {
        pub fn tell(&mut self,message:&ServerMsg) {
            if let Ok(frame)=super::ipc::control_frame(message) { self.push_shared(Arc::new(frame)); }
        }
        pub fn push_shared(&mut self,frame:Arc<Vec<u8>>) {
            assert_eq!(u32::from_le_bytes(frame[..4].try_into().unwrap()) as usize,frame.len()-4);
            let decoded:serde_json::Value=serde_json::from_slice(&frame[5..]).unwrap();
            assert_eq!(decoded["type"],"fleet_status");
            self.delivered.push(decoded["status"][0].as_u64().unwrap());
            self.wire.push(frame);
        }
    }
}
mod compose {
    use super::{clients::Client,ipc::ClientMsg};
    use std::collections::BTreeMap;
    #[derive(Default)]
    pub struct Supervisor { pub clients:BTreeMap<u64,Client> }
    impl Supervisor {
        pub fn message(&mut self,id:u64,message:ClientMsg)->Result<(),()> {
            match message {
LIVE_INTAKE
            }
        }
    }
}
mod status {
LIVE_STATUS

#[test]
fn the_exact_fleet_status_feed_delivers_once_per_subscription() {
    use serde_json::{json,Value};
    use super::{compose::Supervisor,ipc::ClientMsg,Range,Request};
    let path=std::env::var("SEMIO_DASHBOARD_STATUS_WATCH_FIXTURE").unwrap();
    let cases:Value=serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap();
    let mut daemon=Supervisor::default();
    let mut feed=StatusFeed::default();
    let cancelled=Arc::new(AtomicBool::new(false));
    feed.running=Some(Arc::clone(&cancelled));
    let mut divergence=Vec::new();
    for case in cases.as_array().unwrap() {
        for fact in case["actions"].as_array().unwrap() {
            let (action,id)=fact.as_str().unwrap().split_once(':').unwrap();
            let id=id.parse::<u64>().unwrap();
            match action {
                "join"=>{daemon.clients.insert(id,Client::default());}
                "watch"=>daemon.message(id,ClientMsg::FleetWatch{request:Request{range:Range}}).unwrap(),
                "unwatch"=>daemon.message(id,ClientMsg::FleetUnwatch{}).unwrap(),
                "disconnect"=>{daemon.clients.remove(&id);}
                invalid=>panic!("invalid action {invalid}"),
            }
        }
        if let Some(view)=case["report"].as_u64() { feed.send.send(Report::View(StatusView::new(view))).unwrap(); }
        feed.pump(&mut daemon.clients,Path::new("."),&Waker);
        let got:Vec<_>=daemon.clients.iter_mut().flat_map(|(id,client)|{
            std::mem::take(&mut client.delivered).into_iter().map(move |revision|json!([id,revision]))
        }).collect();
        if got!=*case["expected"].as_array().unwrap() {
            divergence.push(format!("{} expected {}, got {:?}",case["case"],case["expected"],got));
        }
        assert_eq!(cancelled.load(Ordering::Acquire),case["stopped"].as_bool().unwrap());
    }
    assert!(divergence.is_empty(),"{}",divergence.join("\n"));
}

#[test]
fn the_exact_fleet_status_pump_encodes_each_projection_once_per_turn() {
    use serde_json::{json,Value};
    use super::{compose::Supervisor,ipc::ClientMsg,Range,Request,CLONES,ENCODED};
    let path=std::env::var("SEMIO_DASHBOARD_STATUS_FANOUT_FIXTURE").unwrap();
    let cases:Value=serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap();
    let mut divergence=Vec::new();
    for case in cases.as_array().unwrap() {
        let mut daemon=Supervisor::default();
        let mut feed=StatusFeed::default();
        let cancelled=Arc::new(AtomicBool::new(false));
        feed.running=Some(Arc::clone(&cancelled));
        let existing=case["existing"].as_u64().unwrap();
        let joining=case["joining"].as_u64().unwrap();
        let add=|daemon:&mut Supervisor,id|{
            daemon.clients.insert(id,Client::default());
            daemon.message(id,ClientMsg::FleetWatch{request:Request{range:Range}}).unwrap();
        };
        for id in 1..=existing { add(&mut daemon,id); }
        if let Some(view)=case["prior"].as_u64() {
            feed.send.send(Report::View(StatusView::new(view))).unwrap();
            feed.pump(&mut daemon.clients,Path::new("."),&Waker);
        }
        for client in daemon.clients.values_mut() { client.delivered.clear(); client.wire.clear(); }
        CLONES.set(0);
        ENCODED.set(0);
        for id in existing+1..=existing+joining { add(&mut daemon,id); }
        for view in case["reports"].as_array().unwrap() {
            feed.send.send(Report::View(StatusView::new(view.as_u64().unwrap()))).unwrap();
        }
        feed.pump(&mut daemon.clients,Path::new("."),&Waker);
        let sent:Vec<_>=daemon.clients.values().flat_map(|client|client.delivered.iter().copied()).collect();
        let wires:Vec<_>=daemon.clients.values().flat_map(|client|client.wire.iter()).collect();
        assert_eq!(sent.len(),wires.len());
        assert!(wires.windows(2).all(|pair|Arc::ptr_eq(pair[0],pair[1])));
        let got=json!([ENCODED.get(),CLONES.get(),sent.len(),sent.first(),cancelled.load(Ordering::Acquire)]);
        if got!=case["expected"] {
            divergence.push(format!("{} expected {}, got {got}",case["case"],case["expected"]));
        }
    }
    assert!(divergence.is_empty(),"{}",divergence.join("\n"));
}
}
'''.replace("LIVE_STATUS",status).replace("LIVE_WATCH",watch).replace("LIVE_INTAKE",intake).replace("LIVE_ENCODER",wire)
archive = ticket / "🗑️generated/ia-U7YPEZ/files"
toolchain = Path.home() / ".rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin"
linker = toolchain / "lib/rustlib/aarch64-apple-darwin/bin/rust-lld"
with tempfile.TemporaryDirectory(prefix="status-watch-", dir=ticket / "🗑️generated") as scratch:
    path = Path(scratch) / "probe"
    args = [
        str(toolchain / "bin/rustc"), "--edition=2021", "--test",
        "-Zunstable-options", "-Clinker-flavor=darwin-lld", f"-Clinker={linker}",
        f"-Ldependency={archive}", "-o", str(path), "-",
        *[f"--extern=serde={archive}/libserde-840d814a47448221.{suffix}" for suffix in ("rlib","rmeta")],
        *[f"--extern=serde_json={archive}/libserde_json-456b6909a53a04c5.{suffix}" for suffix in ("rlib","rmeta")],
    ]
    env = {**os.environ,"SDKROOT":"/Library/Developer/CommandLineTools/SDKs/MacOSX26.5.sdk","SEMIO_DASHBOARD_STATUS_WATCH_FIXTURE":str(fixture),"SEMIO_DASHBOARD_STATUS_FANOUT_FIXTURE":str(fanout)}
    subprocess.run(args,input=rust,text=True,env=env,check=True)
    raise SystemExit(subprocess.run([path,"--nocapture"],env=env,check=False).returncode)
