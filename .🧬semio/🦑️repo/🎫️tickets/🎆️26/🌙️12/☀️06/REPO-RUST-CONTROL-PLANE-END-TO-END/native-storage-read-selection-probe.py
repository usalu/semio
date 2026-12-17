"""Verify the current graph and cache selection seams on neutral host vectors."""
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
cache = checkout / "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧹️cache-gc/📋️status/🎬️tasks"
workspace = checkout / "🧰️framework/🔨️modules/📁️filesystem/📝️workspace/🦀️.rs"
fixture = selection / "🧪️tests/environment.json"
assert fixture.is_file()
schema = selection.parent / "🧬️schema/🔣️.json"
definitions = json.loads(schema.read_bytes())["definitions"]
protocol = definitions["Protocol"]["const"]
rows = json.loads(fixture.read_bytes())
with sqlite3.connect(":memory:") as sql:
    for row in rows:
        env = row["environment"]
        platform = {"macos":"darwin", "windows":"win32"}.get(row["os"], row["os"])
        row["platform"] = platform
        values = {key: [part.strip() for part in env.get(key, "").split(",") if part.strip()] for key in ("require","prefer")}
        result, = sql.execute("""
            WITH backends AS (SELECT value AS backend FROM json_each(:backends)),
                 required AS (SELECT value FROM json_each(:require)),
                 preferred AS (SELECT value FROM json_each(:prefer)),
                 known AS (SELECT value FROM json_each(:known))
            SELECT (SELECT json_extract(backend,'$.id') FROM backends
            WHERE EXISTS (SELECT 1 FROM json_each(backend,'$.platforms') WHERE value=:platform)
              AND (:backend='' OR json_extract(backend,'$.id')=:backend)
              AND NOT EXISTS (SELECT value FROM required EXCEPT SELECT value FROM json_each(backend,'$.capabilities'))
              AND NOT EXISTS (SELECT value FROM preferred EXCEPT SELECT value FROM known)
            ORDER BY (SELECT count(*) FROM preferred JOIN json_each(backend,'$.capabilities') cap ON preferred.value=cap.value) DESC
            LIMIT 1)
        """, {"backends":json.dumps(protocol["backends"]), "known":json.dumps(definitions["Capability"]["enum"]),
              "platform":platform, "backend":env.get("backend",""),
              "require":json.dumps(values["require"]), "prefer":json.dumps(values["prefer"])}).fetchone()
        assert result == row["expect"], (row["name"],result,row["expect"])
print(f"SQLite matched {len(rows)} storage selections", flush=True)

def rust_string(value):
    return json.dumps(str(value),ensure_ascii=False)

def function(path, start, end):
    text = path.read_text()
    offset = text.index(start)
    return text[offset:text.index(end,offset)]

graph_function = function(graph / "public_catalogue.rs","pub fn storage_backend(","/// 🧾️ The complete stdout")
graph_function = graph_function.replace("workspace:&Path,", "fixture_os:&str,workspace:&Path,")
graph_function = graph_function.replace("checked_storage_backend(workspace,", "checked_storage_backend(fixture_os,workspace,")
graph_function = graph_function.replace('cfg!(target_os = "macos")','fixture_os == "macos"').replace('cfg!(target_os = "linux")','fixture_os == "linux"')
graph_function = graph_function.replace("std::env::consts::OS","fixture_os")
if "const STORAGE:" in graph_function:
    start = graph_function.index("include_str!(")
    end = graph_function.index(");",start)
    graph_function = graph_function[:start]+"include_str!("+rust_string(schema)+graph_function[end:]
cache_function = function(cache / "🦀️.rs","fn storage_backend(","#[derive(Serialize)]")
cache_function = cache_function.replace("fn storage_backend(","pub fn storage_backend(")
final = "select_environment" in (selection/"🦀️.rs").read_text()
if final:
    cache_function = "use semio_framework_native_storage_backend_selection::select_environment;\n"+cache_function
