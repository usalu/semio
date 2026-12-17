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
linked="--link-caller" in sys.argv
names=[arg for arg in sys.argv[1:] if not arg.startswith("--")]
name=names[0] if names else "wgpu-mounted-canvas-reserved-retirement-candidate-dec13"
root=Path.cwd()
jobs=root/"🧰️framework/🔨️modules/🖱️ui"
rust=["repo","tools","exec","--light","rustc","--"]
cache=(root/".cache/b/r/m/u/l/p43afb/debug/build")
workspaces=tomllib.loads((root/"Cargo.toml").read_text())["workspace"]
catalog={}
for path in jobs.rglob("Cargo.toml"):
    document=tomllib.loads(path.read_text())
    if "package" in document:
        catalog[document["package"]["name"]]=(path,document)
donor=cache/"semio-ui-declaration/652a97520211ec29/out/libsemio_ui_declaration-652a97520211ec29.rmeta"
env={**os.environ,"RUSTC_ICE":"0"}
metadata=subprocess.run(rust+["-Zls=all",str(donor)],env=env,capture_output=True,text=True,check=True)
known=dict(re.findall(r"^\d+ ([\w_]+)-([0-9a-f]{16}) hash",metadata.stdout,re.M))
with ZipFile(out/(name+".zip")) as z:
    files={root/n.removeprefix("tree/"):z.read(n).decode() for n in z.namelist() if n.startswith("tree/")}

build=("semio-ui-arena","semio-ui-styling","semio-ui-action","semio-ui-theme","semio-ui-select-behavior","semio-ui-retained-tree-tree")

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
        for label,definition in document.get("dependencies",{}).items():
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
            elif (cache/pkg).is_dir() and len(list((cache/pkg).glob("*/out/lib"+rust_name+"-*.rmeta"))) == 1:
                library = next((cache/pkg).glob("*/out/lib"+rust_name+"-*.rmeta"))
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
        features=[]
        local_env={**env,"CARGO_MANIFEST_DIR":str(manifest.parent),"CARGO_PKG_NAME":package,"CARGO_PKG_VERSION":"0.1.0"}
        command=rust+["--edition="+edition,"--crate-name",crate,"--crate-type=rlib",("--emit=metadata,link" if linked else "--emit=metadata"),
                      "-C","metadata=canvasjobreceiptdec13",*features,"@"+str(rsp),str(entry),"-o",str(target)]
        subprocess.run(command,env=local_env,check=True)
        built[package]=target
        print("Compiled" if linked else "Typechecked",package,flush=True)
    if linked:
        rsp=scratch/"caller.rsp"
        args=[*library_paths,"-L","dependency="+str(scratch)]
        for package in ("semio-ui-retained-tree-tree", "semio-ui-declaration", "semio-ui-locale"):
            crate=package.replace("-","_")
            if package in built:
                library=built[package]
            else:
                h=known.get(crate)
                candidates=list((cache/package).glob("*/out/lib"+crate+"-*.rmeta"))
                library=next((x for x in candidates if h and ('-'+h+'.rmeta') in x.name),None) or (candidates[0] if len(candidates)==1 else None)
                assert library is not None, (package,h,candidates)
            for ext in (".rmeta",".rlib"):
                artifact=library.with_suffix(ext)
                if artifact.exists(): args += ["--extern",crate+"="+str(artifact)]
        rsp.write_text("\n".join(args)+"\n")
        target=scratch/("tree-caller.exe" if sys.platform=="win32" else "tree-caller")
        subprocess.run(rust+["--edition=2021","--test","@"+str(rsp),str(ticket/"check-canvas-overlay-origin-real-tree-dec13.rs"),"-o",str(target)],env=env,check=True)
        subprocess.run([str(target),"--nocapture"],check=True)
