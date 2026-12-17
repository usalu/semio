"""🧪 Run the canonical archived contract test against the genuine staged media crate."""
from pathlib import Path
from zipfile import ZipFile
from hashlib import sha256
import json,os,subprocess,sys
T=Path(__file__).resolve().parent
R=next(p for p in T.parents if (p/"AGENTS.md").exists())
G=T/"🗑️generated/typed-batch-native"
archive=T/"🗑️generated/wgpu-typed-download-batch-contract-dec13.zip"
previous=T/"🗑️generated/wgpu-typed-download-batch-native-dec13.zip"
assert sha256(archive.read_bytes()).hexdigest()=="a98bda6da44f3c7dfcebadd3b3c5342e7852036e7a02a34f96a6ddf5302c7d86"
with ZipFile(archive) as z,ZipFile(previous) as old:
 m=json.loads(z.read("stage.json"))
 names=z.namelist()
 decl=next(n for n in names if n.startswith("tree/") and n.endswith("/📜️declaration/🎞️media/🦀️.rs"))
 assert z.read(decl)==old.read(decl)
 test=next(n for n in names if n.startswith("tree/") and n.endswith("/🧪️tests/📤️segmented-download/🦀️.rs"))
 fixture=next(n for n in names if n.startswith("tree/") and n.endswith("/📤️segmented-download/🧪️tests/🧫️fixtures/🔣️.json"))
 for name in (test,fixture): assert sha256(z.read(name)).hexdigest()==m["outputs"][name[5:]]
 body=z.read(test).decode(); content=z.read(fixture)
(G/"contract-fixture.json").write_bytes(content)
marker='include_str!("../../../../../../🔨️modules/🎭️actor/📮️shard-client/📤️segmented-download/🧪️tests/🧫️fixtures/🔣️.json")'
assert body.count(marker)==1
body=body.replace(marker,'include_str!('+json.dumps(str(G/"contract-fixture.json"),ensure_ascii=False)+')')
(G/"contract-test.rs").write_text(body)
prior=(G/"compile.rsp").read_text().splitlines()
args=[str(G/"contract-test.rs"),"--test","--edition=2021","--crate-name","typed_download_contract_test","-Zthreads=1","-Cdebuginfo=0","-o",str(G/"contract-test")]
args += [line for line in prior if line.startswith("-Ldependency=") or line.startswith("--extern=")]
args += ["--extern=semio_plugin_decl_media="+str(G/"libsemio_plugin_decl_media.rlib")]
cache=R/".cache/b/r/m/u/l/p43afb/debug/build"
for name in ("semio_framework_trace","semio_framework_value_clone_source_testing"):
 found=list(cache.glob("*/*/out/lib"+name+"-*.rlib"));assert len(found)==1,(name,found)
 args.append("--extern="+name+"="+str(found[0]))
 metadata=found[0].with_suffix(".rmeta")
 if metadata.exists():args.append("--extern="+name+"="+str(metadata))
rsp=G/"contract-test.rsp";rsp.write_text("\n".join(args)+"\n")
r=subprocess.run(["repo","tools","exec","--light","rustup","--","run","nightly-2026-07-20","rustc","@"+str(rsp)],cwd=R,env=os.environ.copy(),text=True,stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
print(r.stdout[-10000:])
if r.returncode:sys.exit(r.returncode)
r=subprocess.run([str(G/"contract-test"),"--exact","segmented_download_constants_mirror_the_schema_owned_contract"],cwd=R,text=True,stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
print(r.stdout);sys.exit(r.returncode)
