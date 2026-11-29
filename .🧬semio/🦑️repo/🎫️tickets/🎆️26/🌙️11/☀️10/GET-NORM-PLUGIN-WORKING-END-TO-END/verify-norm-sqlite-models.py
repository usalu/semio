"""🧱 Compile current family model sources with Cargo's retained native framework artifacts."""
import functools
import json
import os
from pathlib import Path
import re
import sqlite3
import subprocess
import sys


build = Path(sys.argv[1]).resolve()
here = Path(__file__).resolve().parent
out = here / "🗑️generated/sqlite-models"
out.mkdir(parents=True,exist_ok=True)
root = Path("✏️s/🔌️plugins/📕️norm/🗿️artifacts")
references = {}
paths = []
for folder in build.glob("*/*/out"):
    paths.extend(("-L",f"dependency={folder}"))
    if next(folder.glob("*.a"),None): paths.extend(("-L",f"native={folder}"))
    for fp in folder.parent.glob("fingerprint/lib-*"):
        if fp.suffix: continue
        options = [file for file in folder.glob("*") if file.suffix in (".rlib",".so",".dll",".dylib")]
        if len(options)==1: references[fp.read_text().strip()]=options[0]

external = {}
for package,pattern in [("semio-s-artifact-norm-en1996","test-lib-*.json"),("semio-s-artifact-norm-en1996-model","lib-*.json")]:
    receipt=next((build/package).glob("*/fingerprint/"+pattern))
    for _,alias,_,key in json.loads(receipt.read_text())["deps"]:
        external[alias] = references[key.to_bytes(8,"little").hex()]

frontier=list(external.values())
visited=set()
while frontier:
    lib=frontier.pop()
    if lib in visited: continue
    visited.add(lib)
    receipt=next((lib.parent.parent/"fingerprint").glob("lib-*.json"))
    for _,alias,_,key in json.loads(receipt.read_text())["deps"]:
        dep=references.get(key.to_bytes(8,"little").hex())
        if dep is not None:
            external.setdefault(alias,dep)
            frontier.append(dep)

package_aliases={lib.parts[-4]:lib.name.removeprefix("lib").split("-")[0] for lib in visited}
def compile(name,source,target,externs,flags,env):
    args = ["rustc","--edition=2021","--crate-name",name,*flags,str(source),"-o",str(target),*paths,"-L",f"dependency={out}"]
    for alias,path in externs.items():
        args.extend(("--extern",f"{alias}={path}"))
        if path.suffix==".rlib" and path.with_suffix(".rmeta").exists():
            args.extend(("--extern",f"{alias}={path.with_suffix('.rmeta')}"))
    print(f"compile {name}",flush=True)
    if subprocess.call(args,env=env):raise RuntimeError(name)

def run(family):
    folder=next(root.glob("*"+family))
    manifest=folder/"Cargo.toml"
    packages={p["name"]:p for p in json.loads(subprocess.check_output(["cargo","metadata","--offline","--locked","--no-deps","--format-version=1","--manifest-path",str(manifest)]))["packages"]}
    @functools.lru_cache(None)
    def library(name):
        package=packages[name]
        alias=name.replace("-","_")
        dest=out/f"lib{alias}.rlib"
        externs={}
        for dep in package["dependencies"]:
            if dep["kind"] is not None:continue
            ident=(dep["rename"] or package_aliases.get(dep["name"],dep["name"])).replace("-","_")
            if dep["name"] not in packages and ident not in external and dep.get("path"):
                other=Path(dep["path"])/"Cargo.toml"
                metadata=json.loads(subprocess.check_output(["cargo","metadata","--offline","--no-deps","--format-version=1","--manifest-path",str(other)]))
                packages[dep["name"]]=next(p for p in metadata["packages"] if p["name"]==dep["name"])
            externs[ident]=library(dep["name"]) if dep["name"] in packages else external[ident]
        source=next(t for t in package["targets"] if "lib" in t["kind"])["src_path"]
        flags=["--crate-type=rlib","-C","debuginfo=0"]
        if "test-support" in package["features"]:flags.extend(("--cfg",'feature="test-support"'))
        compile(alias,source,dest,externs,flags,os.environ|{"CARGO_MANIFEST_DIR":str(Path(package["manifest_path"]).parent)})
        return dest
    model=library("semio-s-artifact-norm-"+family+"-model")
    projection=next(folder.glob("*standards/*1/*subsets/*any/*io/*sqlite/*snapshot"))
    fixture=next(projection.glob("*tests/*fixtures/🔣️.json")).resolve()
    with sqlite3.connect(":memory:") as db:
        db.executescript(next(projection.glob("*.sql")).read_text())
        tables,width=db.execute("select count(*), max((select count(*) from pragma_table_info(s.name))) from sqlite_schema s where type='table'").fetchone()
        size=db.execute("select sum(length(cast(name as blob)) + length(cast(sql as blob))) from sqlite_schema where type='table'").fetchone()[0]
    text=fixture.read_text()
    kind=family[0].upper()+family[1:]+"Snapshot"
    make='serde_json::from_value(serde_json::from_str::<serde_json::Value>(include_str!(env!("NORM_FIXTURE"))).unwrap()["snapshot"].clone()).unwrap()' if "snapshot" in json.loads(text) else 'semio_framework_pack_json::from_json_str(include_str!(env!("NORM_FIXTURE")),semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap()'
    source=out/f"{family}.rs"
    source.write_text(f'type Snapshot=owner::{kind};\nconst TABLES:usize={tables};\nconst MAX_COLUMNS:usize={width};\nconst SCHEMA_BYTES:usize={size};\nfn fixture()->Snapshot{{{make}}}\ninclude!(env!("NORM_SQLITE_LAWS"));\n')
    if os.environ.get("NORM_EXAMPLE_LAWS"):
        with source.open("a") as writer:writer.write('include!(env!("NORM_EXAMPLE_LAWS"));\n')
    target=out/(family+(".exe" if os.name=="nt" else ""))
    externs={alias:external[alias] for alias in ["pack","serde_json","semio_framework_pack_json","semio_os_kernel","semio_framework_test_original_snapshot_owners"]}
    compile(family,source,target,externs|{"owner":model},["--test"],os.environ|{"NORM_ASSETS":str(next(folder.glob("*standards/*1/*subsets/*any/*assets")).resolve()),"NORM_FIXTURE":str(fixture),"NORM_SQLITE_LAWS":str(here/"norm-sqlite-native-laws.rs")})
    subprocess.run([target,"--nocapture"],check=True)

failed=[]
for family in sys.argv[2:]:
    try:run(family)
    except (RuntimeError,KeyError,subprocess.CalledProcessError) as error:
        print(f"FAIL {family}: {error}",flush=True);failed.append(family)
sys.exit(bool(failed))
