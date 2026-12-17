from pathlib import Path
import json
import os
import sqlite3
import subprocess
import sys
import tempfile

ticket = Path(__file__).resolve().parent
dashboard = Path("🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard").resolve()
fixture = dashboard / "🧪️tests/🧫️fixtures/🗂️plane/watch-change-coalescing.json"
if "--sqlite" in sys.argv:
    cases = json.loads(fixture.read_text(encoding="utf-8"))
    with sqlite3.connect(":memory:") as db:
        db.execute("create table pending (domain text primary key)")
        def record(events):
            was_empty=db.execute("select not exists(select 1 from pending)").fetchone()[0]
            db.execute("""
            insert or ignore into pending select json_extract(value,'$[0]') from json_each(?)
            where json_extract(value,'$[1]')>0
            """,(json.dumps(events),))
            return int(bool(events) and was_empty)
        for case in cases:
            db.execute("delete from pending")
            for turn in case["turns"]:
                wakes=record(turn["events"])
                marks=[row[0] for row in db.execute("""
                    select domain from pending
                    order by case domain when 'work' then 1 when 'claims' then 2 else 3 end
                """)]
                db.execute("delete from pending")
                if marks:
                    wakes+=record(turn["duringMark"])
                got=[marks,wakes,int(bool(marks)),bool(marks)]
                assert got==turn["expected"],(case["case"],got)
    print(f"SQLite verified {len(cases)} coalesced watch workloads.")
    raise SystemExit(0)

s=(dashboard/"🖥️terminal/🗂️plane/🦀️.rs").read_text(encoding="utf-8")
watches=s[s.index("pub struct Watches"):s.index("/// 🗂️ What the dashboard knows")]
poll=s[s.index("    pub fn poll_plane("):s.index("    pub fn feed_work(")]
s=(dashboard/"🖥️terminal/🗂️plane/📥️read/🦀️.rs").read_text(encoding="utf-8")
domain=s[s.index("#[derive",s.index("/// 🧭️ The sources")):s.index("/// 🕰️",s.index("pub enum Domain"))]
rust=r'''
#![allow(dead_code,unused_imports)]
use serde_json::{json,Value};
use std::path::Path;
use std::sync::{Arc,mpsc::{Receiver,Sender},atomic::{AtomicU8,AtomicU64,Ordering}};

LIVE_DOMAIN
#[derive(Clone,Default)]
struct Waker(Arc<AtomicU64>);
impl Waker { fn wake(&self) { self.0.fetch_add(1,Ordering::Relaxed); } }
mod folder_watch {
    pub struct Watch(pub Box<dyn Fn()+Send>);
}
mod read {
    use super::{Domain,Path,folder_watch::Watch};
    pub fn watch(_:Domain,_:&Path,tell:impl Fn()+Send+'static)->Watch { Watch(Box::new(tell)) }
}
LIVE_WATCHES

fn burst(watches:&Watches,raw:&Value) {
    for entry in raw.as_array().unwrap() {
        let domain=match entry[0].as_str().unwrap() {
            "work"=>Domain::Work,
            "claims"=>Domain::Claims,
            "agents"=>Domain::Agents,
            invalid=>panic!("invalid source {invalid}"),
        };
        let callback=&watches.running[domain as usize].as_ref().unwrap().0;
        for _ in 0..entry[1].as_u64().unwrap() { callback(); }
    }
}
struct Slot;
impl Slot { fn poll(&mut self)->bool { false } }
struct Plane { watches:Watches,work:Slot,claims:Slot,agents:Slot,marks:Vec<&'static str>,revision:u64,during:Value }
impl Plane {
    fn mark(&mut self,domain:Domain) {
        self.marks.push(match domain { Domain::Work=>"work",Domain::Claims=>"claims",Domain::Agents=>"agents" });
        let incoming=std::mem::replace(&mut self.during,json!([]));
        burst(&self.watches,&incoming);
    }
}
struct Tui;
struct Dashboard { plane:Plane,refreshes:u64 }
impl Dashboard {
    fn sync_plane(&mut self) {}
    fn refresh_panes(&mut self,_:&mut Tui) { self.refreshes+=1; }
LIVE_POLL
}

#[test]
fn the_exact_plane_only_handles_each_dirty_source_once_per_turn() {
    let path=std::env::var("SEMIO_DASHBOARD_WATCH_CHANGES_FIXTURE").unwrap();
    let cases:Value=serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap();
    let mut divergence=Vec::new();
    for case in cases.as_array().unwrap() {
        let waker=Waker::default();
        let mut watches=Watches::new();
        watches.sync(7,Path::new("."),&Some(waker.clone()));
        let mut dashboard=Dashboard{refreshes:0,plane:Plane{watches,work:Slot,claims:Slot,agents:Slot,marks:Vec::new(),revision:0,during:json!([])}};
        for (index,turn) in case["turns"].as_array().unwrap().iter().enumerate() {
            burst(&dashboard.plane.watches,&turn["events"]);
            dashboard.plane.during=turn["duringMark"].clone();
            let changed=dashboard.poll_plane(&mut Tui);
            let marks=std::mem::take(&mut dashboard.plane.marks);
            let wakes=waker.0.swap(0,Ordering::SeqCst);
            let refreshed=std::mem::take(&mut dashboard.refreshes);
            let got=json!([marks,wakes,refreshed,changed]);
            if got!=turn["expected"] {
                divergence.push(format!("{} turn {index}: expected {}, got {} marks, {wakes} wakes, {refreshed} refreshes, changed={changed}",
                    case["case"],turn["expected"],got[0].as_array().unwrap().len()));
            }
        }
    }
    assert!(divergence.is_empty(),"{}",divergence.join("\n"));
}
'''.replace("LIVE_DOMAIN",domain).replace("LIVE_WATCHES",watches).replace("LIVE_POLL",poll)
archive = ticket / "🗑️generated/ia-U7YPEZ/files"
toolchain = Path.home() / ".rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin"
linker = toolchain / "lib/rustlib/aarch64-apple-darwin/bin/rust-lld"
with tempfile.TemporaryDirectory(prefix="watch-changes-", dir=ticket / "🗑️generated") as scratch:
    path = Path(scratch) / "probe"
    args = [
        str(toolchain / "bin/rustc"), "--edition=2021", "--test",
        "-Zunstable-options", "-Clinker-flavor=darwin-lld", f"-Clinker={linker}",
        f"-Ldependency={archive}", "-o", str(path), "-",
        *[f"--extern=serde_json={archive}/libserde_json-456b6909a53a04c5.{suffix}" for suffix in ("rlib","rmeta")],
    ]
    env = {**os.environ,"SDKROOT":"/Library/Developer/CommandLineTools/SDKs/MacOSX26.5.sdk","SEMIO_DASHBOARD_WATCH_CHANGES_FIXTURE":str(fixture)}
    subprocess.run(args,input=rust,text=True,env=env,check=True)
    raise SystemExit(subprocess.run([path,"--nocapture"],env=env,check=False).returncode)
