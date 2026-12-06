"""🐧 Build the private Linux ledger actor from actual source and held registry artifacts."""
from pathlib import Path
import hashlib,json,os,subprocess
T=Path(__file__).resolve().parent;G=T/"🗑️generated";W=Path.cwd().resolve();out=G/"linux-capacity-actor";out.mkdir(exist_ok=True)
tool=Path.home()/".rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin";rustc=tool/"bin/rustc";target="aarch64-unknown-linux-musl";deps=G/"linux-release/verified-cargo/5d81bd28b95ef924"/target/"release/deps";serde=next(deps.glob("libserde_json-*.rlib"));linker=G/"linux-lease-cc";lld=tool/"lib/rustlib/aarch64-apple-darwin/bin/gcc-ld/ld.lld"
source=[W/"🧰️framework/🔨️modules/🏃️process/🔒️leases/📁️physical/🦀️.rs",W/"🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/🦀️.rs",W/"🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/🧬️schema/ledger.json",W/"🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧬️schema/🔣️.json",W/"🧰️framework/🔨️modules/📁️filesystem/🛡️durability/🔀️rename/📌️publication/🦀️.rs",T/"capacity-lock-private-actor.rs",serde,linker,T/"linux-capacity-guest-probe.rs",T/"capacity-lock-conformance.json"]
def sha(p):return hashlib.sha256(p.read_bytes()).hexdigest()
before={str(p):sha(p) for p in source};common=[str(rustc),"--edition=2021","--target",target,"-L","dependency="+str(deps),"-L","dependency="+str(out)]
def run(args):
 r=subprocess.run(common+args,capture_output=True,text=True,timeout=120);assert r.returncode==0,(args,r.stderr)
run(["--crate-name","semio_framework_physical_lock","--crate-type=rlib",str(source[0]),"-o",str(out/"libsemio_framework_physical_lock.rlib")])
run(["--crate-name","semio_framework_capacity_ledger","--crate-type=rlib",str(source[1]),"--extern","semio_framework_physical_lock="+str(out/"libsemio_framework_physical_lock.rlib"),"--extern","serde_json="+str(serde),"-o",str(out/"libsemio_framework_capacity_ledger.rlib")])
actor=out/"actor";run([str(source[5]),"--extern","semio_framework_capacity_ledger="+str(out/"libsemio_framework_capacity_ledger.rlib"),"--extern","serde_json="+str(serde),"-C","linker="+str(linker),"-C","link-arg=-fuse-ld="+str(lld),"-o",str(actor)])
probe=out/"probe";run([str(T/"linux-capacity-guest-probe.rs"),"--extern","serde_json="+str(serde),"-C","linker="+str(linker),"-C","link-arg=-fuse-ld="+str(lld),"-o",str(probe)])
after={str(p):sha(p) for p in source};assert before==after
result={"version":1,"target":target,"actor":str(actor),"sha256":sha(actor),"probe":str(probe),"probeSha256":sha(probe),"materials":before};(G/"routes/linux-capacity-actor.json").write_text(json.dumps(result,indent=2));print(json.dumps({"target":target,"actor":str(actor),"sha256":result["sha256"]}))
