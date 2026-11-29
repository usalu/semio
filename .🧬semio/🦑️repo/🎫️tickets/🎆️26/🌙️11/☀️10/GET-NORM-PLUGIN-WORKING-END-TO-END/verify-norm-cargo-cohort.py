"""🦀 Relink a family's native Cargo test target from current sources and retained framework dependencies."""
import functools
import json
import os
import shlex
from pathlib import Path
import subprocess
import sys

here=Path(__file__).resolve().parent
build=Path(sys.argv[1]).resolve()
family=sys.argv[2]
test_filter=sys.argv[3] if len(sys.argv)>3 else ""
lane=os.environ.get("NORM_COHORT_LANE",family)
out=here/f"🗑️generated/cohort-{lane}"
out.mkdir(parents=True,exist_ok=True)
folder=next(Path("✏️s/🔌️plugins/📕️norm/🗿️artifacts").glob("*"+family)).resolve()
packages={p["name"]:p for p in json.loads(subprocess.check_output(["cargo","metadata","--manifest-path",str(folder/"Cargo.toml"),"--format-version=1","--no-deps","--offline","--locked"]))["packages"]}
surface=next(Path("✏️s/🔌️plugins/📕️norm/📇️registry/🧬️contract/🖥️app-surface").glob("📦️packages/🦀️rust/Cargo.toml"))
surface_packages=json.loads(subprocess.check_output(["cargo","metadata","--manifest-path",str(surface),"--format-version=1","--no-deps","--offline","--locked"]))["packages"]
packages.update({p["name"]:p for p in surface_packages if surface.resolve().parents[2] in Path(p["manifest_path"]).resolve().parents})
if os.environ.get("NORM_COHORT_SCENE"):
    scene=next(Path("✏️s/🔌️plugins/📕️norm/🎬️structural-scene").glob("📦️packages/🦀️rust/Cargo.toml")).resolve()
    scene_packages=json.loads(subprocess.check_output(["cargo","metadata","--manifest-path",str(scene),"--format-version=1","--no-deps","--offline","--locked"]))["packages"]
    packages.update({p["name"]:p for p in scene_packages if scene.parents[2] in Path(p["manifest_path"]).parents})

for retained in os.environ.get("NORM_COHORT_KEEP_RECEIPTS", "").split():
    packages.pop(retained, None)
refs={}
paths=[]
for d in build.glob("*/*/out"):
    paths.extend(("-L",f"dependency={d}"))
    if next(d.glob("*.a"),None):paths.extend(("-L",f"native={d}"))
    for fp in d.parent.glob("fingerprint/lib-*"):
        if fp.suffix:continue
        files=[f for f in d.iterdir() if f.suffix in (".rlib",".dylib",".dll",".so")]
        if len(files)==1:refs[int.from_bytes(bytes.fromhex(fp.read_text()),"little")]=fp.with_suffix(".json"),files[0]

@functools.lru_cache(None)
def build_crate(receipt,test=False):
    name=receipt.parts[-4]
    dependency_info=json.loads(receipt.read_text())
    package=packages[name]
    target=next(t for t in package["targets"] if "lib" in t["kind"])
    alias=target["name"].replace("-","_")
    dest=out/(alias+(".exe" if os.name=="nt" else "") if test else "lib"+alias+".rlib")
    if not test and name in os.environ.get("NORM_COHORT_RETAIN","").split(","):
        if not dest.is_file():raise RuntimeError(f"missing retained dependency {name}")
        print(f"using prior compiled {name}",flush=True)
        return dest
    args=["rustc","--edition",target["edition"],"--crate-name",alias,target["src_path"],"-o",str(dest),"-C","debuginfo=0","--test" if test else "--crate-type=rlib","-L",f"dependency={out}",*paths]
    if os.environ.get("NORM_COHORT_OPTIMIZE"):
        args.extend(("-C", "opt-level=3", "-C", "debug-assertions=off"))
    for feature in json.loads(dependency_info["features"]):args.extend(("--cfg",f'feature="{feature}"'))
    dependencies = [Path(package["manifest_path"])]
    for _,dep,_,fingerprint in dependency_info["deps"]:
        fp,lib=refs[fingerprint]
        if fp.parts[-4] in packages:
            lib=build_crate(fp)
        dependencies.append(lib)
        args.extend(("--extern",f"{dep}={lib}"))
        if lib.suffix==".rlib" and lib.with_suffix(".rmeta").exists():args.extend(("--extern",f"{dep}={lib.with_suffix('.rmeta')}"))
    dep_info = next((receipt.parent.parent/"out").glob("*.d"))
    recorded = shlex.split(dep_info.read_text().splitlines()[0].split(": ", 1)[1])
    dependencies.extend(folder/path for path in recorded)
    if dest.is_file() and all(path.is_file() and path.stat().st_mtime_ns <= dest.stat().st_mtime_ns for path in dependencies):
        return dest
    print(f"compile {name}",flush=True)
    env=os.environ|{"CARGO_PKG_NAME":name,"CARGO_PKG_VERSION":package["version"],"CARGO_MANIFEST_DIR":str(Path(package["manifest_path"]).parent)}
    if subprocess.call(args,env=env):raise SystemExit(name)
    return dest

entry=os.environ.get("NORM_COHORT_PACKAGE",f"semio-s-artifact-norm-{family}")
receipt=next((build/entry).glob("*/fingerprint/test-lib-*.json"))
binary=build_crate(receipt,True)
bundled_bun=next(Path(".cache/b/t/m/bun").glob("*/bun")).resolve() if os.name!="nt" else next(Path(".cache/b/t/m/bun").glob("*/bun.exe")).resolve()
env=os.environ|{"PATH":str(bundled_bun.parent)+os.pathsep+os.environ["PATH"],"CARGO_MANIFEST_DIR":str(Path(packages[entry]["manifest_path"]).parent)}
sys.exit(subprocess.call([binary,test_filter,"--test-threads=1",*shlex.split(os.environ.get("NORM_COHORT_TEST_ARGS", ""))],env=env))
