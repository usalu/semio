exec(open('/private/tmp/claude-501/s/837405744129/scratchpad/split.py').read().split("app=A+")[0])
import re,ast,hashlib
W_=E+"🎯️targets/🧊️wgpu/"
old=C+"📦️packages/🦀️rust/Cargo.toml"
text=open(os.path.join(repo,old)).read()
line=lambda name,occ=0:[l for l in text.split('\n') if l.startswith(name+" = ")][occ]
deps=["semio-renderer-wgpu-contracts","semio-renderer-wgpu-program-bridge"]+["semio-renderer-wgpu-shell-"+x for x in "async chrome-state commands directory doc-open dock docs history input plugins prefs session state surfaces sync window-actions windows".split()]
plain="\n".join(line(d) for d in deps+["semio-framework","semio-framework-artifact-reference","semio-framework-pack-json","semio-framework-value"])+"\n"+'semio-os-kernel = { path = "../../../../../../../../📦️packages/🦀️rust" }\n'+line("semio-ui-retained-tree")+"\n"+line("serde_json")+"\n"
new=f'''[package]
workspace = "../../../../../../../../../../.."
name = "semio-renderer-wgpu-shell-transitions"
version = "0.1.0"
edition = "2021"
rust-version.workspace = true
description = "Shell transitions: app switching, extension changes, document backbone binding and its history"

[package.metadata.semio]
role = "framework"
id = "os-renderer-wgpu-shell-transitions"

[package.metadata.semio.rust-source-boundary]
maxSourceBytes = 262144
maxSourceFiles = 32
maxActiveLines = 4000

[lints]
workspace = true

[lib]
path = "../../🦀️.rs"

[dependencies]
{plain}
[target.'cfg(not(target_arch = "wasm32"))'.dependencies]
semio-os-kernel = {{ path = "../../../../../../../../📦️packages/🦀️rust", features = ["sync", "ureq"] }}

[target.'cfg(all(target_arch = "wasm32", target_os = "unknown"))'.dependencies]
semio-os-kernel = {{ path = "../../../../../../../../📦️packages/🦀️rust", features = ["sync"] }}
'''
base=W_+"🔁️shell-transitions/📦️packages/🦀️rust/"
write(base+"Cargo.toml",new,True)
write(base+"📋️project.json",open(os.path.join(repo,C+"📦️packages/🦀️rust/📋️project.json")).read().replace("shell-actions","shell-transitions"),True)
t=copy(old)
dep='semio-renderer-wgpu-shell-transitions = { path = "../../../🔁️shell-transitions/📦️packages/🦀️rust" }\n'
t=t.replace('semio-renderer-wgpu-shell-vocab = ',dep+'semio-renderer-wgpu-shell-vocab = ',1)
for d in ["semio-renderer-wgpu-contracts","semio-ui-retained-tree"]:
    t=t.replace(line(d)+"\n","")
write(old,t)
ts=W_+"🧯️test-support/📜️repo-text/🦀️.rs"; t=copy(ts)
m='    "🎯️targets/🧊️wgpu/🔀️shell-actions/🦀️.rs",\n'; assert m in t
write(ts,t.replace(m,'    "🎯️targets/🧊️wgpu/🔁️shell-transitions/🦀️.rs",\n'+m,1))
sd=E+"🧪️tests/📄️surface-document/🟦️.ts"; t=copy(sd)
a='new URL("📨️command-dispatch/📨️dispatch-app-switch/🦀️.rs", shell)'; assert a in t
write(sd,t.replace(a,'new URL("../🔁️transitions/🪟️app-switch/🦀️.rs", shell)'))
fx=W_+"🏗️compiler/🌐️wasm/🧪️tests/🧫️fixtures/🔣️.json"; t=copy(fx)
i=t.index('🔀️shell-actions/📦️packages'); i=t.rindex('    {',0,i)
entry='    {\n      "manifest": "'+base+'Cargo.toml",\n      "name": "semio-renderer-wgpu-shell-transitions"\n    },\n'
write(fx,t[:i]+entry+t[i:])
prior={}
if os.path.exists(W+"/bases.json.tmp2"): prior=ast.literal_eval(open(W+"/bases.json.tmp2").read())
prior.update(ast.literal_eval(open(W+"/bases.json.tmp").read())); prior.update(bases)
open(W+"/bases.txt",'w').write("".join(f"{h}  {p}\n" for p,h in sorted(prior.items(),key=lambda x:x[0])))
os.remove(W+"/bases.json.tmp"); os.remove(W+"/bases.json.tmp2")

surface = __import__("pathlib").Path(T + E + "🧪️tests/📄️surface-document/🟦️.ts")
text = surface.read_text()
for old, new in (
    ('new URL("../../🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🔀️actions/", import.meta.url)', 'resolve(dirname(fileURLToPath(import.meta.url)), "../../🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🔀️actions/")'),
    ('new URL("../🔁️transitions/🪟️app-switch/🦀️.rs", shell)', 'resolve(shell, "../🔁️transitions/🪟️app-switch/🦀️.rs")'),
    ('new URL("🧩️session-and-topology/🦀️.rs", shell)', 'resolve(shell, "🧩️session-and-topology/🦀️.rs")'),
):
    assert text.count(old) == 1, old
    text = text.replace(old, new)
row = next(line for line in text.split("\n") if "readFileSync" in line and line.startswith("import"))
surface.write_text(text.replace(row, row + '\nimport { dirname, resolve } from "node:path";\nimport { fileURLToPath } from "node:url";', 1))
