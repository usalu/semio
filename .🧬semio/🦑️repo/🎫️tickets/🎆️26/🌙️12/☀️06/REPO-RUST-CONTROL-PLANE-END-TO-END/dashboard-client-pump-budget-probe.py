from pathlib import Path
import json
import os
import sqlite3
import subprocess
import sys
import tempfile

ticket = Path(__file__).resolve().parent
dashboard = Path("🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard").resolve()
fixture = dashboard / "🧪️tests/🧫️fixtures/✉️ipc/shared-client-pump-budget.json"
if "--sqlite" in sys.argv:
    cases = json.loads(fixture.read_text(encoding="utf-8"))
    with sqlite3.connect(":memory:") as db:
        db.execute("create table frames (ord integer primary key, tag text, size integer)")
        for case in cases:
            db.execute("delete from frames")
            frames=[]
            if case["front"] is not None:
                tag, size = case["front"]
                frames.append([tag,size-case["sentKiB"]])
            frames.extend(case["control"])
            frames.extend(row for row in [case["resync"],case["agent"]] if row is not None)
            frames.extend(case["output"])
            db.executemany("insert into frames values(?,?,?)",
                [(index,*frame) for index,frame in enumerate(frames)])
            cursor=0
            remaining=sum(size for _,size in frames)
            results=[]
            for capacity in case["transportKiB"]:
                transferred=min(4096,remaining,capacity if capacity is not None else 4096)
                limit=cursor+transferred
                fragments=db.execute("""
                WITH bands AS (
                  SELECT ord,tag,size,SUM(size) OVER (ORDER BY ord) AS high FROM frames
                )
                SELECT tag,min(high,:limit)-max(high-size,:cursor) AS sent
                FROM bands WHERE high>:cursor AND high-size<:limit AND sent>0 ORDER BY ord
                """,{"cursor":cursor,"limit":limit}).fetchall()
                results.append([transferred==4096,[list(row) for row in fragments]])
                cursor=limit
                remaining-=transferred
            assert results==case["expected"],(case["case"],results)
            assert remaining==0
    print(f"SQLite verified {len(cases)} per-client delivery budgets and byte sequences.")
    raise SystemExit(0)

