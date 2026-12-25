exec(open('/private/tmp/claude-501/s/837405744129/scratchpad/split.py').read().split("app=A+")[0])
import re,os,hashlib
N_=N; root=C+"🦀️.rs"
def rd(rel): return open(T+rel if os.path.exists(T+rel) else os.path.join(repo,rel)).read()
def mounts(rel,seen,skip=()):
    for m in re.finditer(r'#\[path\s*=\s*"([^"]+)"\]',rd(rel)):
        p=os.path.normpath(os.path.join(os.path.dirname(rel),m.group(1)))
        if p not in seen and 'tests' not in p and p not in skip:
            seen.append(p); mounts(p,seen,skip)
    return seen
def code(s):
    return re.sub(r'("(?:\\.|[^"\\])*")|//[^\n]*',lambda m:'""' if m.group(1) else '',s)
orig=open(os.path.join(repo,root)).read()
bases[root]=hashlib.sha256(orig.encode()).hexdigest()
paint=A+"🧱️chrome-paint-and-navbar/🦀️.rs"
newfiles=[N+x+"/🦀️.rs" for x in ["🧺️bundle","🧵️shell-turn","🪟️app-switch","📮️owned-turns","🔗️document-binding","🕒️invocation-history"]]+[paint]
newcode="\n".join(code(rd(f)) for f in newfiles)
oldfiles=[f for f in mounts(root,[]) if f!=paint]
oldcode="\n".join(code(rd(f)) for f in oldfiles)
def used(n,c): return re.search(r'\b'+n+r'\b',c) is not None
stm=re.compile(r'(?m)^((?:#\[cfg[^\n]*\]\n)?)(pub )?use ([^;\n]+);\n')
def parse(path):
    if '{' in path:
        pre,inner=path.split('{',1); inner=inner.rstrip('}')
        return pre,[x.strip() for x in inner.split(',') if x.strip()]
    pre,_,last=path.rpartition('::'); return pre+'::',[last]
def fmt(cfg,pub,pre,names):
    body=names[0] if len(names)==1 and names[0]!='self' else "{"+", ".join(names)+"}"
    return f"{cfg}{pub or ''}use {pre}{body};\n"
newuses=""; removed={}; oldnew=orig
for m in stm.finditer(orig):
    cfg,pub,path=m.groups()
    if 'staged_actions__' in path or pub: continue
    pre,names=parse(path)
    key=lambda n:n.split(' as ')[-1]
    keepnew=[n for n in names if used(key(n),newcode)]
    if pre.endswith('shell_window_actions::') and 'staged_arg_value' in names: keepnew.append('uncommitted_edit_count')
    if keepnew: newuses+=fmt(cfg,None,pre,keepnew)
    gone=[n for n in names if used(key(n),newcode) and not used(key(n),oldcode)]
    if gone:
        keep=[n for n in names if n not in gone]
        oldnew=oldnew.replace(m.group(0),fmt(cfg,pub,pre,keep) if keep else '')
        removed[pre]=gone
