import os,re
D="🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard/🖥️terminal"
rd=lambda p:open(p,encoding="utf8").read()
def wr(p,s):open(p,"w",encoding="utf8").write(s)
TM=D+"/📦️packages/🦀️rust/Cargo.toml"
tm=rd(TM)
deps={}
sec=None
for l in tm.split("\n"):
    if l.startswith("["): sec=l.strip();continue
    if sec=="[dependencies]" and " = " in l: deps[l.split(" = ")[0].strip()]=l
def crate_dir(rel): return D+"/"+rel+"/📦️packages/🦀️rust"
def used(names,texts):
    out=[]
    for k,l in deps.items():
        ident=l.split("package = ")[0] and k.replace("-","_")
        if any(re.search(r"\b"+re.escape(ident)+r"\b",t) for t in texts): out.append(k)
    return out
def rebase(l,cd):
    m=re.search(r'path = "([^"]*)"',l)
    old=m.group(1);new=os.path.relpath(os.path.normpath(os.path.join(D+"/📦️packages/🦀️rust",old)),cd)
    return l.replace(old,new)
def manifest(name,desc,cd,keys,extra=[],features=""):
    ws=os.path.relpath(".",cd)
    body=f'[package]\nworkspace = "{ws}"\nname = "{name}"\nversion = "0.1.0"\nedition = "2021"\nrust-version.workspace = true\ndescription = "{desc}"\n\n[lints]\nworkspace = true\n\n[lib]\npath = "../../🦀️.rs"\n\n[dependencies]\n'
    body+="".join(rebase(deps[k],cd)+"\n" for k in keys)+"".join(x+"\n" for x in extra)
    if features: body+="\n[features]\n"+features+"\n"
    wr(cd+"/Cargo.toml",body)
def sources(files): return [rd(f) for f in files]
# core
os.makedirs(D+"/🧱️core",exist_ok=True)
wr(D+"/🧱️core/🦀️.rs","//! 🧱️ The dashboard terminal core: the dashboard state with its windows, panes, daemon sessions, fleet and control plane, which the controls and the composition build on.\n//!\n//! @see ../⌨️controls/🦀️.rs\n\nuse dashboard_launcher as launcher;\n\n#[path = \"../🪟️windows/🦀️.rs\"]\npub mod windows;\n#[path = \"../📋️panes/🦀️.rs\"]\npub mod panes;\n#[path = \"../📡️sessions/🦀️.rs\"]\npub mod sessions;\n#[path = \"../📊️fleet/🦀️.rs\"]\npub mod fleet;\n#[path = \"../🗂️plane/🦀️.rs\"]\npub mod plane;\n")
core_files=[D+"/🧱️core/🦀️.rs"]+[D+f"/{m}/🦀️.rs" for m in ["🪟️windows","📋️panes","📡️sessions","📊️fleet","🗂️plane"]]
cc=crate_dir("🧱️core");os.makedirs(cc,exist_ok=True)
ck=used(deps,sources(core_files))
manifest("semio-framework-repo-dashboard-terminal-core","The dashboard terminal core: the dashboard state with its windows, panes, daemon sessions, fleet and control plane",cc,ck,[],"testkit = []")
# controls
ctl_files=[D+"/⌨️controls/🦀️.rs",D+"/📂️sources/🦀️.rs",D+"/⌨️controls/📡️daemon/🦀️.rs"]
cd2=crate_dir("⌨️controls");os.makedirs(cd2,exist_ok=True)
uk=used(deps,sources(ctl_files))
core_dep='dashboard_terminal_core = { path = "%s", package = "semio-framework-repo-dashboard-terminal-core" }'%os.path.relpath(cc,cd2)
manifest("semio-framework-repo-dashboard-terminal-controls","The controls of the dashboard terminal: key and pointer handling, workspace source windows and the daemon polling, added to the core state",cd2,uk,[core_dep])
# keys dep for controls (already used keys crate?) ensure
c=rd(cd2+"/Cargo.toml")
if "dashboard_terminal_keys" in "".join(sources(ctl_files)) and "dashboard_terminal_keys" not in c:
    keys=rd(TM) ; l=[x for x in keys.split("\n") if x.startswith("dashboard_terminal_keys")][0]
    c=c.replace("[dependencies]\n","[dependencies]\n"+rebase(l,cd2)+"\n",1)
    wr(cd2+"/Cargo.toml",c)
# registration
reg=rd("Cargo.toml");anchor=f'    "{D}/📦️packages/🦀️rust",\n';assert anchor in reg
add="".join(f'    "{x}",\n' for x in (cc,cd2))
wr("Cargo.toml",reg.replace(anchor,add+anchor,1))
bo=rd("📋️build-owners.json");a='    {\n      "name": "semio-framework-repo-dashboard-terminal-fleet-view",';assert a in bo
ent="".join(f'    {{\n      "name": "{n}",\n      "root": "{x}",\n      "manifest": "{x}/Cargo.toml",\n      "packages": []\n    }},\n' for n,x in (("semio-framework-repo-dashboard-terminal-core",cc),("semio-framework-repo-dashboard-terminal-controls",cd2)))
wr("📋️build-owners.json",bo.replace(a,ent+a,1))
# root crate: rewrite mods & uses
r=rd(D+"/🦀️.rs")
for m,n in [("🪟️windows","windows"),("📋️panes","panes"),("📡️sessions","sessions"),("⌨️controls","controls"),("📂️sources","sources"),("📊️fleet","fleet"),("🗂️plane","plane")]:
    pat=f'#[path = "{m}/🦀️.rs"]\nmod {n};\n'
    assert pat in r,m
    r=r.replace(pat,"")
r=r.replace("use controls::Flow;\nuse windows::{Dashboard, Effect};","use dashboard_terminal_controls::{daemon::Daemon, sources::Sources, Controls};\nuse dashboard_terminal_core::windows::{Dashboard, Effect};")
r=r.replace("use dashboard_terminal_keys::Flow;\nuse windows::{Dashboard, Effect};","use dashboard_terminal_controls::{daemon::Daemon, sources::Sources, Controls};\nuse dashboard_terminal_core::windows::{Dashboard, Effect};\nuse dashboard_terminal_keys::Flow;")
r=r.replace("use dashboard_launcher as launcher;\n","")
wr(D+"/🦀️.rs",r)
print(r[r.index("pub mod testing"):][:900])
