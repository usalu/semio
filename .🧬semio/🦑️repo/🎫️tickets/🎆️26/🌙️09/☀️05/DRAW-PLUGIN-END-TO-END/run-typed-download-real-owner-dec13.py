"""🧪 Run exact staged helper bodies with genuine queue, registry and original job fixture."""
from pathlib import Path
import os,subprocess,sys
T=Path(__file__).resolve().parent
R=next(p for p in T.parents if (p/"AGENTS.md").exists())
G=T/"🗑️generated/typed-media-native"
source=(G/"helpers.rs").read_text()+"\n"+(T/"typed-download-real-owner-test-dec13.rs").read_text()
(G/"helpers-test.rs").write_text(source)
prior=(G/"compile.rsp").read_text().splitlines()
args=[str(G/"helpers-test.rs"),"--test","--edition=2021","--crate-name","typed_download_helpers_test","-Zthreads=1","-Cdebuginfo=0","-o",str(G/"helpers-test")]
args += [line for line in prior if line.startswith("-Ldependency=") or line.startswith("--extern=")]
args += ["--extern=semio_plugin_decl_media="+str(G/"libsemio_plugin_decl_media.rlib")]
rsp=G/"helpers-test.rsp";rsp.write_text("\n".join(args)+"\n")
r=subprocess.run(["repo","tools","exec","--light","rustup","--","run","nightly-2026-07-20","rustc","@"+str(rsp)],cwd=R,env=os.environ.copy(),text=True,stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
print(r.stdout[-10000:])
if r.returncode:sys.exit(r.returncode)
r=subprocess.run([str(G/"helpers-test"),"--nocapture"],cwd=R,text=True,stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
print(r.stdout);sys.exit(r.returncode)
