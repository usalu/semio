"""🧪 Link confirmed-close media declaration with the same cached dependencies."""
from pathlib import Path
from zipfile import ZipFile
from hashlib import sha256
import os,shutil,subprocess,sys
T=Path(__file__).resolve().parent;R=next(p for p in T.parents if (p/"AGENTS.md").exists());G=T/"🗑️generated/typed-batch-native";B=T/"🗑️generated/typed-batch-baseline"
source=T/"🗑️generated/wgpu-typed-download-confirmed-close-dec13.zip"
assert sha256(source.read_bytes()).hexdigest()=="32c7566a20c62df040e7ccc6ea3ed41a38b03bd77ee8100b1555fabde1f1747c"
B.mkdir(exist_ok=False);shutil.copytree(G/"media",B/"media")
with ZipFile(source) as z:
 name=next(n for n in z.namelist() if n.startswith("tree/") and n.endswith("/📜️declaration/🎞️media/🦀️.rs"))
 (B/"media/🦀️.rs").write_bytes(z.read(name))
args=(G/"compile.rsp").read_text().splitlines();args[0]=str(B/"media/🦀️.rs")
args=[str(B/"libsemio_plugin_decl_media.rlib") if line.endswith("/libsemio_plugin_decl_media.rlib") else line for line in args]
rsp=B/"compile.rsp";rsp.write_text("\n".join(args)+"\n")
env=dict(os.environ,CARGO_MANIFEST_DIR=str(R/"🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/🎞️media/📦️packages/🦀️rust"))
r=subprocess.run(["repo","tools","exec","--light","rustup","--","run","nightly-2026-07-20","rustc","@"+str(rsp)],cwd=R,env=env,text=True,stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
print(r.stdout[-2000:]);print("baseline media exit",r.returncode);sys.exit(r.returncode)
