"""🔬 Try a direct crate typecheck without allocating a Cargo build store."""
from pathlib import Path
from tempfile import TemporaryDirectory
from zipfile import ZipFile
import os
import re
import subprocess
import sys
import tomllib

ticket=Path(__file__).parent
out=ticket/"🗑️generated"
linked=True
names=[arg for arg in sys.argv[1:] if not arg.startswith("--")]
frames=[arg.split("=",1)[1] for arg in sys.argv[1:] if arg.startswith("--frame-candidate=")]
assert len(frames)<=1

name="wgpu-mounted-canvas-dock-path-candidate-dec13"
from hashlib import sha256
assert sha256((out/(name+".zip")).read_bytes()).hexdigest()=="2b9d23713ec239874721041a3732c9d5fb879b5760642f436b54e24e88796554"
root=Path.cwd()
jobs=root/"🧰️framework/🔨️modules/🧵️job"
rust=["repo","tools","exec","--light","rustc","--"]
cache=(root/".cache/b/r/m/u/l/p43afb/debug/build")
workspaces=tomllib.loads((root/"Cargo.toml").read_text())["workspace"]
catalog={}
for path in jobs.rglob("Cargo.toml"):
    document=tomllib.loads(path.read_text())
    if "package" in document:
        catalog[document["package"]["name"]]=(path,document)
donor=cache/"semio-framework-job/f407eafd877c74fe/out/libsemio_framework_job-f407eafd877c74fe.rmeta"
env={**os.environ,"RUSTC_ICE":"0"}
metadata=subprocess.run(rust+["-Zls=all",str(donor)],env=env,capture_output=True,text=True,check=True)
known=dict(re.findall(r"^\d+ ([\w_]+)-([0-9a-f]{16}) hash",metadata.stdout,re.M))
with ZipFile(out/(name+".zip")) as z:
    files={root/n.removeprefix("tree/"):z.read(n).decode() for n in z.namelist() if n.startswith("tree/")}

build=("semio-framework-job-return-budget","semio-framework-job-return-book","semio-framework-job-receiving","semio-framework-job-failure","semio-framework-job-context-step","semio-framework-job-context")
if linked:
    build+=("semio-framework-job-native-turn","semio-framework-job-testing-caller")
built={}
library_paths=[arg for d in sorted(cache.glob("*/*/out")) if d.is_dir() for arg in ("-L","dependency="+str(d))]

