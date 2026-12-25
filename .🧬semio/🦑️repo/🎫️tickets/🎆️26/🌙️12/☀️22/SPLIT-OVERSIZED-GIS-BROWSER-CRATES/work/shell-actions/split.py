import os,re,hashlib,shutil
repo="/Users/ueli/Documents/semio"
E="🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/"
W=repo+"/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️22/SPLIT-OVERSIZED-GIS-BROWSER-CRATES/work/shell-actions"
T=W+"/tree/"
A=E+"🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🔀️actions/"
N=E+"🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🔁️transitions/"
C=E+"🎯️targets/🧊️wgpu/🔀️shell-actions/"
bases={}
def copy(rel):
    data=open(os.path.join(repo,rel),'rb').read()
    bases[rel]=hashlib.sha256(data).hexdigest()
    os.makedirs(os.path.dirname(T+rel),exist_ok=True); open(T+rel,'wb').write(data)
    return data.decode()
def write(rel,text,new=False):
    if new: bases[rel]='new'
    os.makedirs(os.path.dirname(T+rel),exist_ok=True); open(T+rel,'w').write(text)
def cut(text,name):
    L=text.split('\n')
    hits=[i for i,l in enumerate(L) if re.match(r'^(\s*)(pub(\([^)]*\))? )?(async )?fn '+name+r'\b',l)]
    assert len(hits)==1,(name,hits)
    i=hits[0]; ind=re.match(r'^(\s*)',L[i]).group(1)
    j=i
    while L[j]!=ind+'}': j+=1
    k=i
    while k>0 and re.match(r'^\s*(///|#\[)',L[k-1]): k-=1
    block='\n'.join(L[k:j+1])
    rest=L[:k]+L[j+1:]
    if k<len(rest) and rest[k]=='' and k>0 and (rest[k-1]=='' or rest[k-1].endswith('{')): del rest[k]
    return '\n'.join(rest),block
def take(text,names):
    out=[]
    for n in names:
        text,b=cut(text,n); out.append(b)
    return text,out
def module(doc,uses,blocks):
    return "//! "+doc+"\n\nuse super::*;\n"+uses+"\nimpl<'ctx> TransitionsCtx<'ctx> {\n"+"\n\n".join(blocks)+"\n}\n"

app=A+"📨️command-dispatch/📨️dispatch-app-switch/🦀️.rs"
back=A+"🎬️shell-actions/🔄️backbone-and-check-in/🦀️.rs"
sync=A+"🎬️shell-actions/📎️sync-attach-and-open/🦀️.rs"
ta=copy(app); tb=copy(back); ts=copy(sync)

ta,switch=take(ta,["switch_to_managed_app","switch_to_session_role","run_session_app_switch","install_extension_from_store","set_extension_enabled","uninstall_extension"])
ta,routes=take(ta,["publish_gateway_transaction_turn","queue_space_route_loads"])
tb,binding=take(tb,["detach_sync_backbone_internal"])
ts,finish=take(ts,["finish_document_open"])
tb,hist=take(tb,["observe_invocation_history","touch_space_index_artifact"])

# shell_turn
start=tb.index("/// 🧵️ One shell turn's"); end=tb.index("impl<'ctx> ActionsCtx<'ctx> {")
turn=tb[start:end].rstrip()+"\n"
tb=tb[:start]+tb[end:]
write(N+"🧵️shell-turn/🦀️.rs","//! 🧵️ The shell turn: the boxed state machine alias and its constructor.\n\n"+turn,True)

for region in ["NativeBackboneSync"]:
    tb=re.sub(r"\n    //#region 🔖️"+region+r"\n\s*//#endregion 🔖️"+region+r"\n",'',tb)

write(N+"🪟️app-switch/🦀️.rs",module("🪟️ App switching: the managed app and session role switch and the extension install, enable and uninstall that change the mounted programs.","",switch),True)
write(N+"📮️owned-turns/🦀️.rs",module("📮️ Owner-checked turns: the gateway transaction publication and the space route document loads.","",routes),True)
write(N+"🔗️document-binding/🦀️.rs",module("🔗️ Document binding: retiring the mounted document backbone and binding a prepared document.","use semio_renderer_wgpu_shell_sync::ShellSeededDocument;\n",binding+finish),True)
write(N+"🕒️invocation-history/🦀️.rs",module("🕒️ Invocation history: folding a history patch, the landed check-in and the space index touch.","",hist),True)

