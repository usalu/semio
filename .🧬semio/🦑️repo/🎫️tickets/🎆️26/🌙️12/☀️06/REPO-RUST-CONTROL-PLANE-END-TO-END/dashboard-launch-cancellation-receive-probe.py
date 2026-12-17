from pathlib import Path
import json
import os
import sqlite3
import subprocess
import sys
import tempfile

ticket = Path(__file__).resolve().parent
dashboard = Path("🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard").resolve()
fixture = dashboard / "🧪️tests/🧫️fixtures/🔎️launcher/launch-cancellation-receive.json"
if "--sqlite" in sys.argv:
    cases = json.loads(fixture.read_text(encoding="utf-8"))
    sql = """
    SELECT
    CASE WHEN cutoff IS NOT NULL THEN 'cancelled' WHEN timeout=0 THEN 'timeout' ELSE 'ready' END,
    CASE WHEN cutoff='before' THEN json_array()
      WHEN cutoff='watch' THEN json_array('watch')
      WHEN cutoff IS NOT NULL THEN json_array('watch','spawn','stop') ELSE json_array('watch','spawn') END,
    CASE WHEN cutoff IS NULL OR cutoff='progress' THEN (
      SELECT json_group_array(id) FROM (
        SELECT substr(value,1,instr(value,':')-1) id FROM json_each(:row,'$.frames')
        WHERE value LIKE 'lead:%' OR value LIKE 'side:%' ORDER BY key
        LIMIT CASE json_extract(:row,'$.cancelAt') WHEN 'progress' THEN 1 ELSE -1 END
      )
    ) ELSE json_array() END,
    CASE WHEN timeout=0 OR cutoff IN ('before','watch','spawn') THEN 0 ELSE 1 END
    FROM (SELECT json_extract(:row,'$.cancelAt') cutoff, json_extract(:row,'$.timeoutMs') timeout)
    """
    with sqlite3.connect(":memory:") as db:
        for case in cases:
            result, sent, progress, reads = db.execute(sql, {"row":json.dumps(case)}).fetchone()
            observed = [result,json.loads(sent),json.loads(progress),reads]
            assert observed == case["expected"], (case["case"],observed)
    print(f"SQLite verified {len(cases)} launch cancellation traces.")
    raise SystemExit(0)

