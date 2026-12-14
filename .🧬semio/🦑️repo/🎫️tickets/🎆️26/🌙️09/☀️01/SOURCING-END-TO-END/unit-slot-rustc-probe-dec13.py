from pathlib import Path
import subprocess

ticket=Path(__file__).resolve().parent
base=ticket/"🗑️generated/unit-slot-rustc-probe-dec13"
base.mkdir(exist_ok=True)
(base/"dep.rs").write_text("pub struct Token(pub u32);\n")
(base/"mid.rs").write_text("extern crate dep; pub fn touch(mut x:Option<&mut dep::Token>)->bool { x.as_deref_mut().is_some() }\n")
(base/"main.rs").write_text("extern crate left; extern crate right; fn main(){assert!(!left::touch(None));assert!(!right::touch(None));}\n")

def rustc(args):
 cmd=["repo","tools","exec","--light","rustup","--","run","nightly-2026-07-20","rustc",*args]
 p=subprocess.run(cmd,cwd=base,capture_output=True,text=True,timeout=45)
 return p.returncode,p.stdout,p.stderr

for tag in ("a","b"):
 code,out,err=rustc(["--crate-name","dep","--crate-type=rlib","--edition=2021","-C",f"metadata={tag}","-C",f"extra-filename=-{tag}","--out-dir",".","dep.rs"])
 if code: raise RuntimeError(f"dep {tag}: {err} {out}")
for tag in ("a","b"):
 code,out,err=rustc(["--crate-name","mid","--crate-type=rlib","--edition=2021","-Zshare-generics=y","-C","metadata=same","-C",f"extra-filename=-{tag}","--extern",f"dep=libdep-{tag}.rlib","-L","dependency=.","--out-dir",".","mid.rs"])
 if code: raise RuntimeError(f"mid {tag}: {err} {out}")
code,out,err=rustc(["--edition=2021","-Zshare-generics=y","--extern","left=libmid-a.rlib","--extern","right=libmid-b.rlib","-L","dependency=.","main.rs","-o","main"])
(base/"result.txt").write_text(f"exit={code}\n{out}\n{err}")
print(f"same metadata link exit={code}; report={base/'result.txt'}")
for tag in ("a","b"):
 code2,out2,err2=rustc(["--crate-name","mid","--crate-type=rlib","--edition=2021","-Zshare-generics=y","-C",f"metadata=separate-{tag}","-C",f"extra-filename=-distinct-{tag}","--extern",f"dep=libdep-{tag}.rlib","-L","dependency=.","--out-dir",".","mid.rs"])
 if code2: raise RuntimeError(f"distinct mid {tag}: {err2} {out2}")
code2,out2,err2=rustc(["--edition=2021","-Zshare-generics=y","--extern","left=libmid-distinct-a.rlib","--extern","right=libmid-distinct-b.rlib","-L","dependency=.","main.rs","-o","main-distinct"])
(base/"control.txt").write_text(f"exit={code2}\n{out2}\n{err2}")
print(f"distinct metadata link exit={code2}; report={base/'control.txt'}")
