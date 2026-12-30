from pathlib import Path
import os,re,tomllib
root=Path.cwd()
plugin=root/"🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin"
host=plugin/"🌐host"
exe=plugin/"⚛️reactor/🧵️executor"
pkg=exe/"📦️packages/🦀️rust"
hmanifest=host/"📦️packages/🦀️rust/Cargo.toml"
hd=tomllib.loads(hmanifest.read_text())
assert not (pkg/"Cargo.toml").exists()
def rel(n,dev=False):
 d=hd["dev-dependencies" if dev else "dependencies"][n]
 return os.path.relpath((hmanifest.parent/d["path"]).resolve(),pkg)
manifest=f'''[package]
workspace = "{os.path.relpath(root,pkg)}"
name = "semio-plugin-reactor-executor"
version = "0.1.0"
edition = "2021"
rust-version.workspace = true
description = "Bounded reactor task and wake executor"

[package.metadata.semio]
role = "framework"
id = "plugin-reactor-executor"

[package.metadata.semio.rust-source-boundary]
maxSourceBytes = 262144
maxSourceFiles = 32
maxActiveLines = 4000

[lints]
workspace = true

[lib]
path = "../../🦀️.rs"

[dependencies]
semio-framework-job = {{ path = "{rel("semio-framework-job")}" }}
semio-framework-job-worker = {{ path = "{rel("semio-framework-job-worker")}" }}
semio-framework-value = {{ path = "{rel("semio-framework-value")}" }}

[dev-dependencies]
semio-framework-async-macros = {{ path = "{rel("semio-framework-async-macros",True)}" }}
semio-framework-job = {{ path = "{rel("semio-framework-job",True)}", features = ["testkit"] }}
semio-framework-trace = {{ workspace = true }}
serde_json = "1.0.140"
'''
tomllib.loads(manifest)
member=str(pkg.relative_to(root)); rt=root/"Cargo.toml"; rs=rt.read_text(); anchor="    \"🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/💼️jobs/📦️packages/🦀️rust\",\n"
assert rs.count(anchor)==1 and member not in rs
rs=rs.replace(anchor,anchor+f'''    "{member}",\n''')
hs=hmanifest.read_text();old="[dependencies]\n";assert hs.count(old)==1;hs=hs.replace(old,old+f'''semio-plugin-reactor-executor = {{ path = "{os.path.relpath(pkg,hmanifest.parent)}" }}\n''')
source=host/"🦀️.rs";ss=source.read_text();old='''#[path = "../⚛️reactor/🧵️executor/🦀️.rs"]\npub mod executor;''';assert ss.count(old)==1;ss=ss.replace(old,"pub use semio_plugin_reactor_executor as executor;")
locks=[]
for base, dirs, files in os.walk(root):
 dirs[:]=[d for d in dirs if d not in ("node_modules",".cache",".git","🗑️generated","target") and not d.startswith(".l")]
 if "Cargo.lock" not in files:continue
 p=Path(base)/"Cargo.lock"
 try:text=p.read_text();data=tomllib.loads(text)
 except:continue
 ps=data.get("package",[]);owners=[x for x in ps if x.get("name")=="semio-plugin-actor-host"]
 if not owners:continue
 assert len(owners)==1 and not any(x.get("name")=="semio-plugin-reactor-executor" for x in ps)
 for n in ("semio-framework-job","semio-framework-job-worker","semio-framework-value"):assert sum(x.get("name")==n for x in ps)==1
 chunks=text.split("[[package]]\n");matches=[i for i,x in enumerate(chunks) if x.startswith('''name = "semio-plugin-actor-host"\n''')];assert len(matches)==1
 i=matches[0];chunk=chunks[i];m=re.search(r"dependencies = \[\n(.*?)\n\]",chunk,re.S);assert m
 lines=m.group(1).splitlines();line=''' "semio-plugin-reactor-executor",''';assert line not in lines;lines.append(line);lines.sort();chunks[i]=chunk[:m.start(1)]+"\n".join(lines)+chunk[m.end(1):]
 deps=["semio-framework-job","semio-framework-job-worker","semio-framework-value"]
 if p==root/"Cargo.lock":deps += ["semio-framework-async-macros","semio-framework-trace","serde_json"]
 row='''name = "semio-plugin-reactor-executor"\nversion = "0.1.0"\ndependencies = [\n'''+"".join(f''' "{n}",\n''' for n in sorted(deps))+''']\n\n'''
 j=next((k for k,x in enumerate(chunks) if k and x.startswith("name = ") and x.split("\n",1)[0]>'''name = "semio-plugin-reactor-executor"'''),len(chunks));chunks.insert(j,row);updated="[[package]]\n".join(chunks);tomllib.loads(updated);locks.append((p,updated))
assert len(locks)>=190
pkg.mkdir(parents=True,exist_ok=True)
(pkg/"Cargo.toml").write_text(manifest);rt.write_text(rs);hmanifest.write_text(hs);source.write_text(ss)
for p,text in locks:p.write_text(text)
print("executor owner and",len(locks),"exact lock closures updated")
