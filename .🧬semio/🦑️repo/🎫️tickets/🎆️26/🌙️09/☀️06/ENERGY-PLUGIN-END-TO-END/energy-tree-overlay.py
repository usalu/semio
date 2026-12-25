"""Builds ~/.frz/energy-overlay (energy folders plus BIM's 1223e framework files with energy's additions), energy-tree.list and energy-site-shell.patch.
usage: python3 -I energy-tree-overlay.py [taxonomy]"""
import json, os, re, subprocess, sys
live="/Users/ueli/Documents/semio"; snap=os.path.expanduser("~/.l/3f08/c/ab8fd3a47a13")
F="🧰️framework"; P=F+"/🛍️products/💻️os/🔨️modules/🔌️plugin"; R=F+"/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements"
read=lambda root,p: open(os.path.join(root,p),encoding="utf-8").read()
out={}
def cur(p): return out.get(p, read(snap,p))
def swap(p,old,new,count=1):
    s=cur(p); assert s.count(old)==count, (p,old[:80],s.count(old)); out[p]=s.replace(old,new)
def block(p,start,end):
    s=read(live,p); i=s.index(start); j=s.index(end,i); return s[i:j]
def line(p,needle,root=live):
    hits=[l for l in read(root,p).split("\n") if needle in l]; assert hits,(p,needle); return hits[0]
p="✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/Cargo.toml"
lv=read(live,p)
member='    "🔁️exchange/📊️table/📦️packages/🦀️rust",\n'
ms=cur(p); i=ms.index("members = ["); j=ms.index("\n]",i)+1
rows=ms[i:j].split("\n")[1:-1]; k=next(n for n,r in enumerate(rows) if r.strip().strip('",').encode()>member.strip().strip('",').encode())
out[p]=ms[:ms.index(rows[k],i)]+member+ms[ms.index(rows[k],i):]
add=""
for n in ["tsv-snapshot","html-snapshot","xlsx-base-model","xlsx-base-io","xlsx-base-number-format"]:
    m=re.search(r"\[workspace\.dependencies\.semio-s-artifact-stdio-"+n+r"\]\n(?:[^\[\n].*\n)+",lv); add+="\n"+m.group(0)
