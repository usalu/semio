"""🏗️ Regenerate the release source-boundary inputs using the live package build scripts."""
from pathlib import Path
import hashlib
import json
import os
import subprocess
import sys
from urllib.parse import unquote, urlsplit

t=Path(__file__).resolve().parent
g=t/"🗑️generated"
root=Path.cwd()
platform=sys.argv[1]
directory=g/"workspace-language-envelope"
units=json.loads((directory/(platform+"-graph.json")).read_bytes())["units"]
rustc=Path.home()/".rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustc"
deps=g/"linux-release/verified-cargo/b7ef04a3aa14dc3c/release/deps"
names={"semio-framework-capacity-schema","semio-framework-repo-fleet-worker-report","semio-framework-repo-launcher-workspaces","semio-framework-repo-mcp"}
products={"semio-framework-repo-cli":str(g/"current-native-root-build")}
target={"linux":"aarch64-unknown-linux-musl","windows":"x86_64-pc-windows-msvc","macos":"aarch64-apple-darwin"}[platform]
host=directory/platform/"host-libraries"
host.mkdir(parents=True,exist_ok=True)
libraries={}
def library_for(index):
    if index in libraries:return libraries[index]
    unit=units[index]
    name=unit["target"]["name"]
    proc=unit["target"]["kind"]==["proc-macro"]
    suffix=".dylib" if proc else ".rlib"
    cached=list(deps.glob("lib"+name+"-*"+suffix))
    if cached:
        result,=cached
    else:
        assert unit["pkg_id"].startswith("path+file:") and (proc or unit["target"]["kind"]==["lib"]),name
        result=host/("lib"+name+suffix)
        package=Path(unquote(urlsplit(unit["pkg_id"].partition("#")[0].removeprefix("path+")).path))
        cmd=[rustc,"--edition="+unit["target"]["edition"],"--crate-name",name,"--crate-type="+("proc-macro" if proc else "rlib"),"-L","dependency="+str(deps),"-L","dependency="+str(host)]
        if proc:cmd+=["--extern","proc_macro"]
        for feature in unit["features"]:cmd+=["--cfg",'feature="'+feature+'"']
        for dep in unit["dependencies"]:cmd+=["--extern",dep["extern_crate_name"]+"="+str(library_for(dep["index"]))]
        subprocess.run([*cmd,unit["target"]["src_path"],"-o",result],cwd=package,env=dict(os.environ,CARGO_MANIFEST_DIR=str(package),CARGO_PKG_VERSION="0.1.0"),check=True)
    libraries[index]=result
    return result
for u in units:
    name=u["pkg_id"].rsplit("#",1)[1].split("@")[0]
    if name not in names or u["mode"]!="build" or u["target"]["kind"]!=["custom-build"]:continue
    src=Path(u["target"]["src_path"])
    package=Path(unquote(urlsplit(u["pkg_id"].partition("#")[0].removeprefix("path+")).path))
    assert (package/"Cargo.toml").is_file()
    dest=directory/platform/name
    out=dest/"out"
    out.mkdir(parents=True,exist_ok=True)
    env=dict(os.environ,CARGO_MANIFEST_DIR=str(package),OUT_DIR=str(out),TARGET=target,HOST="aarch64-apple-darwin",PROFILE="release",CARGO_CFG_TARGET_OS=platform)
    if platform!="macos" and "--reuse-host" in sys.argv[2:]:
        host_units=json.loads((directory/"macos-graph.json").read_bytes())["units"]
        other,=[unit for unit in host_units if unit["pkg_id"]==u["pkg_id"] and unit["target"]==u["target"] and unit["mode"]=="build"]
        def inputs(unit,graph):
            return sorted((dep["extern_crate_name"],graph[dep["index"]]["pkg_id"],graph[dep["index"]]["features"]) for dep in unit["dependencies"])
        assert other["features"]==u["features"] and inputs(other,host_units)==inputs(u,units)
        program=directory/"macos"/name/"generate"
        assert program.is_file()
    else:
        cmd=[rustc,"--edition="+u["target"]["edition"],"--crate-name","build_script_build","-L","dependency="+str(deps),"-L","dependency="+str(host)]
        for dep in u["dependencies"]:
            library=library_for(dep["index"])
            cmd+=["--extern",dep["extern_crate_name"]+"="+str(library)]
        program=dest/"generate"
        subprocess.run([*cmd,src,"-o",program],cwd=package,env=env,check=True)
    subprocess.run([program],cwd=package,env=env,check=True)
    files={p.name:hashlib.sha256(p.read_bytes()).hexdigest() for p in out.iterdir() if p.is_file()}
    assert files and name not in products
    products[name]=str(out)
    print(json.dumps({"package":name,"files":files}),flush=True)
assert set(products)==names|{"semio-framework-repo-cli"}
(directory/(platform+"-pinned-generators.json")).write_text(json.dumps(products))