source = (dashboard / "🌀️daemon/🕹️control/🦀️.rs").read_text(encoding="utf-8")
first = source.rfind("#[derive",0,source.index("pub struct ReadyUrl"))
end = source.index("/// 🏳️ How a followed session",first)
actual = next(line for line in source.splitlines() if line.startswith("const POLL:"))+"\n"+source[first:end]
rust = r'''
use serde_json::{json,Value};
use std::io;
use std::sync::atomic::{AtomicBool,Ordering};
use std::time::{Duration,Instant};

#[derive(Debug,Clone,Copy,PartialEq,Eq)]
#[allow(dead_code)]
pub enum SessionStatus { Pending, Running, Stopping, Exited, Failed, TimedOut, Interrupted }
#[derive(Clone,Copy)]
#[allow(dead_code)]
pub enum Wait { Accepted, Ready, Exit }
#[derive(Debug,Clone,PartialEq,Eq)]
struct Command { command_id:String, ready:Option<()> }
#[derive(Debug,Clone,PartialEq,Eq)]
pub struct SessionInfo { command:Command,session_id:String,status:SessionStatus,ready_url:Option<String>,code:Option<i32> }
#[derive(Debug)]
pub struct Skew;
impl Skew {
    fn incompatible(&self)->bool { false }
    fn describe(&self)->&str { "" }
}
struct Member { session_id:String }
pub struct SpawnGroup { group_id:String,members:Vec<Member> }
impl SpawnGroup {
    fn message(self)->ClientMsg { ClientMsg::SpawnGroup { group_id:self.group_id } }
}
enum ClientMsg {
    Watch {},
    SpawnGroup { group_id:String },
    StopGroup { group_id:String },
}
#[allow(dead_code)]
enum ServerMsg {
    SessionChanged{session:Box<SessionInfo>},
    Error{message:String,code:Option<String>,session_id:Option<String>},
}
#[allow(dead_code)]
enum Message { Control(ServerMsg), Disconnected(String), Other }
pub struct Connection<'a> {
    cancelled:&'a AtomicBool,
    cancel_at:Option<&'a str>,
    frames:Vec<Message>,
    sent:Vec<&'static str>,
    receive_error:bool,
    reads:usize,
}
impl Connection<'_> {
    fn skew(&self)->Option<Skew> { None }
    fn send(&mut self, message:&ClientMsg)->io::Result<()> {
        let phase = match message {
            ClientMsg::Watch{}=>"watch",
            ClientMsg::SpawnGroup{group_id}=>{assert_eq!(group_id,"compound");"spawn"},
            ClientMsg::StopGroup{group_id}=>{assert_eq!(group_id,"compound");"stop"},
        };
        self.sent.push(phase);
        if self.cancel_at==Some(phase) { self.cancelled.store(true,Ordering::SeqCst); }
        Ok(())
    }
    fn receive(&mut self,_within:Duration)->io::Result<Vec<Message>> {
        self.reads+=1;
        if self.cancel_at==Some("receive") { self.cancelled.store(true,Ordering::SeqCst); }
        if self.receive_error || self.reads>1 { return Err(io::Error::other("transport failed")); }
        Ok(std::mem::take(&mut self.frames))
    }
}
REPLACE_LIVE_CONTROL

#[test]
fn the_exact_headless_launcher_honors_cancellation_while_receiving_receipts() {
    let path=std::env::var("SEMIO_DASHBOARD_CANCEL_RECEIVE_FIXTURE").unwrap();
    let cases:Value=serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap();
    let mut divergence=Vec::new();
    for case in cases.as_array().unwrap() {
        let stop=case["cancelAt"].as_str();
        let cancelled=AtomicBool::new(stop==Some("before"));
        let frames=case["frames"].as_array().unwrap().iter().map(|frame|{
            let (id,kind)=frame.as_str().unwrap().split_once(':').unwrap();
            let status=if kind=="exited" { SessionStatus::Exited } else { SessionStatus::Running };
            Message::Control(ServerMsg::SessionChanged{session:Box::new(SessionInfo{
                session_id:id.into(),status,code:(kind=="exited").then_some(0),ready_url:None,
                command:Command{command_id:id.into(),ready:None},
            })})
        }).collect();
        let mut connection=Connection{cancelled:&cancelled,cancel_at:stop,frames,sent:Vec::new(),
            receive_error:case["receiveError"].as_bool().unwrap(),reads:0};
        let group=SpawnGroup{group_id:"compound".into(),members:["lead","side"].map(|id|Member{session_id:id.into()}).into()};
        let wait=if case["wait"]=="exit" {Wait::Exit} else {Wait::Ready};
        let mut progress=Vec::new();
        let answer=run(&mut connection,group,wait,case["timeoutMs"].as_u64().map(Duration::from_millis),&cancelled,&mut |event|{
            progress.push(event.session_id.clone());
            if stop==Some("progress") { cancelled.store(true,Ordering::SeqCst); }
        });
        let result=match answer {
            Ok(_)=>"ready",
            Err(RunError::Cancelled)=>"cancelled",
            Err(RunError::Timeout)=>"timeout",
            Err(_)=>"other",
        };
        let observed=json!([result,connection.sent,progress,connection.reads]);
        let wanted=&case["expected"];
        if &observed!=wanted { divergence.push(format!("{} expected {wanted}, got {observed}",case["case"])); }
    }
    assert!(divergence.is_empty(),"{}",divergence.join("\n"));
}
'''.replace("REPLACE_LIVE_CONTROL",actual)
archive = ticket / "🗑️generated/ia-U7YPEZ/files"
toolchain = Path.home() / ".rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin"
linker = toolchain / "lib/rustlib/aarch64-apple-darwin/bin/rust-lld"
with tempfile.TemporaryDirectory(prefix="cancel-receive-", dir=ticket / "🗑️generated") as scratch:
    path = Path(scratch) / "probe"
    args = [
        str(toolchain / "bin/rustc"), "--edition=2021", "--test",
        "-Zunstable-options", "-Clinker-flavor=darwin-lld", f"-Clinker={linker}",
        f"-Ldependency={archive}", "-o", str(path), "-",
        *[f"--extern=serde_json={archive}/libserde_json-456b6909a53a04c5.{suffix}" for suffix in ("rlib","rmeta")],
    ]
    env = {**os.environ,"SDKROOT":"/Library/Developer/CommandLineTools/SDKs/MacOSX26.5.sdk","SEMIO_DASHBOARD_CANCEL_RECEIVE_FIXTURE":str(fixture)}
    subprocess.run(args,input=rust,text=True,env=env,check=True)
    raise SystemExit(subprocess.run([path,"--nocapture"],env=env,check=False).returncode)