print("removed from old:",removed)
a=oldnew.index('#[path = "../../../🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🔀️actions/🧱️chrome-paint'); b=oldnew.index('#[path',a+10)
oldnew=oldnew[:a]+oldnew[b:]
a=oldnew.index('#[path = ')
oldnew=oldnew[:a]+"pub use semio_renderer_wgpu_shell_transitions::{ShellTurn, TransitionsCtx, role_switch_target, shell_turn};\n\n"+oldnew[a:]
write(root,oldnew)
rel="../../../🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/"
mods=[("transitions__bundle","🔁️transitions/🧺️bundle"),("transitions__shell_turn","🔁️transitions/🧵️shell-turn"),("transitions__app_switch","🔁️transitions/🪟️app-switch"),("transitions__owned_turns","🔁️transitions/📮️owned-turns"),("transitions__document_binding","🔁️transitions/🔗️document-binding"),("transitions__invocation_history","🔁️transitions/🕒️invocation-history"),("transitions__role_switch","🔀️actions/🧱️chrome-paint-and-navbar")]
exported={"transitions__bundle","transitions__shell_turn","transitions__role_switch"}
body="".join(f'#[path = "{rel}{p}/🦀️.rs"]\nmod {n};\n'+(f"pub use {n}::*;\n" if n in exported else "") for n,p in mods)
ext="extern crate semio_os_kernel as store_sync;\n" if used('store_sync',newcode) else ""
new="//! 🔁️ Shell transitions: switching the mounted app, changing the installed extensions, binding and retiring the document backbone and folding its history.\n//!\n//! 🧭️ Native and wasm32: `TransitionsCtx` is the borrowed split of `ShellState` these use cases run on; `shell-actions` sits above and re-exports the public items.\n\n"+ext+newuses+"\n"+body
write(E+"🎯️targets/🧊️wgpu/🔁️shell-transitions/🦀️.rs",new,True)
open(W+"/bases.json.tmp2",'w').write(repr({k:v for k,v in bases.items()}))
print(new)
print("--- self calls in moved code")
moved=set(re.findall(r'\bfn (\w+)',newcode))
for f in newfiles:
    for n in set(re.findall(r'\bself\s*\.\s*(\w+)\s*\(',code(rd(f)))) | set(re.findall(r'\bSelf::(\w+)',code(rd(f)))):
        if n not in moved: print("UNRESOLVED",n,f)
print("--- idents")
declared=set(re.findall(r'(?m)^(?:pub )?use [^;]*?(\w+);',new))
for m in stm.finditer(new):
    declared|={n.split(' as ')[-1] for n in parse(m.group(3))[1]}
declared|=set(re.findall(r'\b(?:fn|struct|type|trait|enum|const)\s+(\w+)',newcode))
for f in newfiles:
    c=code(rd(f)); loc=set()
    for m in stm.finditer(rd(f)): loc|={n for n in parse(m.group(3))[1]}
    for m in re.finditer(r'(?m)^\s*use ([^;]+);',c): loc|={n.split(' as ')[-1] for n in parse(m.group(1))[1]}
    c2=re.sub(r'(?m)^\s*use [^;]+;','',c)
    types={m.group(1) for m in re.finditer(r'(?<![:\w.])([A-Z]\w*)\b',c2)}
    frees={m.group(1) for m in re.finditer(r'(?<![:\w.])(?<!fn )([a-z_]\w*)(?:\(|!\()',c2)}
    miss=(types|frees)-declared-loc-{'Ok','Err','Some','None','Self','String','Vec','Box','Option','Result','Default','Send','Fn','if','match','while','for','return','format','vec','assert','matches','cfg','pub','move','in','fn'}
    if miss: print(f.split('📥️staging/')[1],sorted(miss))

print("=== import use analysis")
def strip_native(s):
    L=s.split('\n'); out=[]; i=0
    while i<len(L):
        if re.match(r'\s*#\[cfg\(not\(target_arch ?= ?"wasm32"\)\)\]',L[i]):
            i+=1
            while L[i].strip().startswith(('///','#[')): i+=1
            ind=re.match(r'\s*',L[i]).group(0)
            if L[i].rstrip().endswith(';'): i+=1; continue
            while not re.match(ind+r'\};?$',L[i]): i+=1
            i+=1; continue
        out.append(L[i]); i+=1
    return '\n'.join(out)
def nouse(c): return re.sub(r'(?m)^\s*(pub )?use [^;]+;','',c)
nc="\n".join(nouse(code(rd(f))) for f in newfiles)
nw="\n".join(nouse(code(strip_native(rd(f)))) for f in newfiles)
oc="\n".join(nouse(code(rd(f))) for f in oldfiles)
for label,text,c in (("new",new,nc),("newwasm",new,nw),("old",rd(root),oc)):
    for m in stm.finditer(text):
        for n in parse(m.group(3))[1]:
            n=n.split(' as ')[-1]
            if 'staged_' in m.group(3) or 'transitions__' in m.group(3) or m.group(2): continue
            if not re.search(r'(?<!:)(?<![\w])'+n+r'\b',c): print(label,"no bare use:",n,"(cfg)" if m.group(1) else "")
