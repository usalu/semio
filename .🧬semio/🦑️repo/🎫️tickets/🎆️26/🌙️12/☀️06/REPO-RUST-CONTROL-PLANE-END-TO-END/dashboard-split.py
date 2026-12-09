import os,re,sys
D="🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard/🖥️terminal"
rd=lambda p:open(p,encoding="utf8").read()
def wr(p,s):open(p,"w",encoding="utf8").write(s)
W,PA,SE,FL,PL,CO,SO,RT=[D+f"/{m}/🦀️.rs" for m in ["🪟️windows","📋️panes","📡️sessions","📊️fleet","🗂️plane","⌨️controls","📂️sources"]]+[D+"/🦀️.rs"]

def extract(text,name):
    lines=text.split("\n")
    idx=next(i for i,l in enumerate(lines) if re.match(r"^    (pub(\([a-z]+\))? )?fn %s\b"%name,l))
    s=idx
    while s>0 and re.match(r"^    (///|#\[)",lines[s-1]): s-=1
    first=lines[idx]
    if first.count("{")==first.count("}") and "{" in first: e=idx
    else:
        e=next(i for i in range(idx,len(lines)) if lines[i]=="    }")
    block=lines[s:e+1]
    rest=lines[:s]+lines[e+1:]
    if s<len(rest) and rest[s]=="" and s>0 and rest[s-1]=="": del rest[s]
    return "\n".join(rest),"\n".join(block)

# 1. sessions: cut the daemon polling methods
ses=rd(SE);daemon=[]
for n in ["apply","poll_daemon","poll_background"]:
    ses,b=extract(ses,n);daemon.append(b)
# port for signals
o="        if !signals.is_empty() { self.on_signals(tui, signals.into_iter().map(|signal| (node, signal)).collect()); }"
assert o in ses
ses=ses.replace(o,"        if !signals.is_empty() { let sink = self.signal_sink; sink(self, tui, signals.into_iter().map(|signal| (node, signal)).collect()); }")
# 2. controls: cut launcher mechanics down into windows
con=rd(CO);down=[]
for n in ["launcher_input","with_launcher","carry_out","paint_launcher","follow_stage","show"]:
    con,b=extract(con,n);down.append(re.sub(r"^(    )pub\(super\) fn","\\1pub fn",b,flags=re.M))
win=rd(W)
win=win.rstrip("\n")+"\n\n// #region 🔖️Launcher\nimpl Dashboard {\n"+"\n\n".join(down)+"\n}\n// #endregion 🔖️Launcher\n"
win=win.replace("use super::launcher::{LauncherCatalogue, LauncherState};","use super::launcher::{Input, LauncherCatalogue, LauncherState, Outcome};")
o="    pub plane: super::plane::Plane,\n}"
assert o in win
win=win.replace(o,"    pub plane: super::plane::Plane,\n    pub signal_sink: fn(&mut Dashboard, &mut Tui, Vec<(NodeId, semio_ui_tui_core::signal::WidgetSignal)>),\n}")
wr(W,win)
# 3. core visibility
def widen(s):
    s=re.sub(r"pub\((super|crate)\) ","pub ",s)
    s=re.sub(r"(?m)^(struct|enum|fn|const|static|type) ",r"pub \1 ",s)
    return s
for p,s in [(PA,rd(PA)),(SE,ses),(FL,rd(FL)),(PL,rd(PL)),(W,rd(W))]:
    wr(p,widen(s))
# 4. daemon file
head=[l for l in ses.split("\n")[:25] if l.startswith("use ")]
head=[l for l in head if "super::windows" not in l and "super::launcher" not in l]
daemon_src=("//! 📡️ The dashboard's conversation with the daemon: what the daemon sent becomes session changes, and discovery and the preference writer are polled between frames.\n//!\n//! @see ../../📡️sessions/🦀️.rs\n\n"
 "use super::Controls;\nuse dashboard_launcher::{LauncherCatalogue, Start};\nuse dashboard_terminal_core::sessions::*;\nuse dashboard_terminal_core::windows::{Body, Dashboard, Kind, LinkState, Place};\n"+"\n".join(head)+"\n\n// #region 🔖️Daemon\nimpl Dashboard {\n"+"\n\n".join(daemon)+"\n}\n// #endregion 🔖️Daemon\n")
