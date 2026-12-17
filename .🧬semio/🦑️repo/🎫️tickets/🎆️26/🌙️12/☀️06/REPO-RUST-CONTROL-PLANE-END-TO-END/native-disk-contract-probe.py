"""🧪 Exercise the exact native admission selector with controlled publication and contract ports."""
from pathlib import Path
import json
import os
import subprocess
import sys
import tempfile

ticket = Path(__file__).parent
generated = ticket / "🗑️generated"
generated.mkdir(exist_ok=True)
source = Path(sys.argv[1]).read_text(encoding="utf-8")
rows = json.loads(Path(sys.argv[2]).read_bytes())["contractSelection"]
controller = source[source.index("fn needs_controller("):source.index("static CONTRACT:")]
selector = source[source.index("pub enum Selection "):source.index("fn progress(")]
vectors = ",\n".join(
    "(" + ",".join(json.dumps(row[key], ensure_ascii=False) for key in ("id", "program", "hasStore", "publication", "contract", "expect", "readsPublication", "readsContract")) + ")"
    for row in rows
)
harness = r"""
use std::{cell::Cell, ffi::OsStr, path::{Path, PathBuf}};

thread_local! {
    static READS: Cell<(u32,u32)> = const { Cell::new((0,0)) };
}
mod host_capacity {
    pub fn warden_directory(path:&std::path::Path)->std::path::PathBuf { path.join("warden") }
}
fn read_state(path:&Path,_:u64)->Result<Option<()>,()> {
    READS.with(|r| { let (state,policy)=r.get(); r.set((state+1,policy)); });
    match path.parent().and_then(Path::file_name).and_then(OsStr::to_str) {
        Some("fresh") => Ok(Some(())),
        Some("absent"|"stale") => Ok(None),
        _ => Err(()),
    }
}
fn policy_holds(source:&Path)->bool {
    READS.with(|r| { let (state,policy)=r.get(); r.set((state,policy+1)); });
    source == Path::new("matching")
}
""" + controller + selector + """
fn main() {
    for (id,program,store,publication,contract,expected,expected_publication,expected_contract) in [
        """ + vectors + """
    ] {
        READS.with(|r| r.set((0,0)));
        let selected=select(Path::new(contract),Path::new(publication),OsStr::new(program),store,40_000);
        let actual=match selected { Selection::Proceed=>"proceed", Selection::Retained=>"retained", Selection::Wait(Admission(path))=>{
            assert!(path.ends_with("warden")); "wait"
        }};
        let reads=READS.with(|r|r.get());
        assert_eq!((actual,reads),(expected,(expected_publication,expected_contract)),"{id}");
        println!("{id}\t{actual}\t{}\t{}",reads.0,reads.1);
    }
}
"""
with tempfile.TemporaryDirectory(prefix="disk-select-", dir=generated) as scratch:
    executable = Path(scratch) / ("probe.exe" if os.name == "nt" else "probe")
    subprocess.run(["repo", "tools", "exec", "--light", "rustc", "--", "--edition=2021", "-", "-o", executable],
                   input=harness, text=True, check=True)
    subprocess.run([executable], check=True)
