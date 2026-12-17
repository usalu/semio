from pathlib import Path
import json
import os
import sqlite3
import subprocess
import sys
import tempfile

ticket = Path(__file__).resolve().parent
dashboard = Path("🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard").resolve()
fixture = dashboard / "🧪️tests/🧫️fixtures/📡️sessions/projection-deduplication.json"
if "--sqlite" in sys.argv:
    cases = json.loads(fixture.read_text(encoding="utf-8"))
    sql = """
    WITH observation AS (
      SELECT json_extract(:data,'$.before') AS placement,json_extract(:data,'$.source') AS origin,
      json_extract(:data,'$.cached') AS previous,json_extract(:data,'$.observed') AS current,
      json_extract(:data,'$.observed.status')='running' AS active,json_extract(:data,'$.repeat') AS repeats
    ), decisions AS (
      SELECT *, current IS NOT NULL AND current IS NOT previous AS changed,
        current IS NOT NULL AND (placement<>'hidden' OR origin='reveal')
        AND (origin IN ('receipt','reveal') OR placement='visible' OR active) AS window_needed
      FROM observation
    ), effects AS (
      SELECT *, window_needed AND (placement<>'visible' OR changed) AS remount,
             window_needed AND placement<>'visible' AS created
      FROM decisions
    )
    SELECT changed,remount,changed OR remount OR origin='settled',
           changed AND NOT active AND origin IN ('receipt','reveal'),created,
           CASE WHEN current IS NOT NULL AND origin IN ('receipt','roster') THEN repeats ELSE 0 END
    FROM effects
    """
    with sqlite3.connect(":memory:") as db:
        for case in cases:
            got = list(db.execute(sql, {"data":json.dumps(case)}).fetchone())
            assert got == case["expected"],(case["case"],got)
    print(f"SQLite verified {len(cases)} session projection work counts.")
    raise SystemExit(0)

s = (dashboard / "🖥️terminal/📡️sessions/🦀️.rs").read_text(encoding="utf-8")
def block(begin,end):
    start=s.index(begin)
    return s[start:s.index(end,start)]
