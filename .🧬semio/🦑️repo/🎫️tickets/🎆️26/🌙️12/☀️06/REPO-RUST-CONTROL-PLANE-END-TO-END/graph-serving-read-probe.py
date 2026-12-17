"""Verify the live serving reader with the real Workspace file observer."""
from pathlib import Path
import json
import os
import sqlite3
import subprocess
import tempfile

ticket = Path(__file__).resolve().parent
framework = Path("🧰️framework").resolve()
custody = framework / "🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/🏪️store/🔒️custody"
workspace = framework / "🔨️modules/📁️filesystem/📝️workspace/🦀️.rs"
cases = json.loads((custody / "serving-read.json").read_bytes())
with sqlite3.connect(":memory:") as sql:
    for case in cases:
        observed = sql.execute("""
            WITH result(route) AS (
                SELECT CASE :change WHEN 'cancel' THEN 'cancelled'
                    WHEN 'mounted-during' THEN 'changed' WHEN 'copy-during' THEN 'changed' WHEN 'wrong-copy-head' THEN 'changed'
                    WHEN 'oversized-copy' THEN 'unavailable' WHEN 'oversized-mounted' THEN 'retained'
                    ELSE 'serving' END
            )
            SELECT route, CASE WHEN route IN ('serving','retained') THEN 'leaf' END FROM result
        """, case).fetchone()
        assert observed == (case["route"], case["answer"]), case
print(f"SQLite matched {len(cases)} serving traces", flush=True)

source = r'''
use std::path::Path;
use std::time::Instant;
use semio_framework_filesystem_workspace::Workspace;
extern crate self as semio_framework_repo_cache_store;
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum UnavailableCheck { ServingCopyAbsent, ServingCopyIo }
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum GraphReservationError { Invalid, Cancelled, Changed, Unavailable(UnavailableCheck) }
#[derive(Clone, Copy)]
enum GraphStoreBackend { Directory }
struct GraphGenerationFiles<'a> {
    workspace: Workspace,
    cancelled: &'a dyn Fn()->bool,
}
impl<'a> GraphGenerationFiles<'a> {
    fn over(workspace:Workspace,_device:u64,_maximum:u64,cancelled:&'a dyn Fn()->bool)->Self{
        Self {workspace,cancelled}
    }
    fn visit(&self,path:&str,maximum:u64,visitor:&mut dyn FnMut(&[u8]))->Result<bool,GraphReservationError>{
        self.workspace.observe_bytes(&format!("generations/{path}"),maximum,self.cancelled,visitor)
            .map(|()|true).map_err(|error| {
                eprintln!("{error:?}");
                GraphReservationError::Unavailable(UnavailableCheck::ServingCopyIo)
            })
    }
}
struct GraphStoreRead<'a>(&'a ());
impl GraphStoreRead<'_> {
    fn with_generations<R>(&self,_:&dyn Fn()->bool,_:impl FnOnce(&GraphGenerationFiles<'_>)->Result<R,GraphReservationError>)
        ->Result<R,GraphReservationError>{ unreachable!("the fixture has no mounted store") }
    fn recheck(&self,_:&dyn Fn()->bool)->Result<(),GraphReservationError>{ unreachable!("the fixture has no mounted store") }
}
fn read_settled_repository_graph<R>(_:&Path,_:GraphStoreBackend,_:Instant,cancelled:&dyn Fn()->bool,_:&dyn Fn(&str),
    _:impl FnOnce(&GraphStoreRead<'_>)->Result<R,GraphReservationError>)->Result<R,GraphReservationError> {
    if cancelled(){Err(GraphReservationError::Cancelled)}else{Err(GraphReservationError::Unavailable(UnavailableCheck::ServingCopyAbsent))}
}
#[path=SERVING_PATH] mod serving;
'''.replace("SERVING_PATH",json.dumps(str(custody / "serving.rs"),ensure_ascii=False))

archive = ticket / "🗑️generated/ia-U7YPEZ/files"
toolchain = Path.home() / ".rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin"
linker = toolchain / "lib/rustlib/aarch64-apple-darwin/bin/rust-lld"
rustc = toolchain / "bin/rustc"
env = {**os.environ, "SDKROOT": "/Library/Developer/CommandLineTools/SDKs/MacOSX26.5.sdk"}
def extern(name, stamp):
    return [f"--extern={name}={archive}/lib{name}-{stamp}.{suffix}" for suffix in ("rlib","rmeta")]

with tempfile.TemporaryDirectory(prefix="gs-", dir=ticket / "🗑️generated") as scratch:
    work = Path(scratch)
    workspace_rlib = work / "libsemio_framework_filesystem_workspace.rlib"
    base = [str(rustc),"--edition=2021", "-Aunused", f"-Ldependency={archive}"]
    subprocess.run(base + ["--crate-name=semio_framework_filesystem_workspace","--crate-type=rlib",
                           *extern("semio_framework_hash", "506ac8cc54f113db"),
                           str(workspace),"-o",str(workspace_rlib)],env=env,check=True)
    binary = work / "probe"
    subprocess.run(base+["--test","-Zunstable-options","-Clinker-flavor=darwin-lld",f"-Clinker={linker}",
                         f"--extern=semio_framework_filesystem_workspace={workspace_rlib}",
                         *extern("semio_framework_schema_validator","46f6f121e0d19dcd"),
                         *extern("serde_json","456b6909a53a04c5"),"-o",str(binary),"-"],
                   input=source,text=True,env=env,check=True)
    subprocess.run([binary,*(os.sys.argv[1:] or ["a_retained_read_uses_the_physical_heads_that_admitted_it"]),"--nocapture"],
                   env={**env,"SEMIO_TEST_ARTIFACT_DIR":scratch},check=True)
