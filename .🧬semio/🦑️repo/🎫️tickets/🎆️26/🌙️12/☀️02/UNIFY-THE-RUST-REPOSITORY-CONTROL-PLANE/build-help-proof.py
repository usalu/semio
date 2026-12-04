"""📖️ Rebuild the help catalogue and public CLI against one release's dependency outputs."""
from pathlib import Path
import argparse
import json
import os
import subprocess
import tomllib

ticket = Path(__file__).resolve().parent
parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("artifact_log", type=Path)
parser.add_argument("compiler", type=Path)
parser.add_argument("--source", type=Path, default=Path.cwd())
parser.add_argument("--output", default="help-compiled")
args = parser.parse_args()
root = args.source.resolve()
package = next(root.glob("*/🛍️products/🦑️repo/🔨️modules/⌨️cli/📦*/🦀️rust/Cargo.toml")).parent
manifest = tomllib.loads((package / "Cargo.toml").read_text())
build = ticket / "🗑️generated" / args.output
build.mkdir(exist_ok=True)
compiler = args.compiler
artifacts = {}
dirs = set()
out = {}
for line in args.artifact_log.read_text().splitlines():
    if not line.startswith('{"reason":'):
        continue
    info = json.loads(line)
    if info["reason"] == "build-script-executed" and "semio-framework-repo-cli@" in info["package_id"]:
        out = dict(info["env"])
    if info["reason"] != "compiler-artifact":
        continue
    for filename in info["filenames"]:
        path = Path(filename)
        if path.suffix not in (".rmeta",".rlib",".so",".dll",".dylib"):
            continue
        dirs.add(path.parent)
        name = info["target"]["name"]
        if info["profile"]["opt_level"] == "3" or name not in artifacts:
            artifacts[name] = path

base = [compiler,"--edition=2021",*[arg for directory in sorted(dirs) for arg in ("-L","dependency="+str(directory))]]
env = dict(os.environ, **out)
env.update(OUT_DIR=str(build), CARGO_MANIFEST_DIR=str(package), CARGO_PKG_VERSION="0.1.0", CARGO_PKG_NAME=manifest["package"]["name"])
def compile(source, names, flags, output, directory=package):
    extern = []
    for key in names:
        name = key.replace("-","_")
        path = artifacts[name]
        if path.suffix==".rmeta" and path.with_suffix(".rlib").is_file():
            extern.extend(("--extern",name+"="+str(path.with_suffix(".rlib"))))
        extern.extend(("--extern",name+"="+str(path)))
    subprocess.run([*base,*flags,*extern,source,"-o",output],check=True,cwd=directory,env=dict(env, CARGO_MANIFEST_DIR=str(directory)))

for name, dependency in manifest["build-dependencies"].items():
    if "path" not in dependency:
        continue
    directory = (package / dependency["path"]).resolve()
    dep = tomllib.loads((directory / "Cargo.toml").read_text())
    crate = name.replace("-", "_")
    library = build / f"lib{crate}.rlib"
    compile(dep["lib"]["path"], dep.get("dependencies", {}), ["--crate-type=rlib", "--crate-name", crate], library, directory)
    artifacts[crate] = library

compile("build.rs",manifest["build-dependencies"],["-C","lto=thin"],build/"generate")
subprocess.run([build/"generate"],check=True,cwd=package,env=env)
print("generated help index bytes",(build/"build-help-index.json").stat().st_size,flush=True)
lib = build/"libsemio_framework_repo_cli.rlib"
compile(manifest["lib"]["path"],manifest["dependencies"],["--crate-type=rlib","--crate-name","semio_framework_repo_cli","-C","opt-level=3"],lib)
artifacts["semio_framework_repo_cli"] = lib
compile(manifest["bin"][0]["path"],[*manifest["dependencies"],"semio_framework_repo_cli"],["--crate-name","repo","-C","opt-level=3","-C","lto=thin","-C","codegen-units=1"],build/"repo")
