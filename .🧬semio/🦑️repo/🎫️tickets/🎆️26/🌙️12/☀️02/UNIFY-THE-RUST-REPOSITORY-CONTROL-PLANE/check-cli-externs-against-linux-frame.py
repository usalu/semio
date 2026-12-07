"""🦀 Type-check the actual CLI library against the completed ARM64 release dependency frame."""
from pathlib import Path
from urllib.parse import urlsplit,unquote
import hashlib,json,os,subprocess,sys
t=Path(__file__).resolve().parent
g=t/"🗑️generated"
r=g/"routes"
target="aarch64-unknown-linux-musl"
deps=g/"linux-release/verified-cargo/b7ef04a3aa14dc3c"/target/"release/deps"
tool=Path.home()/".rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin"
root=Path(sys.argv[1]).resolve(strict=True)
manifest=next(root.glob("🧰*/🛍*/🦑*/🔨*/⌨️cli/📦*/🦀*/Cargo.toml"))
env=dict(os.environ,CARGO_HOME=str(g/"cargo-home"),RUSTC=str(tool/"rustc"),RUSTC_WORKSPACE_WRAPPER="",RUSTC_WRAPPER="")
graph=json.loads(subprocess.check_output([tool/"cargo","-Z","unstable-options","build","--unit-graph","--frozen","--target",target,"--release","--manifest-path",manifest,"--bin","repo"],cwd=root.parent,env=env))["units"]
out=g/"cli-linux-extern-check";out.mkdir(exist_ok=True)
compiled={}
for name in ["semio_framework_agent_sessions","semio_framework_repo_remote_execution_status","semio_framework_repo_test_runner","semio_framework_print_tectonic_custody","semio_framework_repo_cli","repo"]:
 kind="bin" if name=="repo" else "lib"
 unit,=[u for u in graph if u["target"]["name"]==name and u["target"]["kind"]==[kind]]
 command=[str(tool/"rustc"),"--target",target,"--edition="+unit["target"]["edition"],"--emit=metadata","--crate-type="+kind,"--crate-name",name,"-C","debug-assertions=off","-L","dependency="+str(deps),"-L","dependency="+str(out),"-L","dependency="+str(deps.parents[2]/"release/deps")]
 for feature in unit["features"]:command+=["--cfg",'feature="'+feature+'"']
 for d in unit["dependencies"]:
  child=graph[d["index"]]["target"]; alias=d["extern_crate_name"]
  if child["kind"]==["custom-build"]:continue
  p=compiled.get(child["name"])
  if p is None:p,=deps.glob("lib"+child["name"]+"-*.rlib")
  command+=["--extern",alias+"="+str(p)]
 path=Path(unit["target"]["src_path"]); package=unquote(urlsplit(unit["pkg_id"].partition("#")[0].removeprefix("path+")).path)
 compiled[name]=out/("lib"+name+".rmeta")
 subprocess.run([*command,str(path),"-o",compiled[name]],cwd=root,env=dict(env,CARGO_MANIFEST_DIR=package,CARGO_PKG_VERSION="0.1.0",OUT_DIR=str(g/"current-native-root-build")),check=True)
 print(name,compiled[name].stat().st_size,hashlib.sha256(compiled[name].read_bytes()).hexdigest(),flush=True)
