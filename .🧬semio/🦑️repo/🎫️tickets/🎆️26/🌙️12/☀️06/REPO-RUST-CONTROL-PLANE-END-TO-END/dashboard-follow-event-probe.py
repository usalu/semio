from pathlib import Path
import os
import subprocess
import tempfile

ticket = Path(__file__).resolve().parent
dashboard = Path("🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard").resolve()
fixture = dashboard / "🧪️tests/🧫️fixtures/📜️logs/follow-events.json"
source = (dashboard / "🌀️daemon/🕹️control/🦀️.rs").read_text(encoding="utf-8")
definitions = "\n".join(line for line in source.splitlines() if line.startswith(("const POLL:", "const QUIET:")))
start = source.index("#[derive", source.index("/// 🏳️ How a followed session"))
end = source.index("pub use super::ipc::TaskAction as Action",start)
actual = definitions+"\n"+source[start:end]
rust = r'''
use serde_json::{json, Value};
use std::cell::Cell;
use std::collections::VecDeque;
use std::io::{self,Write};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

thread_local! { static TICK:Cell<u64>=const { Cell::new(0) }; }
#[derive(Clone,Copy)]
struct Instant(u64);
impl Instant {
    fn now()->Self { Self(TICK.get()) }
    fn elapsed(&self)->Duration { Duration::from_millis(TICK.get()-self.0) }
}

#[derive(Clone,Copy,Debug,Eq,PartialEq)]
enum Status { Running, Exited }
impl Status { fn live(&self)->bool { self==&Self::Running } }
#[derive(Clone,Debug,Eq,PartialEq)]
struct SessionInfo { session_id:String,status:Status }
enum ClientMsg { Subscribe { session_id:String } }
#[allow(dead_code)]
enum ServerMsg {
    SessionChanged{session:Box<SessionInfo>},
    ReplayComplete{session_id:Option<String>},
    SessionRemoved{session_id:String},
    Error{message:String},
}
enum Message { Output{session_id:String,data:Vec<u8>}, Control(ServerMsg), Disconnected(String) }
struct Connection {
    batches:VecDeque<(u64,Vec<Message>)>,
    reads:usize,
    subscribed:bool,
}
impl Connection {
    fn send(&mut self, message:&ClientMsg)->io::Result<()> {
        let ClientMsg::Subscribe{session_id}=message;
        assert_eq!(session_id,"target");
        assert!(!self.subscribed);
        self.subscribed=true;
        Ok(())
    }
    fn receive(&mut self,_within:Duration)->io::Result<Vec<Message>> {
        assert!(self.subscribed);
        self.reads+=1;
        if let Some((tick,messages))=self.batches.pop_front() {
            TICK.set(tick);
            return Ok(messages);
        }
        Ok(vec![Message::Disconnected("script exhausted".into())])
    }
}
fn frame(raw:&str)->Message {
    let output=|session_id:&str,text:&str|Message::Output{session_id:session_id.into(),data:text.as_bytes().to_vec()};
    if let Some(text)=raw.strip_prefix("out:") { return output("target",text); }
    let status=|session_id:&str,status|ServerMsg::SessionChanged{
        session:Box::new(SessionInfo{session_id:session_id.into(),status}) };
    Message::Control(match raw {
        "running"=>status("target",Status::Running),
        "exited"=>status("target",Status::Exited),
        "replay"=>ServerMsg::ReplayComplete{session_id:Some("target".into())},
        "removed"=>ServerMsg::SessionRemoved{session_id:"target".into()},
        "other_removed"=>ServerMsg::SessionRemoved{session_id:"other".into()},
        "other_status"=>status("other",Status::Running),
        "other_output"=>return output("other","unrelated"),
        other=>panic!("unsupported frame {other}"),
    })
}
REPLACE_LIVE_CONTROL

#[test]
fn the_exact_headless_follower_matches_neutral_event_receipts() {
    let path=std::env::var("SEMIO_DASHBOARD_FOLLOW_FIXTURE").unwrap();
    let cases:Value=serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap();
    let mut divergence=Vec::new();
    for case in cases.as_array().unwrap() {
        TICK.set(0);
        let mut connection=Connection{reads:0,subscribed:false,
            batches:case["batches"].as_array().unwrap().iter().map(|batch|{
                let frames=batch["events"].as_array().unwrap().iter().map(|event|frame(event.as_str().unwrap())).collect();
                (batch["ms"].as_u64().unwrap(),frames)
            }).collect()};
        let mut seen=Vec::new();
        let cancelled=AtomicBool::new(case["cancelled"].as_bool().unwrap_or(false));
        let result=follow(&mut connection,"target",&mut seen,case["follow"].as_bool().unwrap(),&cancelled);
        let outcome=match result {
            Ok(Followed::Cancelled)=>"cancelled",
            Ok(Followed::Alive(_))=>"alive",
            Ok(Followed::Ended(_))=>"ended",
            Err(error) if error.kind()==io::ErrorKind::NotFound=>"not_found",
            Err(_)=>"other",
        };
        let observed=json!([outcome,String::from_utf8(seen).unwrap(),connection.reads]);
        let wanted=&case["expected"];
        if &observed!=wanted { divergence.push(format!("{} expected {wanted}, got {observed}",case["case"])); }
        assert_eq!(connection.subscribed,!cancelled.load(Ordering::SeqCst));
    }
    assert!(divergence.is_empty(),"{}",divergence.join("\n"));
}
'''.replace("REPLACE_LIVE_CONTROL",actual)
archive = ticket / "🗑️generated/ia-U7YPEZ/files"
toolchain = Path.home() / ".rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin"
linker = toolchain / "lib/rustlib/aarch64-apple-darwin/bin/rust-lld"
with tempfile.TemporaryDirectory(prefix="follow-", dir=ticket / "🗑️generated") as scratch:
    path = Path(scratch) / "probe"
    args = [
        str(toolchain / "bin/rustc"), "--edition=2021", "--test",
        "-Zunstable-options", "-Clinker-flavor=darwin-lld", f"-Clinker={linker}",
        f"-Ldependency={archive}", "-o", str(path), "-",
        *[f"--extern=serde_json={archive}/libserde_json-456b6909a53a04c5.{suffix}" for suffix in ("rlib","rmeta")],
    ]
    env = {**os.environ,"SDKROOT":"/Library/Developer/CommandLineTools/SDKs/MacOSX26.5.sdk","SEMIO_DASHBOARD_FOLLOW_FIXTURE":str(fixture)}
    subprocess.run(args,input=rust,text=True,env=env,check=True)
    raise SystemExit(subprocess.run([path,"--nocapture"],env=env,check=False).returncode)
