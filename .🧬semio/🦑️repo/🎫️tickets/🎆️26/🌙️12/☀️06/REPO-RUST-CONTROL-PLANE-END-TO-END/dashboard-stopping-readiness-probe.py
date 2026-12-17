from pathlib import Path
import json
import os
import sqlite3
import subprocess
import sys
import tempfile

ticket = Path(__file__).resolve().parent
dashboard = Path("🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard").resolve()
fixture = dashboard / "🧪️tests/🧫️fixtures/🔎️launcher/stopping-readiness.json"
if "--sqlite" in sys.argv:
    cases = json.loads(fixture.read_text(encoding="utf-8"))
    sql = """
    SELECT
    CASE WHEN status='failed' THEN 'ended' ELSE 'ready' END,
    CASE WHEN status='failed' THEN 'ended'
      WHEN status='running' AND (NOT probe OR address) THEN 'ready'
      WHEN status='exited' THEN IIF(code=0 AND NOT probe,'ready','ended') ELSE 'wait' END,
    CASE status WHEN 'failed' THEN 'ended' WHEN 'exited' THEN 'ready' ELSE 'wait' END,
    CASE WHEN status='exited' AND gate AND code=0 THEN 'ready'
      WHEN status IN ('failed','exited') THEN 'ended'
      WHEN status='running' AND NOT gate AND (address OR NOT probe) THEN 'ready' ELSE 'wait' END
    FROM (SELECT json_extract(:row,'$.status') status, json_extract(:row,'$.probe') probe,
      json_extract(:row,'$.address') address, json_extract(:row,'$.gate') gate, json_extract(:row,'$.code') code)
    """
    with sqlite3.connect(":memory:") as db:
        for case in cases:
            got = list(db.execute(sql, {"row":json.dumps(case)}).fetchone())
            assert got == case["expected"], (case["case"],got)
    print(f"SQLite verified {len(cases)} readiness traces across both consumers.")
    raise SystemExit(0)

def extract(path, begin, end):
    source = (dashboard / path).read_text(encoding="utf-8")
    first = source.index(begin)
    return source[first:source.index(end,first)]

client = extract("🌀️daemon/🕹️control/🦀️.rs", "fn satisfied(", "/// 🛫️")
daemon = extract("🌀️daemon/🧠️supervisor/🦀️.rs", "    fn readiness(", "    fn advance_group(")
rust = r'''
use serde_json::{json,Value};

#[derive(Clone,Copy,PartialEq,Eq)]
#[allow(dead_code)]
enum SessionStatus { Pending, Running, Stopping, Exited, Failed, Interrupted, TimedOut }
#[derive(Clone,Copy)]
enum Wait { Accepted, Ready, Exit }
mod ipc { pub const GATE_VERB:&str="gate"; }
struct Label { verb:&'static str }
struct Command { label:Label, ready:Option<()> }
struct SessionInfo { status:SessionStatus, code:Option<i32>, ready_url:Option<&'static str>, command:Command }
struct Live { info:SessionInfo }
struct Supervisor { sessions:std::collections::BTreeMap<&'static str,Live> }
impl Supervisor {
PRODUCTION_DAEMON
}
PRODUCTION_CLIENT

#[test]
fn exit_and_ready_waits_consume_current_service_state() {
    let path=std::env::var("SEMIO_DASHBOARD_STOP_READY_FIXTURE").unwrap();
    let cases:Value=serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap();
    let outcome=|value|match value { Some(true)=>"ready", Some(false)=>"wait", None=>"ended" };
    let mut divergence=Vec::new();
    for case in cases.as_array().unwrap() {
        let status=match case["status"].as_str().unwrap() {
            "pending"=>SessionStatus::Pending,
            "running"=>SessionStatus::Running,
            "stopping"=>SessionStatus::Stopping,
            "exited"=>SessionStatus::Exited,
            "failed"=>SessionStatus::Failed,
            invalid=>panic!("invalid state {invalid}"),
        };
        let flag=|name:&str|case[name].as_bool().unwrap();
        let info=SessionInfo{status,code:case["code"].as_i64().map(|value|value as i32),
            ready_url:flag("address").then_some("http://fixture"),
            command:Command{label:Label{verb:if flag("gate"){ipc::GATE_VERB}else{"serve"}},ready:flag("probe").then_some(())}};
        let waits=[Wait::Accepted,Wait::Ready,Wait::Exit].map(|wait|outcome(satisfied(&info,wait)));
        let group=Supervisor{sessions:[("service",Live{info})].into_iter().collect()};
        let got=json!([waits[0],waits[1],waits[2],outcome(group.readiness("service"))]);
        if got!=case["expected"] { divergence.push(format!("{} expected {}, got {got}",case["case"],case["expected"])); }
    }
    assert!(divergence.is_empty(),"{}",divergence.join("\n"));
}
'''.replace("PRODUCTION_DAEMON",daemon).replace("PRODUCTION_CLIENT",client)
archive = ticket / "🗑️generated/ia-U7YPEZ/files"
toolchain = Path.home() / ".rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin"
linker = toolchain / "lib/rustlib/aarch64-apple-darwin/bin/rust-lld"
with tempfile.TemporaryDirectory(prefix="stop-ready-", dir=ticket / "🗑️generated") as scratch:
    path = Path(scratch) / "probe"
    args = [
        str(toolchain / "bin/rustc"), "--edition=2021", "--test",
        "-Zunstable-options", "-Clinker-flavor=darwin-lld", f"-Clinker={linker}",
        f"-Ldependency={archive}", "-o", str(path), "-",
        *[f"--extern=serde_json={archive}/libserde_json-456b6909a53a04c5.{suffix}" for suffix in ("rlib","rmeta")],
    ]
    env = {**os.environ,"SDKROOT":"/Library/Developer/CommandLineTools/SDKs/MacOSX26.5.sdk","SEMIO_DASHBOARD_STOP_READY_FIXTURE":str(fixture)}
    subprocess.run(args,input=rust,text=True,env=env,check=True)
    raise SystemExit(subprocess.run([path,"--nocapture"],env=env,check=False).returncode)
