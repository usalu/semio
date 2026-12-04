"""Compile the current native planner and its changed library inputs against the cached release dependencies."""
from pathlib import Path
import os
import json
import subprocess
import sys
import tomllib

workspace=Path.cwd()
ticket=Path(__file__).resolve().parent
generated=ticket/"🗑️generated"
cached=generated/"optimized/release/deps"
out=generated/"planner-leaf"
out.mkdir(exist_ok=True)
rustc=os.environ["SEMIO_LEAF_RUSTC"]
modules=workspace/"🧰️framework/🛍️products/🦑️repo/🔨️modules"
local={}
crates=[workspace/"🧰️framework/🔨️modules/🧬️schema/✅️validator",modules/"🏠️workspace",modules/"🏃️test-runner"]

fingerprints=cached.parent/".fingerprint"
runner_receipt=max(fingerprints.glob("semio-framework-repo-test-runner-*/test-lib-*.json"), key=lambda p:p.stat().st_mtime_ns)
def dependencies(receipt):
    return {entry[1]:entry[-1] for entry in json.loads(receipt.read_text())["deps"]}
def recorded(name, fingerprint):
    for response in fingerprints.glob("*/lib-"+name):
        if int.from_bytes(bytes.fromhex(response.read_text()),"little")==fingerprint:
            return response
    raise ValueError(f"missing compiler fingerprint for {name}")
runner_dependencies=dependencies(runner_receipt)
for directory in crates:
    manifest=directory/"📦️packages/🦀️rust/Cargo.toml"
    table=tomllib.loads(manifest.read_text())
    name=table["package"]["name"].replace("-","_")
    test=directory==crates[-1]
    result=out/("runner-tests" if test else "lib"+name+".rlib")
    args=[rustc,"--crate-name",name,"--edition=2021","-C","debuginfo=0","-C","metadata=repo_leaf_check","-L","dependency="+str(cached),"-L","dependency="+str(out)]
    args+=["--test"] if test else ["--crate-type=rlib"]
    receipt=runner_receipt if test else recorded(name,runner_dependencies[name]).with_suffix(".json")
    for dep, identity in dependencies(receipt).items():
        if dep in local:
            lib=local[dep]
        else:
            package=recorded(dep,identity).parent.name
            lib=cached/("lib"+dep+"-"+package.rsplit("-",1)[1]+".rlib")
        args+=["--extern",dep+"="+str(lib)]
    env={**os.environ,"CARGO_MANIFEST_DIR":str(manifest.parent),"CARGO_PKG_VERSION":"0.1.0"}
    subprocess.run([*args,manifest.parent/table["lib"]["path"],"-o",result],env=env,check=True)
    if directory == crates[0] and "--runner-only" not in sys.argv:
        test_receipt = max(fingerprints.glob("semio-framework-schema-validator-*/test-lib-*.json"), key=lambda path: path.stat().st_mtime_ns)
        test_args = [*args[:args.index("--crate-type=rlib")], "--test"]
        for dep, identity in dependencies(test_receipt).items():
            package = recorded(dep, identity).parent.name
            lib = cached / ("lib" + dep + "-" + package.rsplit("-", 1)[1] + ".rlib")
            test_args += ["--extern", dep + "=" + str(lib)]
        tests = out / "validator-tests"
        subprocess.run([*test_args, manifest.parent/table["lib"]["path"], "-o", tests], env=env, check=True)
        subprocess.run([tests, "--test-threads=1"], cwd=manifest.parent, env=env, check=True, timeout=60)
    local[name]=result
subprocess.run([result,"--test-threads=1"],cwd=manifest.parent,env=env,check=True,timeout=60)