assert "semio-s-artifact-stdio-tsv-snapshot" not in ms
i=out[p].find("[workspace.lints")
out[p]=out[p].rstrip("\n")+"\n"+add if i<0 else out[p][:i]+add.lstrip("\n")+"\n"+out[p][i:]
p=R+"/🛠️ShellHelpers/🧾️transfer-checkin-tutorial/🟦️.ts"
lv=read(live,p); i=lv.index("/** 🗃️ The further file extensions"); j=lv.index("\n}\n",i)+3; fnt=lv[i:j]
ll=lv.split("\n"); i=next(k for k,x in enumerate(ll) if x.startswith("/** 🗃️ The further file extensions"))
k=i-1
while ll[k]=="": k-=1
anchor="\n".join(ll[k-1:k+1])+"\n"
swap(p,anchor,anchor+"\n"+fnt)
p=R+"/🏛️ShellHost/🧭️open-with/🟦️.ts"; out[p]=read(live,p)
p=R+"/🏛️ShellHost/📤️document-transfer-tabs/🔶️scope/🟦️.tsx"
swap(p,"naturalFileConvertsV1, naturalMediaDescriptorMatchesV1","naturalFileConvertsV1, naturalFileOpenExtensionsV1, naturalMediaDescriptorMatchesV1")
swap(p,"import { openWithCandidatesV1, openWithOwnerIdV1 }","import { openExtensionRouteV1, openWithCandidatesV1, openWithOwnerIdV1 }")
new=line(p,"const acceptedExtensions = "); old=line(p,"const acceptedExtensions = ",snap); swap(p,old+"\n",new+"\n")
old=line(p,"route: (picked, signal) => routePickedFileV1",snap)
lv=read(live,p); i=lv.index("openExtensionRouteV1({ programs"); i=lv.rindex("route: async",0,i); i=lv.rindex("\n",0,i)+1; j=lv.index("\n      },\n",i)+len("\n      },\n")
swap(p,old+"\n",lv[i:j])
import tempfile
W=tempfile.mkdtemp(); # energy's additions live in crates of their own above BIM's, so that no existing crate of the base changes
CRATES={
 "semio-framework-diagnostic-notice":(F+"/🔨️modules/⚠️diagnostic/📣️notice","diagnostic-notice"),
 "semio-plugin-chart":(P+"/🪟️window-kits/📈️chart","plugin-chart"),
 "semio-plugin-inference-job":(P+"/📜️declaration/🛬️lifted/💡️inference/🧵️job-service","plugin-inference-job"),
}
def rel(a,b): return os.path.relpath(b,a)
def dep_path(folder,manifest_dir): return rel(folder,manifest_dir)
DEPS={
 "semio-framework-diagnostic-notice":{"semio-framework-diagnostic":F+"/🔨️modules/⚠️diagnostic","semio-framework-value":F+"/🔨️modules/🌱️value"},
 "semio-plugin-chart":{"semio-plugin-interaction":P+"/🕹️interaction","semio-plugin-window-transient":P+"/🪟️window","semio_ui_contract":F+"/🔨️modules/🖱️ui/🧬️contract","semio-ui-locale":F+"/🔨️modules/🖱️ui/🌐️locale","semio_ui_scene":F+"/🔨️modules/🖱️ui/🎬️scene"},
 "semio-plugin-inference-job":{"semio-plugin":P,"semio-framework-job":F+"/🔨️modules/🧵️job","semio-framework-pack-json":F+"/🔨️modules/🎒️pack/🔤️json","semio-framework-value":F+"/🔨️modules/🌱️value","semio-framework-value-derive":F+"/🔨️modules/🌱️value/✨️derive"},
}
crate_files={}
for name,(folder,ident) in CRATES.items():
    at=folder+"/📦️packages/🦀️rust"; up=rel(at,"."); lines=[]
    for d,target in DEPS[name].items():
        package={"semio_ui_contract":"semio-ui-contract","semio_ui_scene":"semio-ui-scene"}.get(d)
        lines.append(f'{d} = {{ path = "{rel(at,target+"/📦️packages/🦀️rust")}"'+(f', package = "{package}"' if package else "")+" }")
    if name=="semio-plugin-chart": lines.append('serde_json = "1.0.140"')
    manifest=f'[package]\nworkspace = "{up}"\nname = "{name}"\nversion = "0.1.0"\nedition = "2021"\nrust-version.workspace = true\n\n[package.metadata.semio]\nrole = "framework"\nid = "{ident}"\n\n[lints]\nworkspace = true\n\n[lib]\npath = "../../🦀️.rs"\n\n[dependencies]\n'+"\n".join(lines)+"\n"
    crate_files[at+"/Cargo.toml"]=manifest
    crate_files[at+"/📋️project.json"]=json.dumps({"name":"@semio-tech/"+ident+"-rs","tags":["scope:framework","language:rust"]},indent=2,ensure_ascii=False)+"\n"
    src=read(live,folder+"/🦀️.rs")
    src=re.sub(r"(?m)^#\[cfg\(test\)\]\n(?:#\[[^\n]*\]\n)*(?:pub(?:\([a-z]+\))? )?mod \w+;\n","",src)
    if name=="semio-framework-diagnostic-notice":
        src=src.replace("use crate::{FaultCode, FaultParams};","use semio_framework_diagnostic::{FaultCode, FaultParams};").replace("crate::is_fault_param_name","semio_framework_diagnostic::is_fault_param_name")
        assert "crate::" not in src
    if name=="semio-plugin-inference-job":
        lv=read(live,P+"/📜️declaration/🛬️lifted/💡️inference/🦀️.rs")
        i=lv.index("/// 📄️ The bound artifact's snapshot pack"); fn=lv[i:lv.index("\n}\n",i)+3].replace("semio_framework::INFERENCE_DOCUMENT_DEPENDENCY","INFERENCE_DOCUMENT_DEPENDENCY").replace("semio_framework::INFERENCE_ARTIFACT_PACK_MEMBER","INFERENCE_ARTIFACT_PACK_MEMBER")
        head=re.search(r"(?m)^use super::\{inference_document_pack, ([^}]*)\};\n",src)
        src=src[:head.start()]+"use semio_plugin::{"+head[1]+"};\n"+src[head.end():]
        consts='\n/// 📦️ An artifact binding whose caller parameters are the request body while the snapshot pack travels beside them.\npub const INFERENCE_ARTIFACT_PACK_MEMBER: &str = "artifact-pack-member";\n/// 🗝️ The dependency member carrying that pack.\npub const INFERENCE_DOCUMENT_DEPENDENCY: &str = "document:pack";\n\n'
        k=src.index("/// ⏱️ Least time")
        src=src[:k]+consts.lstrip("\n")+fn+"\n"+src[k:]
        assert "super::{" not in src.split("#[cfg(test)]")[0]
    crate_files[folder+"/🦀️.rs"]=src
    for d,ds,fs in os.walk(os.path.join(live,folder)):
        for f in fs:
            r=os.path.relpath(os.path.join(d,f),live)
            if f!=".DS_Store" and r not in crate_files and "📦️packages" not in r: crate_files[r]=read(live,r)
