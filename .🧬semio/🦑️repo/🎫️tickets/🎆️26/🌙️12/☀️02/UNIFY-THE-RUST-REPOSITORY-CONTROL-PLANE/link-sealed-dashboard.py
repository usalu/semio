"""🎛 Link the sealed standalone main against the exact registered repo release dashboard rlib."""
from pathlib import Path
import hashlib,json,os,subprocess,sys
ticket=Path(__file__).parent
g=ticket/"🗑️generated"
r=g/"routes"
cut,key,*location=sys.argv[1:]
assert len(location)<=1
src=Path(location[0]).resolve() if location else Path.cwd()/".cache/s"/cut
assert src.name==cut
dashboard=src/"🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard"
entry=dashboard/"🚪️entrypoint/🦀️.rs"
receipt=json.loads((src/".snapshot.json").read_bytes())
sha=lambda f:hashlib.sha256(f.read_bytes()).hexdigest()
rows=src/".snapshot.rows"
sealed=next(row.split("\t")[2] for row in rows.read_text().splitlines() if row.startswith("f\t"+str(entry.relative_to(src))+"\t"))
assert Path(receipt["origin"]).samefile(Path.cwd())
assert sha(rows)==receipt["digest"] and sha(entry)==sealed and receipt["digest"].startswith(cut)
dirs=set()
native=set()
dashboard_rlib=None
build_log=Path(key) if Path(key).is_file() else r/("indexed-snapshot-"+key+".log")
for line in build_log.open():
 i=line.find('{"reason":')
 if i<0: continue
 try:a=json.loads(line[i:])
 except ValueError:continue
 if a["reason"]=="build-script-executed":
  native.update(x for x in a.get("linked_paths",[]) if x)
 if a["reason"]!="compiler-artifact":continue
 for name in a["filenames"]:
  path=Path(name)
  if path.is_file() and path.suffix in (".rlib",".dylib",".so"):
   dirs.add(path.parent)
   if a["target"]["name"]=="semio_framework_repo_dashboard" and a["profile"]["opt_level"]=="3":
    assert Path(a["manifest_path"]).is_relative_to(dashboard)
    dashboard_rlib=path
assert dashboard_rlib and dashboard_rlib.is_file()
out=g/("dashboard-release-"+cut)
out.mkdir(exist_ok=True)
binary=out/"semio"
rustc=subprocess.check_output(["rustup","which","rustc"],text=True).strip()
command=[rustc,"--edition=2021","--crate-name","semio",str(entry),"-C","opt-level=3","-C","debuginfo=0","-C","panic=abort","--extern","semio_framework_repo_dashboard="+str(dashboard_rlib)]
command+=["--extern","semio_framework_repo_dashboard="+str(dashboard_rlib.with_suffix(".rmeta"))]
environment=os.environ.copy()
linker=None
if sys.platform=="darwin":
 target=subprocess.check_output([rustc,"-vV"],text=True).split("host: ",1)[1].splitlines()[0]
 linker=Path(rustc).resolve().parent.parent/"lib/rustlib"/target/"bin/rust-lld"
 selected=Path(subprocess.check_output(["/usr/bin/xcrun","--show-sdk-path"],text=True).strip())
 candidates=[selected,*sorted(selected.parent.glob("MacOSX*.sdk"),reverse=True)]
 sdk=next(path for path in candidates if (path/"usr/lib/libSystem.tbd").is_file()
          and "arm64e.x1" not in (path/"usr/lib/libSystem.tbd").read_text()[:4096])
 assert linker.is_file()
 environment["SDKROOT"]=str(sdk)
 command+=["-Zunstable-options","-C",f"linker={linker}","-C","linker-flavor=darwin-lld",
           "-C","link-arg=--thinlto-jobs=1","-C","link-arg=--threads=1","-C","link-arg=--lto-O0"]
for directory in sorted(dirs):command+=["-L","dependency="+str(directory)]
for path in sorted(native):command+=["-L",path]
command+=["-o",str(binary)]
digest=sha(dashboard_rlib)
log=r/(cut+"-standalone-link.log")
with log.open("wb") as stream: status=subprocess.run(command,env=environment,stdout=stream,stderr=subprocess.STDOUT).returncode
if status: raise SystemExit(log.read_text()[-1600:])
assert sha(dashboard_rlib)==digest and sha(entry)==sealed
record=dict(binary=str(binary),executable=str(binary),sha256=sha(binary),dashboardRlib=str(dashboard_rlib),rlibSha256=digest,
            source=receipt["digest"],sourceDigest=receipt["digest"],profile="release-linked",standaloneMainSha256=sealed,
            compiler=rustc,linker=None if linker is None else str(linker),sdk=environment.get("SDKROOT"),dependencyDirectories=len(dirs))
(r/(cut+"-standalone-dashboard.json")).write_text(json.dumps(record,indent=2))
print(record)
