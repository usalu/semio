"""Verify the graph diagnostic against real bounded checkout observations."""
from pathlib import Path
import json
import os
import sqlite3
import subprocess
import tempfile

ticket = Path(__file__).resolve().parent
checkout = Path.cwd()
selection = checkout / "🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🔌️backends/🧭️selection"
graph = checkout / "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/🕰️generations/📖️documents"
schema = selection.parent / "🧬️schema/🔣️.json"
workspace = checkout / "🧰️framework/🔨️modules/📁️filesystem/📝️workspace/🦀️.rs"
fixture = graph / "🧪️tests/storage-admission.json"
rows = json.loads(fixture.read_bytes())
with sqlite3.connect(":memory:") as sql:
    for row in rows:
        result, = sql.execute("""
            SELECT CASE WHEN :cancel THEN 'cancelled'
                WHEN :source IN ('missing','directory') THEN 'storage-contract-unavailable'
                WHEN :source <> 'exact' THEN 'storage-contract-changed'
                WHEN :backend IS NOT NULL THEN 'storage-backend-unavailable'
                ELSE 'directory' END
            """, row).fetchone()
        assert result == row["result"], (row["name"],result,row["result"])
print(f"SQLite matched {len(rows)} storage outcomes", flush=True)

cli_fixture = graph / "🧪️tests/current-admission-diagnostics.json"
cli_rows = json.loads(cli_fixture.read_bytes())
with sqlite3.connect(":memory:") as sql:
    for row in cli_rows:
        result = sql.execute("""
            SELECT CASE WHEN :state='ready' THEN 0 WHEN :state='cancel' THEN 130 WHEN :sole THEN 1 END,
                CASE :state WHEN 'capacity' THEN 'capacity-authority-lost'
                    WHEN 'reader' THEN 'reader-contract-unverified'
                    WHEN 'language' THEN 'language-unavailable'
                    WHEN 'storage' THEN 'storage-contract-changed' END
            """, row).fetchone()
        assert result == (row["exit"], row["code"]), (row,result)
print(f"SQLite matched {len(cli_rows)} CLI admission decisions", flush=True)

source = (graph/"public_catalogue.rs").read_text()
fragment = source[source.index("pub fn storage_backend("):source.index("/// 🧾️ The complete stdout")]
final = "checked_storage_backend" in fragment
if final:
    diagnostic = '''match graph::checked_storage_backend(&root, &env, &cancelled) {
        Ok(GraphStoreBackend::Directory) => "directory",
        Err(error) => {
            if error.code() != "cancelled" {
                for language in ["en","de"] {
                    let rendered=graph::admission_diagnostic(language,error).unwrap();
                    assert!(rendered.contains(error.code()),"{rendered}");
                    assert!(!rendered.contains("--graph-policy=fresh") && !rendered.contains("private-invalid-backend") && !rendered.contains("contract.json"),"{rendered}");
                }
            }
            error.code()
        }
    }'''
else:
    diagnostic = 'if cancelled() {"cancelled"} else if graph::storage_backend(&root,&env,&cancelled).is_some() {"directory"} else {"admission"}'
