from pathlib import Path
import json
import os
import sqlite3
import subprocess
import sys
import tempfile

ticket = Path(__file__).resolve().parent
dashboard = Path("🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard").resolve()
fixture = dashboard / "🧪️tests/🧫️fixtures/🔎️launcher/task-list-deadline.json"
if "--sqlite" in sys.argv:
    cases = json.loads(fixture.read_text(encoding="utf-8"))
    sql = """
    WITH RECURSIVE events AS (
       SELECT key AS idx, json_extract(value,'$.ms') AS stamp, json_extract(value,'$.kind') AS kind,
              json_extract(value,'$.rows') AS rows, json_extract(value,'$.overrun') AS overshot
       FROM json_each(:events)
    ), receipts AS (
       SELECT *, CASE WHEN overshot THEN 0 ELSE stamp END AS floor FROM events
    ), schedule(step, planned, at, bound, next, polls, outcome) AS (
       SELECT 0,0,0,0,0,json_array(),NULL
       UNION ALL
       SELECT step+1, 1-planned,
       CASE WHEN NOT planned THEN at WHEN r.floor<=bound THEN r.stamp ELSE bound END,
       CASE WHEN NOT planned THEN min(at+50,:budget) ELSE bound END,
       CASE WHEN planned AND r.floor<=bound THEN next+1 ELSE next END,
       CASE WHEN NOT planned THEN json_insert(polls,'$[#]',min(50,:budget-at)) ELSE polls END,
       CASE WHEN planned AND r.floor<=bound AND r.stamp<:budget THEN
            CASE r.kind WHEN 'last' THEN 'ok' WHEN 'disconnect' THEN 'other' END END
       FROM schedule s LEFT JOIN receipts r ON r.idx=s.next
       WHERE outcome IS NULL AND (planned OR at<:budget)
    ), terminal AS (
       SELECT coalesce(outcome,'timeout') AS result, polls, next FROM schedule ORDER BY step DESC LIMIT 1
    )
    SELECT result,
       CASE WHEN result='ok' THEN (
         SELECT json_group_array(name) FROM (
           SELECT r.value AS name FROM events e,json_each(e.rows) r
           WHERE e.idx<terminal.next AND e.kind IN ('more','last') ORDER BY e.idx,r.key
         )
       ) ELSE json_array() END,polls
    FROM terminal
    """
    with sqlite3.connect(":memory:") as db:
        for case in cases:
            result, names, polls = db.execute(sql, {"events":json.dumps(case["events"]),"budget":case["withinMs"]}).fetchone()
            observed = [result,json.loads(names),json.loads(polls)]
            assert observed == case["expected"], (case["case"],observed)
    print(f"SQLite verified {len(cases)} bounded task-list traces.")
    raise SystemExit(0)

