from pathlib import Path
import json
import os
import subprocess
import tempfile

ticket = Path(__file__).resolve().parent
dashboard = Path("🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard").resolve()
fixture = dashboard / "🧪️tests/🧫️fixtures/🔎️launcher/service-readiness.json"
sessions = dashboard / "🖥️terminal/📡️sessions/🦀️.rs"
source = sessions.read_text(encoding="utf-8").split("    pub fn start(", 1)[1]
first = source.index("        for member in group.requires.iter_mut()")
last = source.index("        if self.link.pending.len()", first)
prepare = source[first:last]
assert "group.requires.iter_mut().chain(group.members.iter_mut())" in prepare
assert source.index("        let message = group.message();", last)>last

rust = r'''
use serde_json::Value;

#[derive(Clone,Copy)]
struct Size { width:u16, height:u16 }
#[derive(Clone)]
struct Command { command_id:String, cols:u16, rows:u16 }
#[derive(Clone)]
struct Member { command:Command }
struct Group { requires:Vec<Member>, members:Vec<Member> }
#[allow(dead_code)]
struct Session { status:Status, command:Command }
#[allow(dead_code)]
enum Status { Pending, Running, Stopping, Exited }
impl Status {
    #[allow(dead_code)]
    fn live(&self)->bool { !matches!(self,Self::Exited) }
}
struct Terminal {
    #[allow(dead_code)]
    sessions:std::collections::BTreeMap<String,Session>,
}
impl Terminal {
    fn prepare(&self,group:&mut Group,size:Size) {
LIVE_PREPARATION
    }
}

#[test]
fn live_launcher_preparation_keeps_every_declared_service() {
    let source=std::env::var("SEMIO_DASHBOARD_RECUR_FIXTURE").unwrap();
    let fixture:Value=serde_json::from_slice(&std::fs::read(source).unwrap()).unwrap();
    let service=fixture["service"].as_str().unwrap();
    let launch=fixture["launch"].as_str().unwrap();
    let command=|id:&str|Command{command_id:id.to_owned(),cols:80,rows:24};
    let mut missing=Vec::new();
    for case in fixture["cases"].as_array().unwrap() {
        let local=match case["status"].as_str() {
            Some("pending")=>Some(Status::Pending),
            Some("running")=>Some(Status::Running),
            Some("stopping")=>Some(Status::Stopping),
            Some("exited")=>Some(Status::Exited),
            None=>None,
            other=>panic!("unmodeled session state {other:?}"),
        };
        let terminal=Terminal{sessions:local.into_iter().map(|status|("service".into(),Session{status,command:command(service)})).collect()};
        let mut group=Group{requires:vec![Member{command:command(service)}],members:vec![Member{command:command(launch)}]};
        terminal.prepare(&mut group,Size{width:93,height:31});
        assert_eq!(group.members[0].command.command_id,launch);
        assert_eq!((group.members[0].command.cols,group.members[0].command.rows),(93,31));
        if let [member]=group.requires.as_slice() {
            assert_eq!(member.command.command_id,service);
            assert_eq!((member.command.cols,member.command.rows),(93,31));
        } else {
            missing.push(case["name"].as_str().unwrap());
        }
    }
    assert!(missing.is_empty(),"dropped service in {missing:?}");
}
'''.replace("LIVE_PREPARATION",prepare)
archive = ticket / "🗑️generated/ia-U7YPEZ/files"
toolchain = Path.home() / ".rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin"
linker = toolchain / "lib/rustlib/aarch64-apple-darwin/bin/rust-lld"
with tempfile.TemporaryDirectory(prefix="svc-", dir=ticket / "🗑️generated") as scratch:
    path = Path(scratch) / "probe"
    args = [
        str(toolchain / "bin/rustc"), "--edition=2021", "--test",
        "-Zunstable-options", "-Clinker-flavor=darwin-lld", f"-Clinker={linker}",
        f"-Ldependency={archive}", "-o", str(path), "-",
        *[f"--extern=serde_json={archive}/libserde_json-456b6909a53a04c5.{suffix}" for suffix in ("rlib","rmeta")],
    ]
    env = {**os.environ,"SDKROOT":"/Library/Developer/CommandLineTools/SDKs/MacOSX26.5.sdk","SEMIO_DASHBOARD_RECUR_FIXTURE":str(fixture)}
    subprocess.run(args,input=rust,text=True,env=env,check=True)
    raise SystemExit(subprocess.run([path,"--nocapture"],env=env,check=False).returncode)
