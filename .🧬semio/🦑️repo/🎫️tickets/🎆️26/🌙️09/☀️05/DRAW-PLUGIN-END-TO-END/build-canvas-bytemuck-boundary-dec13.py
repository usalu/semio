"""🔬 Build existing locked Bytemuck from local cached sources without Cargo growth."""
from pathlib import Path
import subprocess
root = Path.cwd().resolve()
ticket = Path(__file__).resolve().parent
generated = ticket / "🗑️generated"
out = generated / "canvas-bytemuck-boundary"
out.mkdir(exist_ok=True)
registry = root / ".cache/b/r/m/cargo/home/registry/src/index.crates.io-1949cf8c6b5b557f"
cache = root / ".cache/b/r/m/u/l/p43afb/debug/build"
rsp = generated / "canvas-parked-frame-dispatch-test.rsp"
deps = {"syn":("syn","983f31fac3c1377a","3.0.9"), "quote":("quote","94ca6b8f5f0b3950","1.0.47"), "proc_macro2":("proc-macro2","d0bc08df13bccba9","1.0.107")}
arguments=[]
for crate,(package,abi,version) in deps.items():
 base=cache / package / abi / "out"; dep=base / f"{crate}-{abi}.d"; assert f"/{package}-{version}/" in dep.read_text()
 for suffix in ("rmeta","rlib"):
  path=base / f"lib{crate}-{abi}.{suffix}"; assert path.is_file(); arguments.extend(("--extern",f"{crate}={path}"))
compiler=["repo","tools","exec","--light","rustc","--","--edition=2018","--cap-lints=allow",f"@{rsp}","-L",f"dependency={out}"]
derive=registry / "bytemuck_derive-1.12.1/src/lib.rs"; main=registry / "bytemuck-1.25.2/src/lib.rs"
subprocess.run(compiler+["--crate-name","bytemuck_derive","--crate-type","proc-macro",*arguments,str(derive),"-o",str(out/"libbytemuck_derive.dylib")],check=True)
subprocess.run(compiler+["--crate-name","bytemuck","--crate-type","rlib","--emit=metadata,link","--cfg",'feature="derive"',"--cfg",'feature="extern_crate_alloc"',"--cfg",'feature="min_const_generics"',"--extern",f"bytemuck_derive={out/'libbytemuck_derive.dylib'}",str(main),"--out-dir",str(out)],check=True)
assert (out/"libbytemuck.rlib").is_file() and (out/"libbytemuck.rmeta").is_file()
print("locked bytemuck 1.25.2 and derive 1.12.1 compiled",flush=True)
