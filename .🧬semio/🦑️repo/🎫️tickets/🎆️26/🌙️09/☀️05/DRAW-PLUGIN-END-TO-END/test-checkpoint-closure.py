from pathlib import Path
import subprocess
p=Path(__file__).parent
lane=p/"🗑️generated/n1/debug/build/a"
libs=list(lane.glob("*/out/libsemio_framework_hash-*.rlib"))
assert len(libs)==1, libs
lib=libs[0]
rustc=subprocess.check_output(["rustup","which","--toolchain","nightly-2026-07-20","rustc"],text=True).strip()
out=p/"🗑️generated/checkpoint-closure-test"
args=[rustc,"--edition=2021","--test",str(p/"checkpoint-closure-law.rs"),"-o",str(out),"--extern",f"semio_framework_hash={lib.with_suffix(chr(46)+chr(114)+chr(109)+chr(101)+chr(116)+chr(97))}","--extern",f"semio_framework_hash={lib}"]
for d in {x.parent for x in lane.glob("*/out/*") if x.suffix in (".rlib",".rmeta",".dylib",".so",".dll")}:args.extend(["-L",f"dependency={d}"])
subprocess.run(args,check=True)
subprocess.run([str(out.resolve())],check=True)
