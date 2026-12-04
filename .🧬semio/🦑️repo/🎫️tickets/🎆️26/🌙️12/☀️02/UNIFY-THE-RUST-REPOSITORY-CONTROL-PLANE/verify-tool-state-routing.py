"""Exercise the actual Rust tool host partition and Python resolver with the live registry."""
from pathlib import Path
import json
import os
import subprocess

root = Path.cwd()
ticket = Path(__file__).resolve().parent
generated = ticket / "🗑️generated"
tools = next(root.glob("🧰️framework/*products/*repo/*modules/*cli/*repo-cli/*tools/🦀️.rs"))
machine = next(root.glob("🧰️framework/🔨️modules/*process/*build/*machine-state/🦀️.rs"))
registry = next(root.glob("🧰️framework/🔨️modules/*process/*tools/🔣️.json"))
toolchains = next(root.glob("🧰️framework/🔨️modules/*process/*build/*toolchains/🔣️.json"))
src = tools.read_text()
quote = lambda path: json.dumps(str(path), ensure_ascii=False)
ns = next(tools.parents[1].glob("*script-runtime/*namespace/🦀️.rs"))
runtime = (ns.parents[1] / "🦀️.rs").read_text()
pin = next(tools.parent.glob("*pin/🦀️.rs"))
native = next(root.glob("🧰️framework/🔨️modules/*process/*tools/*native-compiler/*schema/🔣️.json"))
core = src[src.index("fn array("):src.index("pub(crate) struct NativeProvider")]
segment = src[src.index("fn provisioned_segment("):src.index("fn inventory(")]
program = """
mod repo_cli {
#[path=@MACHINE@] pub mod machine_state;
pub mod script_runtime {
use std::path::{Component,Path,PathBuf};
@CLEAN@
#[path=@NS@] pub mod namespace;
}
pub mod tools {
use serde_json::{json,Value};
use std::fs;
use std::path::{Path,PathBuf};
mod version { pub(super) type Environment<'a> = &'a dyn Fn(&str) -> Option<String>; }
#[path=@PIN@] mod pin;
const TOOLCHAINS:&str=include_str!(@TOOLCHAINS@);
const NATIVE_COMPILER:&str=include_str!(@NATIVE@);
@CORE@
@SEGMENT@
pub fn verify() {
    let registry: Value=serde_json::from_str(include_str!(@REGISTRY@)).unwrap();
    let root=std::env::current_dir().unwrap();
    let observe=|state:PathBuf| {
        let env=|name:&str| if name=="SEMIO_MACHINE_STATE_DIRECTORY" {Some(path_text(&state))} else {std::env::var(name).ok()};
        let platform=match std::env::consts::OS {"macos"=>"darwin","windows"=>"win32",other=>other};
        let arch=match std::env::consts::ARCH {"aarch64"=>"arm64","x86_64"=>"x64",other=>other};
        let host=Host{pins:Default::default(),root:&root,registry:&registry,platform,arch,runtime:None,env:&env};
        let mut rows=Vec::new();
        for entry in array(&registry["tools"]) {
            let value=host.resolve(entry,0);
            let command=value.command.map(|command|json!([command.path,command.prefix,command.suffix]));
            rows.push(json!({"id":entry["id"],"command":command,"source":value.source,"tried":value.tried,"pin":value.pin}));
        }
        rows
    };
    let original=observe(root.clone());
    let alias=observe(root.join("unused").join(".."));
    assert_eq!(original,alias);
    let python=alias.iter().find(|row|row["id"]=="python").unwrap();
    assert_eq!(python["source"],"managed-python");
    assert!(Path::new(python["command"][0].as_str().unwrap()).is_file());
    println!("{} complete resolver rows match; selected {}",alias.len(),python["command"][0]);
}
}
}
fn main(){ repo_cli::tools::verify(); }
"""
for key,value in {"MACHINE":quote(machine), "NS":quote(ns), "PIN":quote(pin), "REGISTRY":quote(registry),
                  "TOOLCHAINS":quote(toolchains), "NATIVE":quote(native), "CORE":core, "SEGMENT":segment,
                  "CLEAN":runtime[runtime.index("fn clean_path("):runtime.index("fn build_version(")]}.items():
    program=program.replace("@"+key+"@",value)
source=generated/"tool-state.rs"
source.write_text(program)
exe=generated/("tool-state.exe" if os.name=="nt" else "tool-state")
deps=generated/"optimized/release/deps"
args=["rustc","--edition=2021",source,"-o",exe,"-L","dependency="+str(deps)]
for name in ["serde_json","semio_framework_schema_validator"]:
    rlib=max(deps.glob("lib"+name+"-*.rlib"),key=lambda path:path.stat().st_mtime_ns)
    args.extend(["--extern",name+"="+str(rlib)])
subprocess.run(args,env={**os.environ,"OUT_DIR":str(generated/"namespace-fields")},check=True)
subprocess.run([exe],check=True)
