"""🌀 Link the current lifecycle leaves with identity-verified artifacts from the managed release."""

import hashlib
import json
import os
from pathlib import Path
import subprocess
import sys
import time

g,root=map(Path,sys.argv[1:3])
preview="--plan" in sys.argv[3:]
link_only="--link-only" in sys.argv[3:]
endpoint="--endpoint" in sys.argv[3:]
base=g/"routes/dw/release"
stage=base/"endpoint" if endpoint else base
deps=base/"deps"
if not preview:stage.mkdir(exist_ok=True)
inventory=json.loads((g/"routes/dashboard-release-closure.json").read_bytes())
assert not inventory["missing"]
metadata_file=g/"dashboard-workspace-metadata.log"
raw=metadata_file.read_bytes()
cargo=json.loads(raw[raw.index(b'{"packages"'):])
packages={p["name"]:p for p in cargo["packages"]}
configured=next(Path.home().glob(".rustup/toolchains/*/bin/rustc"))
repo=Path.home()/".local/bin/repo"
lld=configured.parent.parent/"lib/rustlib/aarch64-apple-darwin/bin/rust-lld"
sdk=Path("/Library/Developer/CommandLineTools/SDKs/MacOSX26.sdk")
assert (sdk/"usr/lib/libSystem.tbd").is_file()
domain=root/"🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard"
wire="semio_framework_repo_dashboard_wire"
labels="semio_framework_repo_dashboard_labels"
daemon="semio_framework_repo_dashboard_daemon"
workspace="semio_framework_filesystem_workspace"
lookup={}
for name,rows in inventory["roots"].items():
 assert len(rows)==1
 lookup[name]=inventory["archives"][rows[0][0]][3]
outputs={}
verified={}
if link_only:
    log=g/"routes"/("dashboard-endpoint-lifecycle-build.log" if endpoint else "dashboard-release-lifecycle-final.log")
    for line in log.read_text().splitlines():
        if line.startswith('{"artifact":'):
            record=json.loads(line)
            verified[Path(record["artifact"])]=record["sha256"]

def wait_for_small_link(minimum):
    deadline=time.monotonic()+44
    while True:
        if (g/"live-status-dashboard-cli.log").exists():
            print("Common Cargo build has started",flush=True)
            sys.exit(75)
        status=json.loads(subprocess.check_output([repo,"--repo",root,"--lang=en","capacity","status","--json"],timeout=6))
        room=status["evaluation"]["headroomMegabytes"]
        if room>=minimum:
            print("Observed policy headroom",room,flush=True)
            return
        if time.monotonic()>=deadline:
            print("Observed policy headroom",room,flush=True)
            sys.exit(75)
        time.sleep(4)


def locate(crate, graph):
    names=[name for name in graph if name.rsplit("-",1)[0]==crate]
    if not names:return None
    assert len(names)==1,(crate,names)
    file=deps/f"lib{names[0]}.rlib"
    assert file.is_file(),file
    return file

def link(source,name,output,exposed,library):
    cmd=[configured,source,"--edition=2021","--crate-name",name,"-C","debuginfo=0","-C","debug-assertions=no",
         "-L",f"dependency={deps}","-L",f"dependency={stage}","-o",output]
    if library:
        cmd+=["--crate-type=rlib","-C","codegen-units=1","-C","metadata=dashboard-runtime-proof"]
    else:
        cmd+=["-Zunstable-options","-C",f"linker={lld}","-C","linker-flavor=darwin-lld",
              "-C","link-arg=--thinlto-jobs=1","-C","link-arg=--threads=1","-C","link-arg=--lto-O0"]
    for alias,path in exposed.items():
        cmd+=["--extern",f"{alias}={path}"]
        meta=path.with_suffix(".rmeta")
        if meta.is_file():cmd+=["--extern",f"{alias}={meta}"]
    print(json.dumps({"crate":name,"source":str(source),"dependencies":len(exposed)}),flush=True)
    if not preview:
        wait_for_small_link(1024)
        subprocess.run(["/usr/bin/time","-l",*cmd],cwd=stage,env=dict(os.environ,SDKROOT=str(sdk)),check=True)
        print(json.dumps({"artifact":str(output),"sha256":hashlib.sha256(output.read_bytes()).hexdigest()}),flush=True)

for name in (wire,labels,daemon):
    cargo_package=packages[name.replace("_","-")]
    includes={}
    for dependency in cargo_package["dependencies"]:
        if dependency["kind"] is not None:continue
        crate=dependency["name"].replace("-","_")
        alias=(dependency["rename"] or dependency["name"]).replace("-","_")
        if crate in outputs:
            includes[alias]=outputs[crate]
        else:
            archive=locate(crate,lookup[labels] if name==wire and crate==workspace else lookup[name])
            if archive is not None:includes[alias]=archive
    source=next(Path(target["src_path"]) for target in cargo_package["targets"] if target["kind"]==["lib"])
    output=stage/f"lib{name}.rlib"
    if link_only:
        assert hashlib.sha256(output.read_bytes()).hexdigest()==verified.get(output),output
    else:
        link(source,name,output,includes,True)
    outputs[name]=output

source=stage/"lifecycle.rs"
if not preview:
    source.write_text(r'''fn main() -> std::io::Result<()> {
    use std::path::Path;
    use std::sync::atomic::AtomicBool;

    let arguments: Vec<_> = std::env::args_os().skip(1).collect();
    if arguments.len() != 4 || arguments[0] != "daemon" || arguments[2] != "--root" {
        return Err(std::io::Error::other("expected daemon serve|status --root PATH"));
    }
    let root = Path::new(&arguments[3]);
    match arguments[1].to_str() {
        Some("serve") => dashboard_daemon::lifecycle::serve(root, &AtomicBool::new(true)),
        Some("status") => {
            let language = std::env::var("SEMIO_LANGUAGE").map_err(std::io::Error::other)?;
            let locale = ui_locale::Locale::from_language_tag(&language).map_err(std::io::Error::other)?;
            print!("{}", dashboard_daemon::lifecycle::status(root, dashboard_labels::labels(locale)));
            Ok(())
        }
        _ => Err(std::io::Error::other("expected daemon serve or status")),
    }
}
''')
link(source,"semio",stage/"semio",{"dashboard_daemon":outputs[daemon],
    "dashboard_labels":outputs[labels],"ui_locale":locate("semio_ui_locale",lookup[labels])},False)