source = (dashboard / "🌀️daemon/🕹️control/🦀️.rs").read_text(encoding="utf-8")
first = source.index("pub fn tasks(")
end = source.index("/// 🕰️",first)
actual = next(line for line in source.splitlines() if line.startswith("const POLL:"))+"\n"+source[first:end]
rust = r'''
use serde_json::{json,Value};
use std::cell::Cell;
use std::collections::VecDeque;
use std::io;
use std::time::Duration;

thread_local! { static TICK:Cell<u64>=const { Cell::new(0) }; }
#[derive(Clone,Copy,PartialEq,Eq,PartialOrd,Ord)]
struct Instant(u64);
impl Instant {
    fn now()->Self { Self(TICK.get()) }
    #[allow(dead_code)]
    fn elapsed(&self)->Duration { Duration::from_millis(TICK.get()-self.0) }
}
impl std::ops::Add<Duration> for Instant {
    type Output=Self;
    fn add(self,other:Duration)->Self { Self(self.0+other.as_millis() as u64) }
}
#[derive(Clone)]
pub struct SessionInfo { session_id:String }
enum ClientMsg { List {} }
enum ServerMsg { Sessions{sessions:Vec<SessionInfo>,more:bool} }
enum Message { Control(ServerMsg), Disconnected(String), Other }
pub struct Connection {
    events:VecDeque<(u64,bool,Message)>,
    polls:Vec<u64>,
    requested:bool,
}
impl Connection {
    fn send(&mut self, message:&ClientMsg)->io::Result<()> {
        assert!(matches!(message,ClientMsg::List {}));
        assert!(!self.requested);
        self.requested=true;
        Ok(())
    }
    fn receive(&mut self,within:Duration)->io::Result<Vec<Message>> {
        assert!(self.requested);
        let duration=within.as_millis() as u64;
        self.polls.push(duration);
        let until=TICK.get()+duration;
        if self.events.front().is_some_and(|(stamp,overrun,_)|*overrun||*stamp<=until) {
            let (stamp,_,message)=self.events.pop_front().unwrap();
            TICK.set(stamp);
            return Ok(vec![message]);
        }
        TICK.set(until);
        Ok(Vec::new())
    }
}
REPLACE_LIVE_CONTROL

#[test]
fn the_exact_headless_task_list_obeys_its_total_budget() {
    let path=std::env::var("SEMIO_DASHBOARD_LIST_DEADLINE_FIXTURE").unwrap();
    let cases:Value=serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap();
    let mut divergence=Vec::new();
    for case in cases.as_array().unwrap() {
        TICK.set(0);
        let events=case["events"].as_array().unwrap().iter().map(|event| {
            let sessions=||event["rows"].as_array().unwrap().iter().map(|row|{
                SessionInfo{session_id:row.as_str().unwrap().into()}
            }).collect();
            let message=match event["kind"].as_str().unwrap() {
                "last"=>Message::Control(ServerMsg::Sessions{sessions:sessions(),more:false}),
                "more"=>Message::Control(ServerMsg::Sessions{sessions:sessions(),more:true}),
                "disconnect"=>Message::Disconnected("fixture transport disconnected".into()),
                "noise"=>Message::Other,
                invalid=>panic!("invalid fixture frame {invalid}"),
            };
            (event["ms"].as_u64().unwrap(),event["overrun"].as_bool().unwrap(),message)
        }).collect();
        let mut connection=Connection{requested:false,events,polls:Vec::new()};
        let result=tasks(&mut connection,Duration::from_millis(case["withinMs"].as_u64().unwrap()));
        assert!(connection.requested);
        let (status,names)=match result {
            Ok(rows)=>("ok",rows.into_iter().map(|row|row.session_id).collect::<Vec<_>>()),
            Err(error) if error.kind()==io::ErrorKind::TimedOut=>("timeout",Vec::new()),
            Err(_)=>("other",Vec::new()),
        };
        let observed=json!([status,names,connection.polls]);
        let wanted=&case["expected"];
        if &observed!=wanted { divergence.push(format!("{} expected {wanted}, got {observed}",case["case"])); }
    }
    assert!(divergence.is_empty(),"{}",divergence.join("\n"));
}
'''.replace("REPLACE_LIVE_CONTROL",actual)
archive = ticket / "🗑️generated/ia-U7YPEZ/files"
toolchain = Path.home() / ".rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin"
linker = toolchain / "lib/rustlib/aarch64-apple-darwin/bin/rust-lld"
with tempfile.TemporaryDirectory(prefix="list-deadline-", dir=ticket / "🗑️generated") as scratch:
    path = Path(scratch) / "probe"
    args = [
        str(toolchain / "bin/rustc"), "--edition=2021", "--test",
        "-Zunstable-options", "-Clinker-flavor=darwin-lld", f"-Clinker={linker}",
        f"-Ldependency={archive}", "-o", str(path), "-",
        *[f"--extern=serde_json={archive}/libserde_json-456b6909a53a04c5.{suffix}" for suffix in ("rlib","rmeta")],
    ]
    env = {**os.environ,"SDKROOT":"/Library/Developer/CommandLineTools/SDKs/MacOSX26.5.sdk","SEMIO_DASHBOARD_LIST_DEADLINE_FIXTURE":str(fixture)}
    subprocess.run(args,input=rust,text=True,env=env,check=True)
    raise SystemExit(subprocess.run([path,"--nocapture"],env=env,check=False).returncode)