body = r'''
use serde_json::Value;
use std::path::Path;
use std::sync::LazyLock;
#[derive(Clone,Copy,Debug)] enum GraphStoreBackend { Directory }
mod worker {
    use super::*;
    pub fn wire()-> &'static Value {
        static LIVE:LazyLock<Value>=LazyLock::new(|| serde_json::from_str(include_str!(WORKER)).unwrap());
        &LIVE
    }
}
mod graph {
    use super::*;
    GRAPH_FUNCTION
}
mod cache {
    use super::*;
    use std::ffi::OsString;
    static STORAGE_SCHEMA:LazyLock<Value>=LazyLock::new(||serde_json::from_str(include_str!(STORAGE_SCHEMA_PATH)).unwrap());
    CACHE_FUNCTION
}
fn main(){
    let rows:Value=serde_json::from_str(&std::env::var("SEMIO_STORAGE_SELECTION_FIXTURE").unwrap()).unwrap();
    let mut failures=0;
    for row in rows.as_array().unwrap(){
        let value=|name:&str| {
            let key=match name{
                "SEMIO_NATIVE_STORAGE_BACKEND"=>"backend",
                "SEMIO_NATIVE_STORAGE_REQUIRE"=>"require",
                "SEMIO_NATIVE_STORAGE_PREFER"=>"prefer",
                _=>return None,
            };
            row["environment"][key].as_str().map(str::to_owned)
        };
        let observed_graph=graph::storage_backend(row["os"].as_str().unwrap(),Path::new("."),&value,&||false);
        let observed_cache=cache::storage_backend(row["platform"].as_str().unwrap(),&|name|value(name).map(std::ffi::OsString::from));
        for (domain,answer) in [("graph",observed_graph),("cache",observed_cache)] {
            if answer.map(|_|"directory-partition")!=row["expect"].as_str(){
                eprintln!("{domain} {} expected {}, got {answer:?}",row["name"],row["expect"]);
                failures+=1;
            }
        }
    }
    assert_eq!(failures,0);
}
'''
body = body.replace("WORKER",rust_string(graph / "📡️worker/🔣️.json"))
body = body.replace("STORAGE_SCHEMA_PATH",rust_string(schema)).replace("GRAPH_FUNCTION",graph_function).replace("CACHE_FUNCTION",cache_function)
archive = ticket / "🗑️generated/ia-U7YPEZ/files"
toolchain = Path.home() / ".rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin"
linker = toolchain / "lib/rustlib/aarch64-apple-darwin/bin/rust-lld"
rustc = toolchain / "bin/rustc"
env = {**os.environ,"SDKROOT":"/Library/Developer/CommandLineTools/SDKs/MacOSX26.5.sdk","SEMIO_STORAGE_SELECTION_FIXTURE":json.dumps(rows)}
def extern(name, stamp):
    return [f"--extern={name}={archive}/lib{name}-{stamp}.{suffix}" for suffix in ("rlib","rmeta")]
with tempfile.TemporaryDirectory(prefix="ss-",dir=ticket / "🗑️generated") as scratch:
    work = Path(scratch)
    workspace_rlib = work / "libsemio_framework_filesystem_workspace.rlib"
    selection_rlib = work / "libsemio_framework_native_storage_backend_selection.rlib"
    base = [str(rustc),"--edition=2021", "-Aunused",f"-Ldependency={archive}"]
    serde = extern("serde_json","456b6909a53a04c5")
    subprocess.run(base+["--crate-name=semio_framework_filesystem_workspace","--crate-type=rlib",
                         *extern("semio_framework_hash","506ac8cc54f113db"),str(workspace),"-o",str(workspace_rlib)],env=env,check=True)
    extra = []
    if final:
        subprocess.run(base+["--crate-name=semio_framework_native_storage_backend_selection","--crate-type=rlib",
                             *serde,str(selection / "🦀️.rs"),"-o",str(selection_rlib)],env=env,check=True)
        extra = [f"--extern=semio_framework_native_storage_backend_selection={selection_rlib}"]
    binary = work / "probe"
    subprocess.run(base+["-Zunstable-options","-Clinker-flavor=darwin-lld",f"-Clinker={linker}",*serde,*extra,
                         f"--extern=semio_framework_filesystem_workspace={workspace_rlib}","-o",str(binary),"-"],
                   input=body,text=True,env=env,check=True)
    subprocess.run([binary],env=env,check=True)
    if final:
        tests = work / "selector"
        subprocess.run(base+["--test","--crate-name=storage_selection","-Zunstable-options","-Clinker-flavor=darwin-lld",f"-Clinker={linker}",
                             *serde,str(selection / "🦀️.rs"),"-o",str(tests)],env=env,check=True)
        subprocess.run([tests,"--nocapture"],env=env,check=True)
        hash_source = checkout / "🧰️framework/🔨️modules/🔏️hash/📦️packages/🦀️rust/🦀️.rs"
        for target in ("x86_64-pc-windows-gnullvm", "aarch64-unknown-linux-musl"):
            cross = [str(rustc),"--edition=2021",f"--target={target}","--emit=metadata","--crate-type=rlib"]
            hash_metadata = work / "libsemio_framework_hash.rmeta"
            subprocess.run(cross+["--crate-name=semio_framework_hash",str(hash_source),"-o",str(hash_metadata)],env=env,check=True)
            subprocess.run(cross+["--crate-name=semio_framework_filesystem_workspace",
                                  f"--extern=semio_framework_hash={hash_metadata}",str(workspace),"-o",str(workspace_rlib.with_suffix(".rmeta"))],
                           env=env,check=True)
            print(f"Native Workspace observer type-checked for {target}",flush=True)
print(f"Rust graph and task cache match {len(rows)} storage selections")