probe = r'''
use serde_json::Value;
use std::{path::Path,sync::LazyLock};
#[derive(Clone,Copy,Debug)] enum GraphStoreBackend { Directory }
mod worker {
    use super::*;
    pub fn wire()-> &'static Value {
        static LIVE:LazyLock<Value>=LazyLock::new(|| {
            let mut value:Value=serde_json::from_str(include_str!(WORKER)).unwrap();
            value["definitions"]["Ingress"]["const"]["storageSchema"]="contract.json".into();
            value
        });
        &LIVE
    }
}
mod graph { use super::*; STORAGE_FRAGMENT }
fn main(){
    let root=std::env::var("SEMIO_DIAGNOSTIC_FIXTURE").unwrap();
    let rows:Value=serde_json::from_str(include_str!(FIXTURE)).unwrap();
    let expected=include_bytes!(SCHEMA);
    let mut failures=0;
    for (index,row) in rows.as_array().unwrap().iter().enumerate() {
        let root=Path::new(&root).join(index.to_string());
        std::fs::create_dir(&root).unwrap();
        let contract=root.join("contract.json");
        match row["source"].as_str().unwrap() {
            "exact"=>std::fs::write(&contract,expected).unwrap(),
            "changed"=>{let mut bytes=expected.to_vec();bytes[0]=b'[';std::fs::write(&contract,bytes).unwrap();},
            "short"=>std::fs::write(&contract,&expected[..expected.len()-1]).unwrap(),
            "long"=>std::fs::write(&contract,[expected.as_slice(),b" "].concat()).unwrap(),
            "directory"=>std::fs::create_dir(&contract).unwrap(),
            "missing"=>(),
            _=>unreachable!(),
        }
        let env=|name:&str|(name=="SEMIO_NATIVE_STORAGE_BACKEND").then(||row["backend"].as_str().map(str::to_owned)).flatten();
        let cancelled=||row["cancel"]==true;
        let actual=DIAGNOSTIC;
        if row["result"]!=actual {eprintln!("{} expected {}, got {actual}",row["name"],row["result"]);failures+=1;}
    }
    assert_eq!(failures,0);
}
'''
def literal(path): return json.dumps(str(path),ensure_ascii=False)
probe = (probe.replace("STORAGE_FRAGMENT",fragment).replace("WORKER",literal(graph/"📡️worker/🔣️.json"))
         .replace("FIXTURE)",literal(fixture)+")").replace("SCHEMA)",literal(schema)+")").replace("DIAGNOSTIC;",diagnostic+";"))


if final:
    cli_source = (graph.parents[2] / "🗂️queries/🦀️.rs").read_text()
    start = cli_source.index("        let contract = || bounded_file")
    end = cli_source.index("        let budget = machine_state::path",start)
    cli_fragment = cli_source[start:end]
    cli_probe = r'''
mod version {
    use super::*;
    pub fn language_protocol(_: &Path,_:&Value)->Result<(),()> {
        if CLI_STATE.with(|value|*value.borrow()=="language"){Err(())}else{Ok(())}
    }
    pub fn system_languages()->Vec<String>{Vec::new()}
    pub fn language(_: &(),_: &[Value],_ :&[String],_: &dyn Fn(&str)->Option<String>,_: impl Fn()->Vec<String>)->Result<&'static str,()> { Ok("en") }
}
mod semio_framework_repo_profile {
    use super::*;
    pub fn mark(_: &str,code:Option<&'static str>){ PROFILE.with(|value|*value.borrow_mut()=code); }
}
use std::{cell::RefCell, io::Write};
thread_local! {
    static CLI_STATE: RefCell<String> = const { RefCell::new(String::new()) };
    static PROFILE: RefCell<Option<&'static str>> = const { RefCell::new(None) };
    static STDERR: RefCell<Vec<u8>> = const { RefCell::new(Vec::new()) };
}
struct WorkerOutput;
impl WorkerOutput {
    fn stderr(_: &dyn Fn()->bool)->std::io::Result<Self>{Ok(Self)}
}
impl Write for WorkerOutput {
    fn write(&mut self,bytes:&[u8])->std::io::Result<usize>{STDERR.with(|value|value.borrow_mut().extend_from_slice(bytes));Ok(bytes.len())}
    fn flush(&mut self)->std::io::Result<()>{Ok(())}
}
struct Run(Vec<u8>);
impl Run {
    fn copy(&mut self,bytes:&[u8]){self.0.extend_from_slice(bytes)}
}
fn check_cli(root: &Path) {
    use graph as public_catalogue;
    use graph::CurrentAdmissionRefusal::{Cancelled, CapacityAuthorityLost, LanguageUnavailable, ReaderContractUnverified};
    const LIVE:&str="worker.json";
    let cases:Value=serde_json::from_slice(include_bytes!(CLI_FIXTURE)).unwrap();
    for row in cases.as_array().unwrap() {
        let state=row["state"].as_str().unwrap();
        CLI_STATE.with(|value|*value.borrow_mut()=state.to_owned());
        PROFILE.with(|value|*value.borrow_mut()=None);
        STDERR.with(|value|value.borrow_mut().clear());
        let root=&root.join(if state=="storage"{"1"}else{"0"});
        let authority=||state!="capacity";
        let interrupt:&dyn Fn()->bool=&||state=="cancel";
        let bounded_file=|_:&Path,_:u64|(!matches!(state,"reader"|"cancel")).then(||graph::CONTRACT.as_bytes().to_vec());
        let registry=&serde_json::json!({"languages":["en","de"]});
        let args=&[];
        let env:&dyn Fn(&str)->Option<String>=&|_|None;
        let sole_reader=row["sole"]==true;
        let mut owned_record=Some(Run(Vec::new()));
        let record=&mut owned_record;
        let mut run=|| {
            CLI_ADMISSION_BLOCK
            Some(0)
        };
        let observed=run();
        let code=PROFILE.with(|value|*value.borrow());
        let text=STDERR.with(|value|String::from_utf8(value.borrow().clone()).unwrap());
        assert_eq!(observed.map(i64::from),row["exit"].as_i64(),"{}",row["name"]);
        assert_eq!(code,row["code"].as_str(),"{}",row["name"]);
        assert_eq!(owned_record.unwrap().0,text.as_bytes());
        if observed==Some(1) {
            assert!(text.contains(code.unwrap()) && text.contains(" / ") && !text.contains("--graph-policy=fresh"),"{text}");
        } else {
            assert!(text.is_empty(),"{}",row["name"]);
        }
    }
}
'''
    cli = cli_probe.replace("CLI_FIXTURE", literal(cli_fixture)).replace("CLI_ADMISSION_BLOCK",cli_fragment)
    probe = probe.replace("mod graph { use super::*;", "mod graph { use super::*; pub const CONTRACT: &str = include_str!("+literal(graph/"📡️worker/🔣️.json")+");")
    probe += cli
    probe = probe.replace('    assert_eq!(failures,0);','    assert_eq!(failures,0); check_cli(Path::new(&root));')
