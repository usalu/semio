"""✂️ Registers one folder-local sibling crate cut out of the repo-cli crate: writes its Cargo.toml (dependencies copied from the repo-cli manifest with re-based paths, or pointing at another new crate), adds it as a member of the root and framework workspaces, as an owner of build-owners.json and as a dependency of repo-cli. Usage: split-repo-cli-crate.py ROOT_RS NAME DESCRIPTION DEP[,DEP...] [CHILD_CRATE_ROOT_RS...] where DEP is a dependency key of the repo-cli manifest or `new:NAME@ROOT_RS` for another new crate and the repo-cli dependency is always added; ROOT_RS is relative to the repository root."""
import json,os,re,sys
R="/Users/ueli/Documents/semio"
CLI="🧰️framework/🛍️products/🦑️repo/🔨️modules/⌨️cli/📦️packages/🦀️rust"
FW="🧰️framework"
root_rs,name,desc,deps=sys.argv[1:5]
crate=os.path.dirname(root_rs)+"/📦️packages/🦀️rust"
rel=lambda target,base:os.path.relpath(f"{R}/{target}",f"{R}/{base}")
cli=open(f"{R}/{CLI}/Cargo.toml",encoding="utf8").read()
sect=cli.split("[dependencies]")[1].split("\n[")[0]
lines={}
for l in sect.strip().split("\n"):
    m=re.match(r'^(\S+)\s*=\s*(.*)$',l)
    if m: lines[m.group(1)]=m.group(2)
out=[]
for d in [x for x in deps.split(",") if x]:
    if d.startswith("new:"):
        n,r=d[4:].split("@"); out.append(f'{n} = {{ path = "{rel(os.path.dirname(r)+"/📦️packages/🦀️rust",crate)}" }}'); continue
    spec=lines[d]
    def fix(m): return 'path = "'+rel(os.path.normpath(os.path.join(CLI,m.group(1))),crate)+'"'
    out.append(f"{d} = "+re.sub(r'path = "([^"]+)"',fix,spec))
toml=f'''[package]
workspace = "{os.path.relpath(R,f"{R}/{crate}")}"
name = "{name}"
version.workspace = true
edition.workspace = true
rust-version.workspace = true
description = "{desc}"

[lints]
workspace = true

[lib]
path = "{rel(root_rs,crate)}"

[dependencies]
'''+"\n".join(out)+"\n"
os.makedirs(f"{R}/{crate}",exist_ok=True)
if os.path.exists(f"{R}/{crate}/Cargo.toml"): sys.exit("exists "+crate)
open(f"{R}/{crate}/Cargo.toml","w",encoding="utf8").write(toml)
def member(file,prefix):
    t=open(file,encoding="utf8").read(); entry=crate[len(prefix):]
    m=re.search(r'(members = \[\n)(.*?)(\n\])',t,re.S); rows=m.group(2).split("\n")
    key=lambda row:row.strip().strip(",").strip('"')
    at=len(rows)
    for i,row in enumerate(rows):
        if key(row)>entry: at=i;break
    rows.insert(at,f'    "{entry}",'); t=t[:m.start(2)]+"\n".join(rows)+t[m.end(2):]; open(file,"w",encoding="utf8").write(t)
member(f"{R}/Cargo.toml",""); member(f"{R}/{FW}/Cargo.toml",FW+"/")
f=f"{R}/📋️build-owners.json"; t=open(f,encoding="utf8").read()
block=f'''    {{
      "name": "{name}",
      "root": "{crate}",
      "manifest": "{crate}/Cargo.toml",
      "packages": []
    }},
'''
anchor=t.index('"name": "semio-framework-repo-limits-command"'); anchor=t.rindex("    {\n",0,anchor)
t=t[:anchor]+block+t[anchor:]; open(f,"w",encoding="utf8").write(t)
cl=open(f"{R}/{CLI}/Cargo.toml",encoding="utf8").read()
line=f'{name} = {{ path = "{rel(crate,CLI)}" }}\n'
cl=cl.replace("\n[target.'cfg(unix)'.dependencies]","\n"+line.rstrip("\n")+"\n\n[target.'cfg(unix)'.dependencies]",1) if False else cl.replace("serde_json = { workspace = true }\n\n[target.",line+"serde_json = { workspace = true }\n\n[target.",1)
open(f"{R}/{CLI}/Cargo.toml","w",encoding="utf8").write(cl)
print("ok",crate)