rows=block("#[derive(Default)]\npub struct Sessions","pub struct StopIntent")
methods=block("    pub fn update_session(","    pub fn reset_terminal(")
reducer=block("            Message::Control(ServerMsg::Sessions {","            Message::Control(ServerMsg::ReplayStart")
reducer+=block("            Message::Control(ServerMsg::SessionChanged {","            Message::Control(ServerMsg::AgentJobs")
rust = r'''
#![allow(dead_code)]
use serde_json::{json,Value};
use std::collections::{BTreeMap,BTreeSet};

#[derive(Clone,Copy,PartialEq,Eq)]
enum Status { Running,Exited }
impl Status { fn live(self)->bool { self==Self::Running } }
#[derive(Clone,PartialEq,Eq)]
pub struct SessionInfo { session_id:String,status:Status,code:Option<i32> }
LIVE_ROWS
enum Body { Output{session:Option<Box<SessionInfo>>}, Other }
struct Window { id:String,body:Body }
impl Window {
    fn session(&self)->Option<&SessionInfo> {
        match &self.body { Body::Output{session}=>session.as_deref(),Body::Other=>None }
    }
}
enum Kind { Output }
enum Place { Preference }
struct Tui;
#[derive(Default)]
struct Plane { invalidations:u64 }
impl Plane { fn invalidate(&mut self) { self.invalidations+=1; } }
#[derive(Default)]
struct Link { archive_restore:bool,receiving_sessions:bool }
#[derive(Default)]
struct Dashboard {
    sessions:Sessions,
    hidden:BTreeSet<String>,
    windows:Vec<Window>,
    layout:(),
    plane:Plane,
    link:Link,
    restore_focus:bool,
    starts:u64,
    stops:u64,
    mounts:u64,
    refreshes:u64,
    creates:u64,
}
fn activate_stack_tab(_: &mut (),_:&str) {}
enum ServerMsg { Sessions{sessions:Vec<SessionInfo>,more:bool},SessionChanged{session:Box<SessionInfo>} }
enum Message { Control(ServerMsg) }

impl Dashboard {
    fn focused_index(&self,_:&Tui)->usize { 0 }
    fn focus_newest_session(&mut self,_:&mut Tui) {}
    fn observe_start(&mut self,_:&SessionInfo) { self.starts+=1; }
    fn observe_stop(&mut self,_:&SessionInfo) { self.stops+=1; }
    fn remount(&mut self,_:&mut Tui) { self.mounts+=1; }
    fn refresh_panes(&mut self,_:&mut Tui) { self.refreshes+=1; }
    fn create_window(&mut self,_:&mut Tui,_:Kind,_:Place)->usize {
        self.creates+=1;
        self.windows.push(Window{id:"window".into(),body:Body::Output{session:None}});
        self.windows.len()-1
    }
    fn apply(&mut self,tui:&mut Tui,message:Message) {
        match message {
LIVE_REDUCER
        }
    }
LIVE_METHODS
}
fn info(value:&Value)->Option<SessionInfo> {
    if value.is_null() { return None; }
    let status=if value["status"]=="running" {Status::Running} else {Status::Exited};
    Some(SessionInfo{session_id:"task".into(),status,code:value["code"].as_i64().map(|value|value as i32)})
}

#[test]
fn the_exact_reducer_only_rebuilds_for_new_presentation() {
    let path=std::env::var("SEMIO_DASHBOARD_PROJECTION_FIXTURE").unwrap();
    let cases:Value=serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap();
    let mut divergence=Vec::new();
    for case in cases.as_array().unwrap() {
        let mut dashboard=Dashboard::default();
        let mut tui=Tui;
        if let Some(cached)=info(&case["cached"]) {
            dashboard.sessions.insert("task".into(),cached.clone());
            match case["before"].as_str().unwrap() {
                "visible"=>dashboard.windows.push(Window{id:"window".into(),body:Body::Output{session:Some(Box::new(cached))}}),
                "hidden"=>{dashboard.hidden.insert("task".into());}
                "archived"=>{}
                invalid=>panic!("invalid cached placement {invalid}"),
            }
        }
        let revision=dashboard.sessions.revision();
        for _ in 0..case["repeat"].as_u64().unwrap() {
            let session=info(&case["observed"]);
            match case["source"].as_str().unwrap() {
                "receipt"=>dashboard.apply(&mut tui,Message::Control(ServerMsg::SessionChanged{session:Box::new(session.unwrap())})),
                "roster"=>dashboard.apply(&mut tui,Message::Control(ServerMsg::Sessions{sessions:session.into_iter().collect(),more:false})),
                "reveal"=>{dashboard.hidden.remove("task");dashboard.update_session(&mut tui,session.unwrap());}
                "settled"=>{dashboard.link.receiving_sessions=true;
                    dashboard.apply(&mut tui,Message::Control(ServerMsg::Sessions{sessions:Vec::new(),more:false}));}
                invalid=>panic!("invalid source {invalid}"),
            }
        }
        let work=[dashboard.sessions.revision()-revision,dashboard.mounts,dashboard.refreshes,
            dashboard.plane.invalidations,dashboard.creates,dashboard.starts];
        assert_eq!(dashboard.starts,dashboard.stops);
        if json!(work)!=case["expected"] {
            divergence.push(format!("{} expected {}, got {work:?}",case["case"],case["expected"]));
        }
    }
    assert!(divergence.is_empty(),"{}",divergence.join("\n"));
}
'''.replace("LIVE_ROWS",rows).replace("LIVE_REDUCER",reducer).replace("LIVE_METHODS",methods)
archive = ticket / "🗑️generated/ia-U7YPEZ/files"
toolchain = Path.home() / ".rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin"
linker = toolchain / "lib/rustlib/aarch64-apple-darwin/bin/rust-lld"
with tempfile.TemporaryDirectory(prefix="projection-", dir=ticket / "🗑️generated") as scratch:
    path = Path(scratch) / "probe"
    args = [
        str(toolchain / "bin/rustc"), "--edition=2021", "--test",
        "-Zunstable-options", "-Clinker-flavor=darwin-lld", f"-Clinker={linker}",
        f"-Ldependency={archive}", "-o", str(path), "-",
        *[f"--extern=serde_json={archive}/libserde_json-456b6909a53a04c5.{suffix}" for suffix in ("rlib","rmeta")],
    ]
    env = {**os.environ,"SDKROOT":"/Library/Developer/CommandLineTools/SDKs/MacOSX26.5.sdk","SEMIO_DASHBOARD_PROJECTION_FIXTURE":str(fixture)}
    subprocess.run(args,input=rust,text=True,env=env,check=True)
    raise SystemExit(subprocess.run([path,"--nocapture"],env=env,check=False).returncode)
