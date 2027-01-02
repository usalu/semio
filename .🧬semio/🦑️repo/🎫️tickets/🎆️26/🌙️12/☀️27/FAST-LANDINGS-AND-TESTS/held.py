#!/usr/bin/env python3
"""✋️ held.py <stage> | --hold <stage> <why> | --where | --test: the one reader of held-stages.txt for every tool that lands or clears a stage. A line names one stage, whole, with or without `-stage`; what follows a `#` is a remark; `file: <end of a path>` holds every stage that changes, adds or deletes such a file; `folder: <folders in a row>` every stage with a file below them. A stage named `CHECK-ONLY` is always held. `--hold` adds the line if none holds the stage yet: every tool that cuts or joins stages calls it, so a cut stage is held from its first minute. Exit 0: free; 1: held, the line is printed; anything else (no list, no stage.json) counts as held too. The list lies in ~/.local/share/semio/fast-landings as soon as it is there, else beside this file; `--where` prints the place. Before, apply-stage.py compared the start of a name and a remark made a line void there, before-go.py compared the whole name and did not know `file:` (1 January, 01:57)."""
import json,os,sys
T=os.path.dirname(os.path.abspath(__file__));S=os.path.expanduser("~/.local/share/semio/")
NEW=S+"fast-landings/held-stages.txt"
place=lambda new=NEW,old=T+"/held-stages.txt":new if os.path.lexists(new) else old
bare=lambda n:n[:-6] if n.endswith("-stage") else n
plain=lambda p:p.replace("\ufe0f","")
def reasons(text,stage,paths):
    """🔎️ Every line that holds this stage."""
    found=[]
    for line in text.split("\n"):
        l=line.split("#",1)[0].strip()
        if l.startswith("file:"):
            end=plain(l[5:].strip())
            if not end or any(plain(p).endswith(end) for p in paths):found.append(line.strip())
        elif l.startswith("folder:"):
            part="/"+plain(l[7:].strip()).strip("/")+"/"
            if part=="//" or any(part in "/"+plain(p) for p in paths):found.append(line.strip())
        elif l and bare(l)==bare(stage):found.append(line.strip())
    if "CHECK-ONLY" in stage:found.append("(the name says CHECK-ONLY)")
    return found
def touched(stage):
    d=S+bare(stage)+"-stage/";m=json.load(open(d+"stage.json",encoding="utf8"))
    return [*m.get("bases",{}),*(m.get("deletes") or []),*[os.path.relpath(os.path.join(r,f),d+"tree") for r,_,g in os.walk(d+"tree") for f in g]]
def hold(stage,why,file=None):
    """✍️ One remark and one line at the end, added in one write; lines of others stay."""
    file=file or place();t=open(file,encoding="utf8").read();known=any(bare(l.split("#",1)[0].strip())==bare(stage) for l in t.split("\n"))
    if not known:
        with open(file,"a",encoding="utf8") as f:f.write(("" if t.endswith("\n") or not t else "\n")+"# "+" ".join(why.split())+"\n"+bare(stage)+"\n")
    return not known
def test():
    import tempfile
    with tempfile.TemporaryDirectory() as d:
        assert place(d+"/new",d+"/old")==d+"/old";open(d+"/new","w").close();assert place(d+"/new",d+"/old")==d+"/new"
        f=d+"/l";open(f,"w").write("old # x");assert hold("new-stage","why\nso",f) and not hold("new","again",f) and not hold("old","again",f) and open(f).read()=="old # x\n# why so\nnew\n" and reasons(open(f).read(),"new-stage",[])
    assert reasons("","a-CHECK-ONLY-stage",[])
    t="# remark\none # why\ntwo-stage\nfile: 🔌️mcp/a.json\n"
    assert reasons(t,"one-stage",[])==["one # why"] and reasons(t,"one",[]) and reasons(t,"two",[])==["two-stage"] and not reasons(t,"one-2-stage",[]) and not reasons(t,"remark",[])
    assert reasons(t,"x",["p/🔌mcp/a.json"])==["file: 🔌️mcp/a.json"] and not reasons(t,"x",["p/b.json"]) and reasons("file:","x",["any"])
    f="folder: 🎓️teaching/🧍️staffage # why";assert reasons(f,"x",["a/🎓teaching/🧍staffage/b.rs"]) and not reasons(f,"x",["a/🎓teaching/🧍staffage-2/b.rs","🧍staffage/b"]) and reasons("folder:","x",["any"]);print("passes")
def main(stage):
    r=reasons(open(place(),encoding="utf8").read(),stage,touched(stage))
    for x in r:print("HELD by the line:",x[:200])
    return 1 if r else 0
if __name__=="__main__":sys.exit(test() if sys.argv[1:]==["--test"] else print(place()) if sys.argv[1:]==["--where"] else main(sys.argv[1]) if len(sys.argv)==2 else (0,print("held now" if hold(sys.argv[2],sys.argv[3]) else "was held"))[0] if len(sys.argv)==4 and sys.argv[1]=="--hold" else __doc__)
