"""Compile the live native graph booking against deterministic ports."""
from pathlib import Path
import json
import os
import sqlite3
import subprocess
import tempfile

ticket = Path(__file__).resolve().parent
runtime = Path("🧰️framework/🛍️products/🦑️repo/🔨️modules/⌨️cli/🧭️repo-cli/🏃️script-runtime").resolve()
path = runtime / "🧪️tests/graph-fresh-booking.json"
cases = json.loads(path.read_bytes())
with sqlite3.connect(":memory:") as sql:
    for row in cases:
        observed = sql.execute("""
            SELECT CASE WHEN :cancel OR :mode IN ('stop','interrupt') THEN 130
                        WHEN :mode='deny' OR :cpu=0 THEN 1 WHEN :mode='seal-fail' THEN 7
                        WHEN :mode='output-fail' THEN 9 ELSE 0 END,
                   CASE WHEN :cancel OR :mode IN ('deny','stop') THEN 0 ELSE :cpu END,
                   NOT :cancel AND :cpu>0 AND :mode IN ('allow','output-fail')
            """, row).fetchone()
        assert observed == (row["code"], row["threads"], int(row["consumed"])), row
print(f"SQLite matched {len(cases)} booking traces", flush=True)

source = (runtime / "native_graph.rs").read_text()
booking = source[source.index("pub(super) fn with_seal"):source.index("\nfn seal(")]
probe = r'''
use serde_json::Value;
use std::path::Path;
use std::sync::atomic::{AtomicBool,AtomicU64,Ordering};
thread_local! { static MODE: std::cell::RefCell<String> = const { std::cell::RefCell::new(String::new()) }; }
static BOOKED:AtomicBool=AtomicBool::new(false);
static STOPPED:AtomicBool=AtomicBool::new(false);
static CPU:AtomicU64=AtomicU64::new(0);
static THREADS:AtomicU64=AtomicU64::new(0);
fn mode(name:&str)->bool { MODE.with(|value|*value.borrow()==name) }
mod capacity_observation {
    use super::*;
    use std::process::Command;
    pub struct Admission;
    pub struct Scope;
    impl Scope {
        pub fn stop(&self)->Option<()> { STOPPED.load(Ordering::SeqCst).then_some(()) }
        pub fn reserved_cpu(&self)->Result<u64,()> { Ok(CPU.load(Ordering::SeqCst)) }
    }
    pub fn tool_admission(root:&Path,operation:&str,kind:&str,language:&str,cargo:Option<&[String]>,bounded:bool)->Option<Admission>{
        assert_eq!((root,operation,kind,language,cargo,bounded),(Path::new("/repo"),"graph","generate","en",None,false));
        (!mode("deny")).then_some(Admission)
    }
    pub fn take_refusal()->Option<String>{Some("fixture refusal".into())}
    pub fn unrecorded_refusal(_:&str)->String{panic!("expected recorded refusal")}
    impl Admission {
        pub fn run_scoped_with_cancellation<T>(self, command:Command, cancel:&(dyn Fn()->bool+Sync),
            run:impl FnOnce(Command,&Scope)->(T,i32))->Result<T,i32>{
            assert_eq!(command.get_current_dir(),Some(Path::new("/repo")));
            assert_eq!(command.get_program(),"/repo/active/repo");
            assert_eq!(command.get_args().collect::<Vec<_>>(),["graph","--graph-policy=fresh"]);
            assert!(!cancel());
            BOOKED.store(true,Ordering::SeqCst);
            STOPPED.store(mode("stop"),Ordering::SeqCst);
            let (value,code)=run(command,&Scope);
            BOOKED.store(false,Ordering::SeqCst);
            if code==0 {Ok(value)} else {Err(code)}
        }
    }
}
mod script_runtime {
    use super::*;
    fn message_language<'a>(_:&Path,registry:&'a Value,_:&[String],_:&dyn Fn(&str)->Option<String>)->Result<&'a str,String>{
        registry["lang"].as_str().ok_or("missing locale".into())
    }
    mod native_graph {
        use super::*;
        use std::process::Command;
        pub struct Report;
        fn seal(_: &Path,_:&str,_:&dyn Fn(&str)->Option<String>,threads:usize,stop:&(dyn Fn()->bool+Sync))->Result<Report,i32>{
            assert!(BOOKED.load(Ordering::SeqCst) && !stop());
            THREADS.store(threads as u64,Ordering::SeqCst);
            if mode("interrupt"){STOPPED.store(true,Ordering::SeqCst);}
            if mode("seal-fail"){return Err(7);}
            Ok(Report)
        }
        BOOKING
    }
    pub fn invoke(cancel:bool,consumed:&mut bool)->i32 {
        native_graph::with_seal(Path::new("/repo"),Path::new("/repo/active/repo"),&["graph".into(),"--graph-policy=fresh".into()],
            &serde_json::json!({"lang":"en"}),&|_|None,&||cancel,|_,stop|{
                assert!(!stop() && BOOKED.load(Ordering::SeqCst));
                *consumed=true;
                if mode("output-fail"){Err(9)}else{Ok(())}
            }).err().unwrap_or(0)
    }
}
fn main(){
    let rows:Value=serde_json::from_slice(include_bytes!(FIXTURE)).unwrap();
    for row in rows.as_array().unwrap(){
        MODE.with(|value|*value.borrow_mut()=row["mode"].as_str().unwrap().into());
        CPU.store(row["cpu"].as_u64().unwrap(),Ordering::SeqCst);
        THREADS.store(0,Ordering::SeqCst);
        STOPPED.store(false,Ordering::SeqCst);
        let mut consumed=false;
        let code=script_runtime::invoke(row["cancel"]==true,&mut consumed);
        assert_eq!(serde_json::json!([code,THREADS.load(Ordering::SeqCst),consumed]),
            serde_json::json!([row["code"],row["threads"],row["consumed"]]),"{}",row["name"]);
        assert!(!BOOKED.load(Ordering::SeqCst));
    }
}
'''.replace("BOOKING",booking).replace("FIXTURE",json.dumps(str(path),ensure_ascii=False))

archive = ticket / "🗑️generated/ia-U7YPEZ/files"
toolchain = Path.home() / ".rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin"
linker = toolchain / "lib/rustlib/aarch64-apple-darwin/bin/rust-lld"
env = {**os.environ, "SDKROOT": "/Library/Developer/CommandLineTools/SDKs/MacOSX26.5.sdk"}
with tempfile.TemporaryDirectory(prefix="graph-booking-", dir=ticket / "🗑️generated") as scratch:
    binary = Path(scratch) / "probe"
    subprocess.run([str(toolchain / "bin/rustc"), "--edition=2021", "-Zunstable-options",
                    "-Clinker-flavor=darwin-lld", f"-Clinker={linker}", f"-Ldependency={archive}",
                    *[f"--extern=serde_json={archive}/libserde_json-456b6909a53a04c5.{suffix}" for suffix in ("rlib","rmeta")],
                    "-o", str(binary), "-"], env=env, input=probe, text=True, check=True)
    subprocess.run([binary], check=True)
print(f"Rust matched {len(cases)} booking traces")
