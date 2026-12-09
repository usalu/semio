import re
D="🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard/🖥️terminal"
rd=lambda p:open(p,encoding="utf8").read()
def wr(p,s):open(p,"w",encoding="utf8").write(s)
exec(open(__file__.replace("dashboard-move2.py","dashboard-split.py"),encoding="utf8").read().split("# 1. sessions")[0].split("W,PA,SE")[0])
def extract(text,name):
    lines=text.split("\n")
    idx=next(i for i,l in enumerate(lines) if re.match(r"^    (pub(\([a-z]+\))? )?fn %s\b"%name,l))
    s=idx
    while s>0 and re.match(r"^    (///|#\[)",lines[s-1]): s-=1
    first=lines[idx]
    e=idx if (first.count("{")==first.count("}") and "{" in first) else next(i for i in range(idx,len(lines)) if lines[i]=="    }")
    block=lines[s:e+1];rest=lines[:s]+lines[e+1:]
    if s<len(rest) and rest[s]=="" and s>0 and rest[s-1]=="": del rest[s]
    return "\n".join(rest),"\n".join(block)
def sigend(s):
    depth=0;i=0
    while i<len(s):
        if s.startswith("->",i): i+=2;continue
        c=s[i]
        if c in "([<": depth+=1
        elif c in ")]>": depth-=1
        elif c=="{" and depth==0: return i
        i+=1
def insert(path,trait,methods):
    s=rd(path)
    decls=[];impls=[]
    for m in methods:
        lines=m.split("\n")
        k=next(i for i,l in enumerate(lines) if re.match(r"^    (pub(\([a-z]+\))? )?fn ",l))
        ctx=lines[:k];text="\n".join(lines[k:])
        sig=re.sub(r"^    (pub(\([a-z]+\))? )?","    ",text[:sigend(text)].rstrip())
        decls.append("\n".join(ctx+[sig+";"]))
        lines[k]=re.sub(r"^    (pub(\([a-z]+\))? )?fn","    fn",lines[k]);impls.append("\n".join(lines))
    t0=s.index(f"pub trait {trait} {{");t1=s.index("\n}\n",t0)
    s=s[:t1]+"\n"+"\n".join(decls)+s[t1:]
    i0=s.index(f"impl {trait} for Dashboard {{");i1=s.index("\n}\n",i0)
    s=s[:i1]+"\n\n"+"\n\n".join(impls)+s[i1:]
    wr(path,s)
W,PA,SE,FL,PL=[D+f"/{m}/🦀️.rs" for m in ["🪟️windows","📋️panes","📡️sessions","📊️fleet","🗂️plane"]]
CO=D+"/⌨️controls/🦀️.rs";DM=D+"/⌨️controls/📡️daemon/🦀️.rs"
plan={PL:("plane_input",CO),PA:("activate_row",CO),SE:("control_session",DM)}
cut={};
def pull(path,names):
    s=rd(path);got=[]
    for n in names:
        s,b=extract(s,n);got.append(b)
    wr(path,s);return got
toC=pull(PL,["plane_input"])+pull(PA,["activate_row"])
toD=pull(SE,["control_session","flush_launch_stops","flush_starts","observe_stop","observe_start","clear_daemon_link","finish_unconfirmed_start"])+pull(PA,["adopt_preference"])
insert(CO,"Controls",toC);insert(DM,"Daemon",toD)
print("moved",len(toC)+len(toD))
