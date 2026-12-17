from pathlib import Path
import json
import os
import sqlite3
import subprocess
import sys
import tempfile

ticket = Path(__file__).resolve().parent
dashboard = Path("🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard").resolve()
fixture = dashboard / "🧪️tests/🧫️fixtures/📡️sessions/session-hidden-retirement.json"
if "--sqlite" in sys.argv:
    cases = json.loads(fixture.read_text(encoding="utf-8"))
    with sqlite3.connect(":memory:") as db:
        db.execute("pragma foreign_keys=on")
        db.executescript("""
        create table sessions (id integer primary key);
        create table hidden (id integer primary key references sessions(id) on delete cascade);
        """)
        for case in cases:
            db.execute("delete from sessions")
            high=0
            for index in range(case["count"]):
                if case["mode"]=="churn" and index>=128:
                    db.execute("delete from sessions where id=?",(index-128,))
                db.execute("insert into sessions values(?)",(index,))
                if case["mode"]=="retire_then_close":
                    db.execute("delete from sessions where id=?",(index,))
                db.execute("insert into hidden select id from sessions where id=?",(index,))
                high=max(high,db.execute("select count(*) from hidden").fetchone()[0])
            if case["mode"]=="duplicate_retirement":
                db.execute("delete from sessions where id=0")
                db.execute("delete from sessions where id=0")
            tracked=db.execute("select count(*) from sessions").fetchone()[0]
            hidden=db.execute("select count(*) from hidden").fetchone()[0]
            orphan=db.execute("select count(*) from hidden left join sessions using(id) where sessions.id is null").fetchone()[0]
            assert [tracked,hidden,orphan,high]==case["expected"],case["case"]
    print(f"SQLite verified {len(cases)} hidden-window retirement traces.")
    raise SystemExit(0)