# root workspace members
ms=read(snap,"Cargo.toml")
for name,(folder,_) in CRATES.items():
    row=f'    "{folder}/📦️packages/🦀️rust",\n'; i=ms.index("members = ["); j=ms.index("\n]",i)+1
    rows=ms[i:j].split("\n")[1:-1]; k=next((n for n,r in enumerate(rows) if r.strip().strip('",').encode()>row.strip().strip('",').encode()),None)
    at=j if k is None else ms.index(rows[k]+"\n",i); ms=ms[:at]+row+ms[at:]
out["Cargo.toml"]=ms

# energy fills `detail.en`/`detail.de`: the TypeScript filling rule only
M=F+"/🔨️modules/🛂️manifest/🔁️host-effects-choices-and-fault-notices/🟦️.ts"; NL=F+"/🔨️modules/🎠️kernel/🏷️notice-labels/🟦️.ts"
lv=read(live,M); a="/** 📖️ `text` with each `{name}` replaced"
def body(s): i=s.index(a); return s[i:s.index("\n}\n",i)+3]
swap(M,body(read(snap,M)),body(lv))
swap(M,"fillFaultNotice(notice.label[terminology][locale], params);","fillFaultNotice(notice.label[terminology][locale], params, locale);")
swap(NL,"fillFaultNotice(framework[locale], fault.params);","fillFaultNotice(framework[locale], fault.params, locale);")

import shutil
T=live+"/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️06/ENERGY-PLUGIN-END-TO-END"
tree=os.path.expanduser("~/.frz/energy-overlay"); shutil.rmtree(tree,ignore_errors=True)
def diffof(paths):
    text=""
    for p in paths:
        for side,s in (("a",read(snap,p)),("b",out[p])):
            os.makedirs(os.path.dirname(f"{W}/{side}/{p}"),exist_ok=True); open(f"{W}/{side}/{p}","w",encoding="utf-8").write(s)
        d=subprocess.run(["diff","-u","--label","a/"+p,"--label","b/"+p,f"{W}/a/{p}",f"{W}/b/{p}"],capture_output=True); assert d.returncode==1,p
        text+=d.stdout.decode()
    return text
ts=[p for p in out if p.endswith((".ts",".tsx"))]; rust=[p for p in out if p not in ts]
open(T+"/energy-site-shell.patch","w",encoding="utf-8").write(diffof(ts))
listed=[]
def put(p,data):
    os.makedirs(os.path.dirname(os.path.join(tree,p)),exist_ok=True); open(os.path.join(tree,p),"wb").write(data)