archive = ticket / "🗑️generated/ia-U7YPEZ/files"
toolchain = Path.home() / ".rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin"
linker = toolchain / "lib/rustlib/aarch64-apple-darwin/bin/rust-lld"
rustc = toolchain / "bin/rustc"
def extern(name, stamp):
    return [f"--extern={name}={archive}/lib{name}-{stamp}.{suffix}" for suffix in ("rlib","rmeta")]
with tempfile.TemporaryDirectory(prefix="ga-",dir=ticket / "🗑️generated") as scratch:
    work = Path(scratch)
    workspace_rlib = work / "libsemio_framework_filesystem_workspace.rlib"
    selection_rlib = work / "libsemio_framework_native_storage_backend_selection.rlib"
    binary = work / "probe"
    env = {**os.environ,"SDKROOT":"/Library/Developer/CommandLineTools/SDKs/MacOSX26.5.sdk","SEMIO_DIAGNOSTIC_FIXTURE":scratch}
    base = [str(rustc),"--edition=2021", "-Aunused",f"-Ldependency={archive}"]
    serde = extern("serde_json","456b6909a53a04c5")
    subprocess.run(base+["--crate-name=semio_framework_filesystem_workspace","--crate-type=rlib",
                         *extern("semio_framework_hash","506ac8cc54f113db"),str(workspace),"-o",str(workspace_rlib)],env=env,check=True)
    subprocess.run(base+["--crate-name=semio_framework_native_storage_backend_selection","--crate-type=rlib",
                         *serde,str(selection/"🦀️.rs"),"-o",str(selection_rlib)],env=env,check=True)
    subprocess.run(base+["-Zunstable-options","-Clinker-flavor=darwin-lld",f"-Clinker={linker}",*serde,
                         f"--extern=semio_framework_native_storage_backend_selection={selection_rlib}",
                         f"--extern=semio_framework_filesystem_workspace={workspace_rlib}","-o",str(binary),"-"],
                   input=probe,text=True,env=env,check=True)
    subprocess.run([binary],env=env,check=True)
print(f"Rust matched {len(rows)} graph storage outcomes and {len(cli_rows) if final else 0} CLI decisions")