ts=ts.replace("use semio_renderer_wgpu_shell_sync::ShellSeededDocument;\n","")
tb=tb.replace("//! 🔄️ Backbone sync and check in: the shell turn alias and constructor, the native backbone sync, the invocation history, the auto check in, the checkpoints and the space index artifact. See [`super`].","//! 🔄️ Check in: the checkpoints, the checkpoint before detach and the check in dialog actions. See [`super`].")
ta=ta.replace("the extension install, enable and uninstall and the shell uri. See","and the shell uri. See").replace("the managed app and session role switch, and the shell uri","and the shell uri")
ta=ta.replace("//! 📨️ Dispatch and app switch: the command and session command dispatch, the mutation and op application, and the shell uri. See","//! 📨️ Command dispatch: the command and session command dispatch, the mutation and op application and the shell uri. See")
ts=ts.replace("the document open preparation and finish and the sync card actions","the document open preparation and the sync card actions")
write(app,ta); write(back,tb); write(sync,ts)

sa=A+"🎬️shell-actions/🦀️.rs"
t=copy(sa)
a=t.index('#[cfg(not(target_arch="wasm32"))]\npub use backbone'); b=t.index('#[path = "📎️sync')
t=t[:a].rstrip()+"\n\n"+t[b:]
write(sa,t)

# new crate context
bundle=copy(A+"🧺️bundle/🦀️.rs")
impl=bundle[bundle.index("//#region 👜️ActionsCtx"):]
ctx=impl.replace("👜️ActionsCtx","👜️TransitionsCtx").replace("ActionsCtx","TransitionsCtx").replace("`shell-actions`","`shell-transitions`").replace("`TransitionsCtx::of` is the only constructor from the composer.","`TransitionsCtx::of` builds it from the composer.")
ctx=ctx.replace("WindowTransitionsCtx","WindowActionsCtx")
write(N+"🧺️bundle/🦀️.rs","//! 👜️ `shell-transitions` bundle: `TransitionsCtx`, the borrowed split of the `ShellState` composer that the transition methods run on.\n\nuse super::*;\n\n"+ctx,True)

fields=re.findall(r"^    pub (\w+): &'a mut",bundle,re.M)
bridge=("\n\n    /// 👜️ The same components as a `TransitionsCtx`, for calling a transition of the lower crate `shell-transitions`.\n    pub fn as_transitions(&mut self) -> TransitionsCtx<'_> {\n        TransitionsCtx {\n"+"".join(f"            {f}: &mut *self.{f},\n" for f in fields)+"        }\n    }")
# delegates
dele=[]
for blocks in (switch,routes,binding,finish,hist):
    for b in blocks:
        L=b.split('\n'); i=next(k for k,l in enumerate(L) if re.match(r'\s*pub ',l))
        sig=L[i].strip()
        head=L[:i]
        cfg=[l for l in head if l.strip().startswith('#[')]
        if not sig.endswith('{'):
            raise SystemExit("multiline "+sig)
        name=re.search(r'fn (\w+)',sig).group(1)
        params=sig[sig.index('('):sig.rindex(') ->')] if ') ->' in sig else sig[sig.index('('):sig.rindex(')')]
        args=", ".join(p.split(':')[0].strip() for p in re.split(r',(?![^<]*>)',params[1:]) if ':' in p)
        call=f"self.as_transitions().{name}({args}).await"
        body=f"        shell_turn(async move {{ {call} }})" if 'ShellTurn<' in sig else f"        {call}"
        doc=f"    /// 🔁️ [`TransitionsCtx::{name}`]."
        dele.append("\n".join([doc]+cfg+["    "+sig,body,"    }"]))
marker="\n    }\n}\n//#endregion 👜️ActionsCtx"
assert marker in bundle
bundle=bundle.replace(marker,"\n    }"+bridge+"\n\n"+"\n\n".join(dele)+"\n}\n//#endregion 👜️ActionsCtx")
write(A+"🧺️bundle/🦀️.rs",bundle)
open(W+"/bases.json.tmp",'w').write(repr(bases))