s=(dashboard/"🖥️terminal/📡️sessions/🦀️.rs").read_text(encoding="utf-8")
rows=s[s.index("#[derive(Default)]\npub struct Sessions"):s.index("pub struct StopIntent")]
event=s[s.index("            Message::Control(ServerMsg::SessionRemoved {"):s.index("            Message::Output {")]
s=(dashboard/"🖥️terminal/🪟️windows/🦀️.rs").read_text(encoding="utf-8")
close=s[s.index("    pub fn close_window("):s.index("    /// 🔝️ Brings a window")]
s=(dashboard/"🌀️daemon/📜️journal/🦀️.rs").read_text(encoding="utf-8")
limit=next(line for line in s.splitlines() if line.startswith("pub const RETAINED_SESSIONS:"))
rust=r'''
#![allow(dead_code)]
use serde_json::{json,Value};
use std::collections::{BTreeMap,BTreeSet};

LIVE_LIMIT
#[derive(Clone,PartialEq,Eq)]
pub struct SessionInfo { session_id:String }
LIVE_ROWS
struct Window{ id:String,chrome:usize,session:Option<SessionInfo> }
impl Window { fn session(&self)->Option<&SessionInfo> { self.session.as_ref() } }
#[derive(Default)]
struct Layout{ zoomed:Option<String> }
fn remove_window(_:&mut Layout,_:&str) {}
struct Scene;
impl Scene { fn remove(&mut self,_:usize) {} }
struct Tui { scene:Scene }
impl Tui { fn cancel_pointer(&mut self) {} }
struct Labels { stop_expired:String }
#[derive(Default)]
struct Link {
    replaying:BTreeSet<String>,replay_observed:BTreeSet<String>,
    sent_starts:BTreeSet<String>,stops:BTreeMap<String,()>,
}
enum ServerMsg{ SessionRemoved{session_id:String} }
enum Message{ Control(ServerMsg) }
#[derive(Default)]
struct Dashboard {
    sessions:Sessions,hidden:BTreeSet<String>,notice:Option<String>,
    windows:Vec<Window>,layout:Layout,link:Link,
}
impl Dashboard {
    fn focused_index(&self,_:&mut Tui)->usize { 0 }
    fn focus_window(&mut self,_:&mut Tui,_:usize) {}
    fn dirty_close(&self,_:usize)->bool { false }
    fn text(&self)->Labels { Labels{stop_expired:"expired".into()} }
    fn refresh_panes(&mut self,_:&mut Tui) {}
    fn apply(&mut self,tui:&mut Tui,message:Message) {
        match message {
LIVE_EVENT
        }
    }
LIVE_CLOSE
}

#[test]
fn the_exact_hidden_window_ledger_reclaims_confirmed_retirements() {
    let path=std::env::var("SEMIO_DASHBOARD_HIDDEN_RETIREMENT_FIXTURE").unwrap();
    let cases:Value=serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap();
    let mut divergence=Vec::new();
    for case in cases.as_array().unwrap() {
        let mut dashboard=Dashboard::default();
        dashboard.windows.push(Window{id:"overview".into(),chrome:0,session:None});
        let mut tui=Tui{scene:Scene};
        let count=case["count"].as_u64().unwrap() as usize;
        let mode=case["mode"].as_str().unwrap();
        let name=|index|format!("session-{index:05}");
        let mut high=0;
        for index in 0..count {
            if mode=="churn" && index>=RETAINED_SESSIONS {
                dashboard.apply(&mut tui,Message::Control(ServerMsg::SessionRemoved{session_id:name(index-RETAINED_SESSIONS)}));
            }
            let id=name(index);
            let session=SessionInfo{session_id:id.clone()};
            dashboard.sessions.insert(id.clone(),session.clone());
            dashboard.windows.push(Window{id:id.clone(),chrome:1,session:Some(session)});
            if mode=="retire_then_close" {
                dashboard.apply(&mut tui,Message::Control(ServerMsg::SessionRemoved{session_id:id}));
            }
            assert!(!dashboard.close_window(&mut tui,1));
            high=high.max(dashboard.hidden.len());
            assert!(dashboard.sessions.len()<=RETAINED_SESSIONS);
        }
        if mode=="duplicate_retirement" {
            for _ in 0..2 {
                dashboard.apply(&mut tui,Message::Control(ServerMsg::SessionRemoved{session_id:name(0)}));
            }
        }
        let orphan=dashboard.hidden.iter().filter(|id|!dashboard.sessions.contains_key(*id)).count();
        let got=json!([dashboard.sessions.len(),dashboard.hidden.len(),orphan,high]);
        println!("{} {got}",case["case"]);
        if got!=case["expected"] {
            divergence.push(format!("{} expected {}, got {got}",case["case"],case["expected"]));
        }
    }
    assert!(divergence.is_empty(),"{}",divergence.join("\n"));
}
'''.replace("LIVE_LIMIT",limit).replace("LIVE_ROWS",rows).replace("LIVE_EVENT",event).replace("LIVE_CLOSE",close)
archive = ticket / "🗑️generated/ia-U7YPEZ/files"
toolchain = Path.home() / ".rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin"
linker = toolchain / "lib/rustlib/aarch64-apple-darwin/bin/rust-lld"
with tempfile.TemporaryDirectory(prefix="hidden-retirement-", dir=ticket / "🗑️generated") as scratch:
    path = Path(scratch) / "probe"
    args = [
        str(toolchain / "bin/rustc"), "--edition=2021", "--test",
        "-Zunstable-options", "-Clinker-flavor=darwin-lld", f"-Clinker={linker}",
        f"-Ldependency={archive}", "-o", str(path), "-",
        *[f"--extern=serde_json={archive}/libserde_json-456b6909a53a04c5.{suffix}" for suffix in ("rlib","rmeta")],
    ]
    env = {**os.environ,"SDKROOT":"/Library/Developer/CommandLineTools/SDKs/MacOSX26.5.sdk","SEMIO_DASHBOARD_HIDDEN_RETIREMENT_FIXTURE":str(fixture)}
    subprocess.run(args,input=rust,text=True,env=env,check=True)
    raise SystemExit(subprocess.run([path,"--nocapture"],env=env,check=False).returncode)