with TemporaryDirectory(prefix="job-types-",dir=out) as folder:
    scratch=Path(folder).resolve()
    overrides={p:scratch/f"edit-{i}.rs" for i,p in enumerate(files)}
    def rewritten(path,body):
        def remap(match):
            target=(path.parent/match[1]).resolve()
            return '#[path="'+overrides.get(target,target).as_posix()+'"]'
        return re.sub(r'#\[path\s*=\s*"([^"]+)"\s*\]',remap,body)

    for path,body in files.items():
        overrides[path].write_text(rewritten(path,body))

    for package in build:
        manifest,document=catalog[package]
        source=(manifest.parent/document.get("lib",{}).get("path","src/lib.rs")).resolve()
        crate=package.replace("-","_")
        entry=scratch/(crate+".rs")
        entry.write_text(rewritten(source,files[source] if source in files else source.read_text()))
        direct=[]
        for label,definition in document["dependencies"].items():
            definition=definition if isinstance(definition,dict) else {}
            if definition.get("workspace"):
                original=workspaces["dependencies"].get(label,{})
                if isinstance(original,dict):
                    definition={**original,**definition}
            pkg=definition.get("package",label)
            import_name=label.replace("-","_")
            rust_name=pkg.replace("-","_")
            if pkg in built:
                library=built[pkg]
            elif rust_name in known:
                digest=known[rust_name]
                directory=cache/pkg/digest/"out"
                artifacts=list(directory.glob("lib"+rust_name+"-"+digest+".rmeta"))
                if not artifacts:
                    artifacts=[p for p in directory.glob("lib"+rust_name+"-"+digest+".*") if p.suffix in (".dylib",".so",".dll")]
                assert len(artifacts)==1,(pkg,digest,artifacts)
                library=artifacts[0]
            elif definition.get("optional"):
                continue
            else:
                raise RuntimeError(f"No recorded cached dependency for {package} -> {pkg}")
            direct.extend(("--extern",import_name+"="+str(library)))
            rlib=library.with_suffix(".rlib")
            if linked and library!=rlib and rlib.exists():
                direct.extend(("--extern",import_name+"="+str(rlib)))
        target=scratch/("lib"+crate+".rmeta")
        args=[*library_paths,"-L","dependency="+str(scratch),*direct]
        rsp=scratch/(crate+".rsp")
        rsp.write_text("\n".join(args)+"\n")
        edition=document["package"].get("edition","2021")
        if isinstance(edition,dict):
            edition=workspaces["package"]["edition"]
        features=["--cfg",'feature="testkit"'] if "testkit" in document.get("features",{}) else []
        local_env={**env,"CARGO_MANIFEST_DIR":str(manifest.parent),"CARGO_PKG_NAME":package,"CARGO_PKG_VERSION":"0.1.0"}
        command=rust+["--edition="+edition,"--crate-name",crate,"--crate-type=rlib",("--emit=metadata,link" if linked else "--emit=metadata"),
                      "-C","metadata=canvasjobreceiptdec13",*features,"@"+str(rsp),str(entry),"-o",str(target)]
        subprocess.run(command,env=local_env,check=True)
        built[package]=target
        print("Compiled" if linked else "Typechecked",package,flush=True)
    if linked:
        rsp=scratch/"caller.rsp"
        args=[*library_paths,"-L","dependency="+str(scratch)]
        for package in ("semio-framework-job-context","semio-framework-job-testing-caller"):
            library=built[package]
            crate=package.replace("-","_")
            for ext in (".rmeta",".rlib"):
                args+=["--extern",crate+"="+str(library.with_suffix(ext))]
        rsp.write_text("\n".join(args)+"\n")
        target=scratch/("caller.exe" if sys.platform=="win32" else "caller")
        extraction=(ticket/"check-canvas-dock-path-resumable-dec13.py").read_text().split("with TemporaryDirectory(dir=generated",1)[0].replace("canvas-dock-path-resumable-dec13.rs", "canvas-dock-path-job-probe-dec13.rs").replace("check-canvas-dock-path-job-probe-dec13.rs", "check-canvas-dock-path-resumable-dec13.rs")
        scope={"__file__":str(ticket/"check-canvas-dock-path-resumable-dec13.py")}
        exec(extraction,scope)
        test=scope["body"].split("use std::alloc::{GlobalAlloc",1)[0]+"\n"+scope["item"](scope["fixture"],"fn leaf(")+"\n"+scope["item"](scope["fixture"],"fn dock(")+"\n"+(ticket/"check-canvas-dock-path-original-job-dec13.rs").read_text()
        with rsp.open("a") as f:
            crate="semio_framework_value";directory=cache/"semio-framework-value"/known[crate]/"out"
            lib,=directory.glob("lib"+crate+"-*.rlib")
            for ext in (".rmeta", ".rlib"): f.write("--extern\n"+crate+"="+str(lib.with_suffix(ext))+"\n")
        if frames:
            with ZipFile(out/(frames[0]+".zip")) as z:
                file,=(n for n in z.namelist() if n.endswith("/📄️retained-document-consumer/🦀️.rs"))
                consumer=z.read(file).decode()
            start=consumer.index("/// 🧾 Reports the receipt frontier")
            test+="\n"+(ticket/"check-canvas-frame-receipt-original-caller-dec13.rs").read_text()+"\n"+consumer[start:]
            digest=known["semio_framework_value"]
            old=cache/"semio-framework-value"/digest/"out"/("libsemio_framework_value-"+digest)
            with rsp.open("a") as f:
                for ext in (".rmeta",".rlib"):
                    f.write("--extern\nsemio_framework_value="+str(old.with_suffix(ext))+"\n")
        denied=subprocess.run(rust+["--edition=2021","--test","--cfg",'feature="probe_borrow_check"',"@"+str(rsp),"-","-o",str(target)], env=env,input=test,text=True,capture_output=True)
        assert denied.returncode!=0 and ("E0506" in denied.stderr or "E0502" in denied.stderr),denied.stderr
        print("Immutable dock borrow compile rejection verified",flush=True)
        subprocess.run(rust+["--edition=2021","--test","@"+str(rsp),"-","-o",str(target)],
                       env=env,input=test,text=True,check=True)
        subprocess.run([str(target),"--nocapture"],check=True)
