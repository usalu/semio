#!/usr/bin/env python3.12
"""Generates a new crate manifest for a domain split out of semio-framework-repo-cli: dependencies are copied from the cli manifest when their crate identifier occurs in the moved sources, paths rebased; registers workspace member and build owner."""
import os,re,sys,json
root=os.getcwd()
CLI="🧰️framework/🛍️products/🦑️repo/🔨️modules/⌨️cli/📦️packages/🦀️rust"
name,desc,crate_dir,lib_file=sys.argv[1:5]
extra=[a for a in sys.argv[5:] if "=" in a]       # key=package@dir  (explicit internal deps)
sources=[a for a in sys.argv[5:] if "=" not in a] # files/dirs scanned for identifiers
text=""
for s in sources:
    if os.path.isdir(s):
        for d,_,fs in os.walk(s):
            for f in fs:
                if f.endswith(".rs"):text+=open(os.path.join(d,f),encoding="utf8").read()
    else:text+=open(s,encoding="utf8").read()
cli=open(os.path.join(root,CLI,"Cargo.toml"),encoding="utf8").read()
section=None;deps=[]
for line in cli.splitlines():
    m=re.match(r"\[(.+)\]$",line)
    if m:section=m.group(1);continue
    if section is None or not (section.startswith("dependencies") or section.startswith("target.")):continue
    m=re.match(r'([\w-]+)\s*=\s*(.*)$',line)
    if m:deps.append((section,m.group(1),m.group(2)))
def ident_used(key,val):
    pk=re.search(r'package\s*=\s*"([^"]+)"',val)
    ids={key.replace("-","_")}
    if pk and "package" in val:ids={key.replace("-","_")}
    return any(re.search(r"\b"+re.escape(i)+r"\b",text) for i in ids)
rel=lambda p:os.path.relpath(os.path.normpath(os.path.join(root,CLI,p)),os.path.join(root,crate_dir))
out={}
for sec,key,val in deps:
    if not ident_used(key,val):continue
    pm=re.search(r'path\s*=\s*"([^"]+)"',val)
    if pm:val=val.replace(pm.group(1),rel(pm.group(1)))
    out.setdefault(sec,[]).append(f"{key} = {val}")
for e in extra:
    key,rest=e.split("=",1);pkg,d=rest.split("@")
    line=f'{key} = {{ package = "{pkg}", path = "{os.path.relpath(os.path.join(root,d),os.path.join(root,crate_dir))}" }}' if key.replace("-","_")!=pkg.replace("-","_") else f'{pkg} = {{ path = "{os.path.relpath(os.path.join(root,d),os.path.join(root,crate_dir))}" }}'
    out.setdefault("dependencies",[]).append(line)
depth=len(crate_dir.split("/"))
ws="../"*depth
ws=ws[:-1]
body=f'[package]\nworkspace = "{ws}"\nname = "{name}"\nversion.workspace = true\nedition.workspace = true\nrust-version.workspace = true\ndescription = "{desc}"\n\n[lints]\nworkspace = true\n\n[lib]\npath = "{os.path.relpath(os.path.join(root,lib_file),os.path.join(root,crate_dir))}"\n'
for sec in ["dependencies"]+[s for s in out if s!="dependencies"]:
    if sec in out:body+=f"\n[{sec}]\n"+"\n".join(sorted(out[sec]))+"\n"
os.makedirs(os.path.join(root,crate_dir),exist_ok=True)
open(os.path.join(root,crate_dir,"Cargo.toml"),"w",encoding="utf8").write(body)
ct=open(os.path.join(root,"Cargo.toml"),encoding="utf8").read()
anchor=f'    "{CLI.replace("/📦️packages/🦀️rust","")}/🧭️repo-cli/🔖️version/📦️packages/🦀️rust",\n'
if f'"{crate_dir}"' not in ct:
    assert anchor in ct
    ct=ct.replace(anchor,anchor+f'    "{crate_dir}",\n');open(os.path.join(root,"Cargo.toml"),"w",encoding="utf8").write(ct)
bo=open(os.path.join(root,"📋️build-owners.json"),encoding="utf8").read()
if f'"name": "{name}"' not in bo:
    a='    {\n      "name": "semio-framework-repo-cli-launcher-context",'
    assert a in bo
    ent=f'    {{\n      "name": "{name}",\n      "root": "{crate_dir}",\n      "manifest": "{crate_dir}/Cargo.toml",\n      "packages": []\n    }},\n'
    bo=bo.replace(a,ent+a);open(os.path.join(root,"📋️build-owners.json"),"w",encoding="utf8").write(bo)
print(body)