USE={"semio_framework_diagnostic::notice":"semio-framework-diagnostic-notice","semio_framework_diagnostic_notice":"semio-framework-diagnostic-notice"}
def rewrite(path,text):
    text=text.replace("semio_framework_diagnostic::notice","semio_framework_diagnostic_notice").replace("semio_plugin_window_kits::chart_kit","semio_plugin_chart")
    if path.endswith("🧵️simulation-session/💡️inference/🦀️.rs"):
        for n in ("inference_document_pack, ",", INFERENCE_PARTIAL_INTERVAL_US"):
            assert n in text; text=text.replace(n,"",1)
        text=text.replace("use semio_plugin::{","use semio_plugin_inference_job::{inference_document_pack, INFERENCE_PARTIAL_INTERVAL_US};\nuse semio_plugin::{",1)
        text=text.replace("semio_framework::INFERENCE_ARTIFACT_PACK_MEMBER","semio_plugin_inference_job::INFERENCE_ARTIFACT_PACK_MEMBER")
    if path.endswith("✏️editor/📚️examples-and-manifest/🦀️.rs"):
        old="semio_plugin::declare_natural_open_extensions(&mut definition, "; assert old in text
        text=text.replace(old,"super::editor_impl::natural_file::declare_open_extensions(&mut definition, ")
    if path.endswith("✏️editor/📄️natural-file/🦀️.rs"):
        text=text.rstrip("\n")+"""

/// 🗃️ Mounts the natural file commands and adds the further extensions the decoder reads to Open File's hidden arguments.
pub fn declare_open_extensions(definition: &mut semio_framework::AppDefinition, codec: semio_plugin::NaturalFileCodec, extensions: &[&str]) {
    semio_plugin_decl_natural_file_media::mount_natural_file_commands(definition, codec);
    for command in &mut definition.commands {
        if command.id == semio_framework::OPEN_ARTIFACT_FILE_ACTION_ID && command.args.iter().all(|argument| argument.id != "openExtensions") {
            let mut argument = semio_framework::ActionArgDef::text("openExtensions", semio_plugin::LocalizedLabel::native("Further file extensions", "Weitere Dateiendungen")).default_value(&extensions.join(","));
            argument.presentation = Some(semio_framework::ArgPresentation::Hidden);
            command.args.push(argument);
        }
    }
}
"""
    return text
NEEDS={"semio-framework-diagnostic-notice":("semio_framework_diagnostic_notice",F+"/🔨️modules/⚠️diagnostic/📣️notice"),
 "semio-plugin-chart":("semio_plugin_chart",P+"/🪟️window-kits/📈️chart"),
 "semio-plugin-inference-job":("semio_plugin_inference_job",P+"/📜️declaration/🛬️lifted/💡️inference/🧵️job-service"),
 "semio-plugin-decl-natural-file-media":("semio_plugin_decl_natural_file_media",P+"/📜️declaration/🧩️app/🗂️natural-file-and-media-artifacts")}
M="✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model"; A=M+"/🏅️standards/🔖️1/🪆️subsets/✳️any"
MANIFESTS={"semio-framework-diagnostic-notice":["🚪️io","🚪️io/📥️import","🚪️io/📤️export","✏️editor"],
 "semio-plugin-chart":["✏️editor/📌️panels","✏️editor/📊️results","✏️editor/🎭️modes/✏️edit/🪟️windows/📈️results"],
 "semio-plugin-inference-job":["🧵️simulation-session"],
 "semio-plugin-decl-natural-file-media":["✏️editor"]}