os.makedirs(D+"/⌨️controls/📡️daemon",exist_ok=True)
wr(D+"/⌨️controls/📡️daemon/🦀️.rs",daemon_src)
wr(CO,con)

# 5. convert impl Dashboard blocks into traits
def sigend(s,start):
    depth=0;i=start
    while i<len(s):
        if s.startswith("->",i): i+=2;continue
        c=s[i]
        if c in "([<": depth+=1
        elif c in ")]>": depth-=1
        elif c=="{" and depth==0: return i
        i+=1
    raise Exception("sig")
def convert(path,trait,extra_head):
    s=rd(path);lines=s.split("\n");out=[];decls=[];i=0;first=None
    while i<len(lines):
        l=lines[i]
        if re.match(r"^impl Dashboard ?\{\s*$",l):
            j=next(k for k in range(i,len(lines)) if lines[k]=="}")
            body=lines[i+1:j];nb=[]
            k=0
            while k<len(body):
                bl=body[k]
                m=re.match(r"^    (pub(\([a-z]+\))? )?fn \w+",bl)
                if m:
                    ctx=[];t=len(nb)
                    while t>0 and re.match(r"^    (///|#\[)",nb[t-1]): t-=1
                    ctx=nb[t:]
                    text="\n".join(body[k:])
                    off=sum(len(x)+1 for x in body[:k])
                    e=sigend(text,0)
                    sig=text[:e].rstrip()
                    sig=re.sub(r"^    (pub(\([a-z]+\))? )?","    ",sig)
                    decls.append("\n".join(ctx+[sig+";"]))
                    bl=re.sub(r"^    (pub(\([a-z]+\))? )?fn","    fn",bl)
                nb.append(bl);k+=1
            if first is None: first=len(out)
            out.append(f"impl {trait} for Dashboard {{");out.extend(nb);out.append("}")
            i=j+1;continue
        out.append(l);i+=1
    assert first is not None,path
    tr=[f"/// 🎛️ The {trait.lower()} behaviour of the dashboard terminal, added to the dashboard state of the core crate.",f"pub trait {trait} {{"]+"\n".join(decls).split("\n")+["}",""]
    out[first:first]=tr
    s="\n".join(out)
    # imports to crates
    s=re.sub(r"super::launcher::","dashboard_launcher::",s)
    s=re.sub(r"super::(windows|panes|sessions|fleet|plane)::",r"dashboard_terminal_core::\1::",s)
    s=s.replace("use super::{","use dashboard_terminal_core::{") if False else s
    return s
cs=convert(CO,"Controls","")
ss=convert(SO,"Sources","")
ds=convert(D+"/⌨️controls/📡️daemon/🦀️.rs","Daemon","")
# controls root: mount children
cs=re.sub(r"(//! @see[^\n]*\n)",r"\1",cs,count=0)
mods='\n#[path = "../📂️sources/🦀️.rs"]\npub mod sources;\n#[path = "📡️daemon/🦀️.rs"]\npub mod daemon;\n#[allow(unused_imports)]\nuse daemon::Daemon;\n#[allow(unused_imports)]\nuse sources::Sources;\n'
first_use=cs.index("\nuse ")
cs=cs[:first_use]+mods+cs[first_use:]
ss=ss.replace("use dashboard_terminal_core::windows::","#[allow(unused_imports)]\nuse super::Controls;\nuse dashboard_terminal_core::windows::",1)
ds=ds.replace("use super::Controls;","#[allow(unused_imports)]\nuse super::{sources::Sources, Controls};")
wr(CO,cs);wr(SO,ss);wr(D+"/⌨️controls/📡️daemon/🦀️.rs",ds)
# connect
cs=rd(CO)
cs+="\n/// 🔌️ Wires the controls into a dashboard: widget signals raised by the core reach `on_signals`.\npub fn connect(dashboard: &mut Dashboard) { dashboard.signal_sink = |dashboard, tui, signals| dashboard.on_signals(tui, signals); }\n"
wr(CO,cs)
# window ctor default
win=rd(W)
o="plane: Default::default()"
if o in win and "signal_sink" not in win.split("pub fn new")[1][:6000]:
    win=win.replace(o,"plane: Default::default(), signal_sink: |_, _, _| {}",1)
wr(W,win)
print("ok")
