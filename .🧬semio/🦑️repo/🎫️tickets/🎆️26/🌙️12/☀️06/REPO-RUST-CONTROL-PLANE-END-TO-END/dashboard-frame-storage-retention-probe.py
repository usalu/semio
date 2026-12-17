from pathlib import Path
import json
import os
import sqlite3
import subprocess
import sys
import tempfile

ticket = Path(__file__).resolve().parent
dashboard = Path("🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard").resolve()
fixture = dashboard / "🧪️tests/🧫️fixtures/✉️ipc/frame-storage-retention.json"
if "--sqlite" in sys.argv:
    cases = json.loads(fixture.read_text(encoding="utf-8"))
    sql = """
    WITH shape AS (SELECT json_extract(:entry,'$.headKiB') AS head,
      json_extract(:entry,'$.tailKiB') AS tail,
      json_extract(:entry,'$.prefixKiB') AS prefix,
      json_extract(:entry,'$.next') AS step
    ), original AS (
      SELECT *,head+CASE step WHEN 'scan' THEN prefix ELSE 0 END AS initial FROM shape
    ), available AS (
      SELECT *,CASE WHEN head>0 AND initial>256 AND prefix<=256 THEN prefix ELSE initial END AS capacity
      FROM original
    ), final AS (
      SELECT *,CASE WHEN max(capacity,tail)>256 THEN 0 ELSE max(capacity,tail) END AS idle FROM available
    )
    SELECT CASE WHEN capacity=0 THEN 'empty' WHEN capacity<=256 THEN 'small' ELSE 'large' END,
      prefix,capacity=initial,CASE WHEN idle=0 THEN 'empty' WHEN idle<=256 THEN 'small' ELSE 'large' END
    FROM final
    """
    with sqlite3.connect(":memory:") as db:
        for case in cases:
            stage,prefix,reused,idle=db.execute(sql,{"entry":json.dumps(case)}).fetchone()
            observed=[stage,prefix,bool(reused),idle]
            assert observed==case["expected"],(case["case"],observed)
    print(f"SQLite verified {len(cases)} frame-retention classifications.")
    raise SystemExit(0)

s = (dashboard / "🌀️daemon/✉️ipc/🦀️.rs").read_text(encoding="utf-8")
maxframe=next(line for line in s.splitlines() if line.startswith("pub const MAX_FRAME_BYTES:"))
first=s.index("fn frame_body_length(")
encoder=s[first:s.index("/// 🧾️ One control frame",first)]
first=s.index("#[derive(Default)]",s.index("/// 🪣 A receive buffer"))
buffer=s[first:s.index("pub fn write_control(",first)]
rust = r'''
#![allow(dead_code)]
use serde_json::{json,Value};

LIVE_IPC
fn make_frame(kind:u8,kib:usize)->Vec<u8> {
    if kib==0 { Vec::new() } else { frame(kind,&vec![kind;kib*1024-5]).unwrap() }
}
fn check(decoded:(u8,&[u8]),tag:u8,kib:usize) {
    let (kind,payload)=decoded;
    assert_eq!(kind,tag);
    assert_eq!(payload.len()+5,kib*1024);
    assert!(payload.iter().all(|byte|*byte==tag));
}
fn size_class(bytes:usize)->&'static str {
    if bytes==0 { "empty" } else if bytes<=256*1024 { "small" } else { "large" }
}

#[test]
fn the_exact_frame_buffer_releases_drained_large_allocations() {
    let path=std::env::var("SEMIO_DASHBOARD_RETAINED_FRAME_FIXTURE").unwrap();
    let cases:Value=serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap();
    let mut divergence=Vec::new();
    for case in cases.as_array().unwrap() {
        let field=|key:&str|case[key].as_u64().unwrap() as usize;
        let head=field("headKiB");
        let tail=field("tailKiB");
        let prefix=field("prefixKiB")*1024;
        let rest=make_frame(2,tail);
        let mut initial=make_frame(1,head);
        let scan=case["next"]=="scan";
        if scan { initial.extend_from_slice(&rest[..prefix]); }
        let mut probe=FrameBuffer::default();
        probe.extend(&initial);
        let before=probe.bytes.capacity();
        if head>0 { check(probe.next_frame().unwrap().unwrap(),1,head); }
        if scan { assert!(probe.next_frame().unwrap().is_none()); }
        else { probe.extend(&rest[..prefix]); }
        let after=probe.bytes.capacity();
        let pending=probe.pending();
        probe.extend(&rest[prefix..]);
        if tail>0 { check(probe.next_frame().unwrap().unwrap(),2,tail); }
        assert!(probe.next_frame().unwrap().is_none());
        let final_capacity=probe.bytes.capacity();
        println!("{} capacity bytes {before} -> {after} -> {final_capacity}",case["case"]);
        let got=json!([size_class(after),pending/1024,after==before,size_class(final_capacity)]);
        if got!=case["expected"] {
            divergence.push(format!("{} expected {}, got {got}",case["case"],case["expected"]));
        }
    }
    assert!(divergence.is_empty(),"{}",divergence.join("\n"));
}
'''.replace("LIVE_IPC",maxframe+"\n"+encoder+buffer)
archive = ticket / "🗑️generated/ia-U7YPEZ/files"
toolchain = Path.home() / ".rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin"
linker = toolchain / "lib/rustlib/aarch64-apple-darwin/bin/rust-lld"
with tempfile.TemporaryDirectory(prefix="frame-retention-", dir=ticket / "🗑️generated") as scratch:
    path = Path(scratch) / "probe"
    args = [
        str(toolchain / "bin/rustc"), "--edition=2021", "--test",
        "-Zunstable-options", "-Clinker-flavor=darwin-lld", f"-Clinker={linker}",
        f"-Ldependency={archive}", "-o", str(path), "-",
        *[f"--extern=serde_json={archive}/libserde_json-456b6909a53a04c5.{suffix}" for suffix in ("rlib","rmeta")],
    ]
    env = {**os.environ,"SDKROOT":"/Library/Developer/CommandLineTools/SDKs/MacOSX26.5.sdk","SEMIO_DASHBOARD_RETAINED_FRAME_FIXTURE":str(fixture)}
    subprocess.run(args,input=rust,text=True,env=env,check=True)
    raise SystemExit(subprocess.run([path,"--nocapture"],env=env,check=False).returncode)