def manifests(energy):
    for name,folders in MANIFESTS.items():
        for folder in folders:
            p=A+"/"+folder+"/📦️packages/🦀️rust/Cargo.toml"; text=energy[p]
            assert "[dependencies]\n" in text,p
            energy[p]=text.replace("[dependencies]\n",f"[dependencies]\n{name} = {{ workspace = true }}\n",1)
        w=energy[M+"/Cargo.toml"]
        if f"[workspace.dependencies.{name}]" not in w and not re.search(rf"(?m)^{name} = ",w):
            energy[M+"/Cargo.toml"]=w.rstrip("\n")+f'\n\n[workspace.dependencies.{name}]\npath = "{os.path.relpath(NEEDS[name][1]+"/📦️packages/🦀️rust",M)}"\n'

for p in rust: put(p,out[p].encode()); listed.append(p)
energy={}
for folder in ["✏️s/🔌️plugins/🔋️energy","🌎️hub/🧩️compositions/🔋️energy"]:
    for d,ds,fs in os.walk(os.path.join(live,folder)):
        ds[:]=[x for x in ds if x not in ("node_modules","target","__pycache__",".cache")]
        for f in fs:
            if f!=".DS_Store":
                r=os.path.relpath(os.path.join(d,f),live); data=open(os.path.join(d,f),"rb").read()
                if f.endswith((".rs","Cargo.toml")): energy[r]=rewrite(r,data.decode())
                else: put(r,data)
    listed.append(folder)
manifests(energy)
for r,text in energy.items(): put(r,text.encode())
for r,text in crate_files.items(): put(r,text.encode()); listed.append(r)
for folder in ["✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🔁️exchange/📊️table"]:
    for d,ds,fs in os.walk(os.path.join(live,folder)):
        ds[:]=[x for x in ds if x not in ("node_modules","target")]
        for f in sorted(fs):
            if f!=".DS_Store": r=os.path.relpath(os.path.join(d,f),live); put(r,open(os.path.join(d,f),"rb").read()); listed.append(r)
# the mutation authority projection: the base's, with energy's rows as regenerated in live
AUTHORITY=F+"/🛍️products/💻️os/🔨️modules/🗣️dsl/✨️derive/🔣️mutation-authority.json"
base,now=json.loads(read(snap,AUTHORITY)),json.loads(read(live,AUTHORITY))
for table in ("mutationDomainOwners","mutationAggregateSources"):
    for key in [k for k in set(base[table])|set(now[table]) if k.startswith("✏️s/🔌️plugins/🔋️energy/")]:
        if key in now[table]: base[table][key]=now[table][key]
        else: del base[table][key]
if base!=json.loads(read(snap,AUTHORITY)):
    put(AUTHORITY,(json.dumps(base,indent=2,ensure_ascii=False)+"\n").encode()); listed.append(AUTHORITY)
# only with the argument `taxonomy`: the base's taxonomy plus the member names that live lists and that are folders of energy's own
if "taxonomy" in sys.argv[1:]:
    TAXONOMY=F+"/🛍️products/🦑️repo/🔨️modules/📚️library/🔣️taxonomy.json"
    base,now=json.loads(read(snap,TAXONOMY)),json.loads(read(live,TAXONOMY))
    own={d for folder in ("✏️s/🔌️plugins/🔋️energy","🌎️hub/🧩️compositions/🔋️energy") for _,ds,_ in os.walk(os.path.join(live,folder)) for d in ds}
    for kind,row in base["semanticDirectoryMemberKinds"].items():
        added=[n for n in now["semanticDirectoryMemberKinds"].get(kind,{}).get("memberNames",[]) if n not in row.get("memberNames",[]) and n in own]
        if added: row["memberNames"]+=added; print("taxonomy",kind,added)
    put(TAXONOMY,(json.dumps(base,indent=2,ensure_ascii=False)+"\n").encode()); listed.append(TAXONOMY)
open(T+"/energy-tree.list","w",encoding="utf-8").write("# written by the overlay script: energy folders whole, framework and stdio files singly (FROM=~/.frz/energy-overlay)\n"+"\n".join(listed)+"\n")
print("tree",len(rust),"merged;",len(listed),"listed; site patch",len(ts),"files")