print("--- original old")
of=[f for f in oldfiles]+[paint]
def orig_text(f): return open(os.path.join(repo,f)).read()
o="\n".join(nouse(code(orig_text(f))) for f in of)
for n in "chrome_now_ms post_agent_credential_install save_text_file write_clipboard_text extension_store_answer app_owns_command BTreeMap ArtifactSyncStatus".split():
    print(n, bool(re.search(r'(?<!:)(?<![\w])'+n+r'\b',o)))
def sub(rel,old,new):
    t=open(T+rel).read(); assert old in t,(rel,old); open(T+rel,'w').write(t.replace(old,new,1))
nr=E+"🎯️targets/🧊️wgpu/🔁️shell-transitions/🦀️.rs"
cfg='#[cfg(not(target_arch = "wasm32"))]\n'
W_="use semio_renderer_wgpu_shell_"
sub(nr,"use serde_json::Value;\n","")
sub(nr,"{OpeningState, default_persistence_bindings};\n","OpeningState;\n"+cfg+W_+"doc_open::default_persistence_bindings;\n")
sub(nr,"{SessionCtx, fold_history_patch, panel_json, program_space_index, same_session};\n","{SessionCtx, fold_history_patch, panel_json};\n"+cfg+W_+"session::{program_space_index, same_session};\n")
sub(nr,"{SPACE_INDEX_DOCUMENT_ID, WindowActionsCtx, bind_wgpu_document_socket_surface, checkpoint_landed, find_space_index_app, route_document_backbone_effects, shell_sync_owner_matches, surface_role_apps, uncommitted_edit_count};\n" if False else "SPACE_INDEX_DOCUMENT_ID, ","") if False else None
t=open(T+nr).read()
line=next(l for l in t.split('\n') if l.startswith(W_+"window_actions::"))
names=[x for x in line[line.index('{')+1:line.index('}')].split(', ')]
native=["SPACE_INDEX_DOCUMENT_ID","bind_wgpu_document_socket_surface","find_space_index_app"]
sub(nr,line+"\n",W_+"window_actions::{"+", ".join(n for n in names if n not in native)+"};\n"+cfg+W_+"window_actions::{"+", ".join(native)+"};\n")
sub(nr,"use semio_framework_value::DslValue;\n",cfg+"use semio_framework_value::DslValue;\n")
sub(nr,"use std::collections::BTreeMap;\n",cfg+"use std::collections::BTreeMap;\n")
sub(root,"chrome_now_ms, ","")
sub(root,"use std::collections::BTreeMap;\n","")
sub(root,"use semio_renderer_wgpu_shell_surfaces::ShellIoCompletion;\n","use semio_renderer_wgpu_shell_surfaces::ShellIoCompletion;\nuse semio_renderer_wgpu_shell_sync::ShellSeededDocument;\n")
sub(A+"🧺️bundle/🦀️.rs","self.as_transitions().queue_space_route_loads(owner, effects).await","self.as_transitions().queue_space_route_loads(owner, effects)")
allc="\n".join(code(open(T+f).read()) for f in newfiles[:-1]+[nr])+"\n"+code(rd(paint))
print("--- deps", sorted(set(re.findall(r'\b((?:semio|ui|store|web|js|wasm|serde|tokio|base64|infinite)\w*)\s*::',allc))))
others="\n".join(code(open(T+f).read() if os.path.exists(T+f) else rd(f)) for f in oldfiles+[root])
print("--- old no longer uses", sorted(set(re.findall(r'\b((?:semio|ui|store)_\w*)\s*::',allc))-set(re.findall(r'\b((?:semio|ui|store)_\w*)\s*::',others))))
