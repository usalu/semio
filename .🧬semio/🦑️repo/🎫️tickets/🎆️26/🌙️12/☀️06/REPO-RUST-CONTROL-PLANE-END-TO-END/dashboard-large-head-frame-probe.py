from pathlib import Path
import json
import os
import sqlite3
import subprocess
import sys
import tempfile

ticket = Path(__file__).resolve().parent
dashboard = Path("🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard").resolve()
fixture = dashboard / "🧪️tests/🧫️fixtures/✉️ipc/large-head-frame-receive.json"
if "--sqlite" in sys.argv:
    cases = json.loads(fixture.read_text(encoding="utf-8"))
    with sqlite3.connect(":memory:") as db:
        db.execute("create table bands (ordinal integer primary key, size integer, high integer)")
        for case in cases:
            db.execute("delete from bands")
            high=0
            for index,size in enumerate(case["frameKiB"]):
                high+=size
                db.execute("insert into bands values (?,?,?)",(index,size,high))
            read=decoded=consumed=peak=most=0
            for _ in range(case["turns"]):
                allowed=db.execute("""
                  SELECT min(:remain,256,max(8192,coalesce(
                    (select size from bands where ordinal=:decoded),0))-:pending)
                """,{"remain":case["availableKiB"]-read,"decoded":decoded,"pending":read-consumed}).fetchone()[0]
                read+=allowed
                most=max(most,allowed)
                peak=max(peak,read-consumed)
                newly=db.execute("""
                  SELECT count(*),coalesce(max(high),:previous) FROM (
                    SELECT high FROM bands WHERE ordinal>=:decoded AND high<=:read ORDER BY ordinal LIMIT 256
                  )
                """,{"decoded":decoded,"previous":consumed,"read":read}).fetchone()
                decoded+=newly[0]
                consumed=newly[1]
            got=[read,decoded,read-consumed,peak,most,True]
            assert got==case["expected"],(case["case"],got)
    print(f"SQLite verified {len(cases)} bounded frame-receive traces.")
    raise SystemExit(0)

s = (dashboard / "🌀️daemon/👥️clients/🦀️.rs").read_text(encoding="utf-8")
first=s.index("    pub fn receive(")
receive=s[first:s.index("    fn decode(",first)]
bounds="\n".join(line for line in s.splitlines() if line.startswith(("const FRAMES_PER_TURN:","const READ_BYTES:","const UNREAD_BYTES:")))
s = (dashboard / "🌀️daemon/✉️ipc/🦀️.rs").read_text(encoding="utf-8")
maxframe=next(line for line in s.splitlines() if line.startswith("pub const MAX_FRAME_BYTES:"))
first=s.index("fn frame_body_length(")
encoder=s[first:s.index("/// 🧾️ One control frame",first)]
first=s.index("#[derive(Default)]",s.index("/// 🪣 A receive buffer"))
buffer=s[first:s.index("pub fn write_control(",first)]
rust = r'''
use serde_json::{json,Value};
use std::io;

mod ipc {
LIVE_IPC
}
mod code { pub const PROTOCOL:&str="protocol"; }
enum Inbound { Decoded(u8,usize), Rejected(&'static str, String) }
struct Stream {
    bytes:Vec<u8>,
    read:usize,
    visible:usize,
    chunk:usize,
}
impl Stream {
    fn try_read(&mut self, data:&mut [u8])->io::Result<Option<usize>> {
        let count=data.len().min(self.chunk).min(self.visible-self.read);
        if count==0 { return Ok(None); }
        data[..count].copy_from_slice(&self.bytes[self.read..self.read+count]);
        self.read+=count;
        Ok(Some(count))
    }
}
struct Client { stream:Stream, inbound:ipc::FrameBuffer }
LIVE_BOUNDS
impl Client {
    fn decode(kind:u8,payload:&[u8])->Inbound {
        assert_eq!(payload.first(),Some(&kind));
        Inbound::Decoded(kind,payload.len()+5)
    }
LIVE_RECEIVE
}
#[test]
fn the_exact_headless_receive_can_finish_one_large_head_frame() {
    let path=std::env::var("SEMIO_DASHBOARD_LARGE_HEAD_FIXTURE").unwrap();
    let cases:Value=serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap();
    let mut divergence=Vec::new();
    for case in cases.as_array().unwrap() {
        let sizes:Vec<_>=case["frameKiB"].as_array().unwrap().iter().map(|n|n.as_u64().unwrap() as usize*1024).collect();
        let mut bytes=Vec::with_capacity(sizes.iter().sum());
        for (frame,size) in sizes.iter().copied().enumerate() {
            let tag=frame as u8+1;
            bytes.extend(ipc::frame(tag,&vec![tag;size-5]).unwrap());
        }
        let visible=case["availableKiB"].as_u64().unwrap() as usize*1024;
        assert!(visible<=bytes.len());
        let mut client=Client{stream:Stream{read:0,bytes,visible,chunk:case["peerChunkKiB"].as_u64().unwrap() as usize*1024},
            inbound:ipc::FrameBuffer::default()};
        let mut open=true;
        let mut seen=Vec::new();
        let mut seat=0;
        let mut peak=0;
        for _ in 0..case["turns"].as_u64().unwrap() {
            let before=client.stream.read;
            let pending=client.inbound.pending();
            let (events,current)=client.receive();
            let transferred=client.stream.read-before;
            peak=peak.max(pending+transferred);
            seat=seat.max(transferred);
            open &= current;
            for event in events {
                match event {
                    Inbound::Decoded(tag,bytes)=>{ assert_eq!(tag as usize,seen.len()+1);seen.push(bytes); }
                    Inbound::Rejected(code,message)=>panic!("{code}: {message}"),
                }
            }
        }
        assert_eq!(seen,&sizes[..seen.len()]);
        let got=json!([client.stream.read/1024,seen.len(),client.inbound.pending()/1024,peak/1024,seat/1024,open]);
        if got!=case["expected"] {
            divergence.push(format!("{} expected {}, got {got}",case["case"],case["expected"]));
        }
    }
    assert!(divergence.is_empty(),"{}",divergence.join("\n"));
}
'''.replace("LIVE_IPC",maxframe+"\n"+encoder+buffer).replace("LIVE_RECEIVE",receive).replace("LIVE_BOUNDS",bounds)
archive = ticket / "🗑️generated/ia-U7YPEZ/files"
toolchain = Path.home() / ".rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin"
linker = toolchain / "lib/rustlib/aarch64-apple-darwin/bin/rust-lld"
with tempfile.TemporaryDirectory(prefix="large-head-", dir=ticket / "🗑️generated") as scratch:
    path = Path(scratch) / "probe"
    args = [
        str(toolchain / "bin/rustc"), "--edition=2021", "--test",
        "-Zunstable-options", "-Clinker-flavor=darwin-lld", f"-Clinker={linker}",
        f"-Ldependency={archive}", "-o", str(path), "-",
        *[f"--extern=serde_json={archive}/libserde_json-456b6909a53a04c5.{suffix}" for suffix in ("rlib","rmeta")],
    ]
    env = {**os.environ,"SDKROOT":"/Library/Developer/CommandLineTools/SDKs/MacOSX26.5.sdk","SEMIO_DASHBOARD_LARGE_HEAD_FIXTURE":str(fixture)}
    subprocess.run(args,input=rust,text=True,env=env,check=True)
    raise SystemExit(subprocess.run([path,"--nocapture"],env=env,check=False).returncode)