s = (dashboard / "🌀️daemon/👥️clients/🦀️.rs").read_text(encoding="utf-8")
first=s.index("    pub fn pump(")
actual = next(line for line in s.splitlines() if line.startswith("const PUMP_BYTES:"))+"\n"
actual += s[first:s.index("    fn next_frame",first)]
frame_type = s[s.index("enum OutboundFrame"):s.index("/// 🖥️ One attached view.")]
rust = r'''
use serde_json::{json,Value};
use std::collections::{BTreeMap, VecDeque};
use std::io;
use std::sync::Arc;

struct Stream {
    left:usize,
    largest_offer:usize,
    accepted:Vec<(u8,usize)>,
}
impl Stream {
    fn try_write(&mut self, data:&[u8])->io::Result<usize> {
        self.largest_offer=self.largest_offer.max(data.len());
        let count=data.len().min(self.left);
        if count>0 {
            self.left-=count;
            let tag=data[0];
            assert!(data[..count].iter().all(|byte|*byte==tag));
            if let Some((previous,total))=self.accepted.last_mut().filter(|(previous,_)|*previous==tag) {
                assert_eq!(*previous,tag);
                *total+=count;
            } else {
                self.accepted.push((tag,count));
            }
        }
        Ok(count)
    }
}
pub trait Outputs {
    fn infos(&self)->Vec<Vec<u8>>;
    fn next(&mut self)->Option<Vec<u8>>;
}
struct Source { resync:Vec<Vec<u8>>, output:VecDeque<Vec<u8>> }
impl Outputs for Source {
    fn infos(&self)->Vec<Vec<u8>> { self.resync.clone() }
    fn next(&mut self)->Option<Vec<u8>> { self.output.pop_front() }
}
LIVE_FRAME_TYPE
struct Watch { frame:Option<Arc<Vec<u8>>> }
struct Client {
    fleet:Option<Watch>,subs:BTreeMap<String, ()>,
    sent:usize,front:OutboundFrame,control:VecDeque<OutboundFrame>,agent_jobs_frame:Option<Vec<u8>>,resync:bool,stream:Stream,
}
impl Client {
    fn list_attached(&mut self, frames:Vec<Vec<u8>>) { self.control.extend(frames.into_iter().map(OutboundFrame::Owned)); }
    fn next_frame(&mut self,outputs:&mut dyn Outputs,_:&mut Vec<String>)->io::Result<Option<Vec<u8>>> { Ok(outputs.next()) }
LIVE_PUMP
}
fn frame(input:&Value)->Option<Vec<u8>> {
    if input.is_null() { return None; }
    Some(vec![input[0].as_str().unwrap().as_bytes()[0]; input[1].as_u64().unwrap() as usize*1024])
}

#[test]
fn the_exact_headless_pump_limits_every_view_turn() {
    let path=std::env::var("SEMIO_DASHBOARD_CLIENT_PUMP_FIXTURE").unwrap();
    let cases:Value=serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap();
    let mut divergence=Vec::new();
    for case in cases.as_array().unwrap() {
        let frames=|name:&str|case[name].as_array().unwrap().iter().map(|row|frame(row).unwrap()).collect::<VecDeque<_>>();
        let mut client=Client{stream:Stream{left:0,largest_offer:0,accepted:Vec::new()},
            sent:case["sentKiB"].as_u64().unwrap() as usize*1024,front:OutboundFrame::Owned(frame(&case["front"]).unwrap_or_default()),
            control:frames("control").into_iter().map(OutboundFrame::Owned).collect(),agent_jobs_frame:frame(&case["agent"]),fleet:None,subs:BTreeMap::new(),resync:!case["resync"].is_null()};
        let mut source=Source{resync:frame(&case["resync"]).into_iter().collect(),output:frames("output")};
        let turns=case["transportKiB"].as_array().unwrap().iter().map(|capacity| {
            client.stream.left=capacity.as_u64().map_or(usize::MAX,|value|value as usize*1024);
            client.stream.largest_offer=0;
            let more=client.pump(&mut source).unwrap();
            let sent=std::mem::take(&mut client.stream.accepted);
            if sent.iter().map(|(_,n)|n).sum::<usize>()>PUMP_BYTES || client.stream.largest_offer>PUMP_BYTES {
                divergence.push(format!("{} exceeded the byte allowance",case["case"]));
            }
            let fragments:Vec<_>=sent.into_iter().map(|(tag,bytes)|json!([char::from(tag).to_string(), bytes/1024])).collect();
            json!([more,fragments])
        }).collect::<Vec<_>>();
        let got=json!(turns);
        if got!=case["expected"] {
            divergence.push(format!("{} expected {}, got {got}",case["case"],case["expected"]));
        }
    }
    assert!(divergence.is_empty(),"{}",divergence.join("\n"));
}
'''.replace("LIVE_PUMP",actual.replace(next(line for line in actual.splitlines() if line.startswith("const PUMP_BYTES:"))+"\n",""))
rust=actual.splitlines()[0]+"\n"+rust.replace("LIVE_FRAME_TYPE",frame_type)
archive = ticket / "🗑️generated/ia-U7YPEZ/files"
toolchain = Path.home() / ".rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin"
linker = toolchain / "lib/rustlib/aarch64-apple-darwin/bin/rust-lld"
with tempfile.TemporaryDirectory(prefix="pump-budget-", dir=ticket / "🗑️generated") as scratch:
    path = Path(scratch) / "probe"
    args = [
        str(toolchain / "bin/rustc"), "--edition=2021", "--test",
        "-Zunstable-options", "-Clinker-flavor=darwin-lld", f"-Clinker={linker}",
        f"-Ldependency={archive}", "-o", str(path), "-",
        *[f"--extern=serde_json={archive}/libserde_json-456b6909a53a04c5.{suffix}" for suffix in ("rlib","rmeta")],
    ]
    env = {**os.environ,"SDKROOT":"/Library/Developer/CommandLineTools/SDKs/MacOSX26.5.sdk","SEMIO_DASHBOARD_CLIENT_PUMP_FIXTURE":str(fixture)}
    subprocess.run(args,input=rust,text=True,env=env,check=True)
    raise SystemExit(subprocess.run([path,"--nocapture"],env=env,check=False).returncode)
