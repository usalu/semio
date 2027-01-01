#!/usr/bin/env python3
"""🪜️ land-in-steps.py <joint stage> <name>: cuts a joint stage so that on live no text ever asks for a name that is not there yet, and lays the way back the same way round. Steps: new files but the tests; then changed files that others of the stage take a new name from; then the rest, new tests among it. A file that takes a new name from one of its own step moves on to the next. Way back: last step first, its old texts, the new files away at the end. Tries every state forward and back in an empty folder: no import of these files leads nowhere, and no imported name is missing that the file named lets one see. Lays `<name>-step-N-stage` and `<name>-way-back-N-stage`, all held. Starts nothing.
@see way-back-of.py, land-dry.py"""
import hashlib,json,os,re,shutil,subprocess,sys,tempfile
T=os.path.dirname(os.path.abspath(__file__));S=os.path.expanduser("~/.local/share/semio/");L=os.path.expanduser("~/Documents/semio/");CODE=(".ts",".mts",".mjs",".tsx")
def sha(p):return hashlib.sha256(open(p,"rb").read()).hexdigest() if os.path.isfile(p) else None
def imports(path,text):
    """🔗️ (file, names) of each relative import, static or awaited with names taken apart."""
    out=[]
    for names,x in re.findall(r"""import\s*(?:type\s*)?\{([^}]*)\}\s*from\s*["'](\.[^"']+)["']""",text)+re.findall(r"""\{([^{}]*)\}\s*=\s*await\s+import\(\s*["'](\.[^"']+)["']""",text):out.append((os.path.normpath(os.path.join(os.path.dirname(path),x)),[re.split(r"\s+as\s+|:",y.strip())[0].removeprefix("type ").strip() for y in names.split(",") if y.strip()]))
    return out+[(os.path.normpath(os.path.join(os.path.dirname(path),x)),[]) for x in re.findall(r"""(?:\bfrom\s*|\bimport\s*\(?\s*)["'](\.\.?/[^"']+)["']""",text)]
def shows(text,name):return bool(re.search(r"\b"+re.escape(name)+r"\b",text)) or bool(re.search(r"export\s*\*",text))
def steps(new,changed,old,now):
    """✂️ changed files to their step, 1 and up; old, now: path to text."""
    late=[p for p in new if "🧪️tests/" in p] if changed else [];new=[p for p in new if p not in late];at={p:1 for p in changed};again=True
    while again:
        again=False
        for p in changed:
            for q,names in imports(p,now[p]) if p.endswith(CODE) else []:
                if q in changed and q!=p and any(not shows(old[q],n) for n in names) and at[p]<=at[q]:
                    at[p]=at[q]+1;again=True
                    if at[p]>len(changed):raise SystemExit("two changed files take new names from each other: "+p+" | "+q)
    top=max(at.values(),default=1);return [list(new)]*bool(new)+[g for k in range(1,top) for g in [[p for p in changed if at[p]==k and any(p==q and at[r]>k and any(not shows(old[p],n) for n in names) for r in changed if r.endswith(CODE) for q,names in imports(r,now[r]))]] if g]+[[p for p in changed if at[p]==top or not any(p==q and any(not shows(old[p],n) for n in names) for r in changed if r.endswith(CODE) for q,names in imports(r,now[r]))]+late]
def faults(state,live):
    """🕳️ What is asked for and not there; state: path to text or None for the files of the stage."""
    out=[]
    for p,t in state.items():
        if t is None or not p.endswith(CODE):continue
        for q,names in imports(p,t):
            x=state[q] if q in state else live(q)
            if x is None:out.append((p[-50:],q[-50:],"no file"))
            elif q.endswith(CODE):out+=[(p[-50:],q[-50:],n) for n in names if not shows(x,n)]
    return out
def lay(name,title,files,deletes,bases,source):
    assert not os.path.exists(S+name),name
    for p in files:os.makedirs(os.path.dirname(S+name+"/tree/"+p),exist_ok=True);shutil.copyfile(source+p,S+name+"/tree/"+p)
    os.makedirs(S+name+"/tree",exist_ok=True);json.dump({"version":1,"id":name[:-6],"lane":"agent","title":title,"after":[],"deletes":deletes,"bases":bases},open(S+name+"/stage.json","w",encoding="utf8"),ensure_ascii=False,indent=1)
    subprocess.run([sys.executable,"-I",T+"/held.py","--hold",name[:-6],"laid by land-in-steps.py; waits for the papers and the named word"],capture_output=True);print(name,len(files)+len(deletes),"|",subprocess.run([sys.executable,"-I",T+"/stage-sum.py",name],capture_output=True,text=True).stdout.split(" ")[0])
def main(joint,name):
    b=json.load(open(S+joint+"/stage.json",encoding="utf8"))["bases"];tree=S+joint+"/tree/";rd=lambda p:open(p,encoding="utf8").read() if os.path.isfile(p) else None
    if [p for p,h in b.items() if sha(L+p)!=h]:print("live has moved under the joint stage");return 1
    now={p:rd(tree+p) for p in b};old={p:rd(L+p) for p in b};cut=steps([p for p in b if b[p] is None],[p for p in b if b[p]],old,now);assert sorted(p for g in cut for p in g)==sorted(b);state=dict(old);ok=True;look=lambda w:(lambda f:(print(w,"| faults:",f[:4] or 0),not f)[1])(faults(state,lambda q:rd(L+q)))
    ok&=look("today")
    for i,g in enumerate(cut,1):state.update({p:now[p] for p in g});ok&=look(f"step {i}, {len(g)} files")
    for i,g in enumerate(reversed(cut),1):state.update({p:old[p] for p in g});ok&=look(f"back {i}, {len(g)} files")
    if not ok or state!=old:print("NOT LAID");return 1
    for i,g in enumerate(cut,1):lay(f"{name}-step-{i}-stage",f"{joint[:-6]}, step {i} of {len(cut)}",g,[],{p:b[p] for p in g},tree)
    for i,g in enumerate(reversed(cut),1):lay(f"{name}-way-back-{i}-stage",f"Way back of {name}, {i} of {len(cut)}",[p for p in g if b[p]],[p for p in g if not b[p]],{p:sha(tree+p) for p in g},L)
    return 0
def test():
    old={"a.ts":"export const x=1","u.ts":"","c.json":"{}","v.ts":""};now={"n.ts":"export const z=1","a.ts":'import {z} from "./n.ts";export const x=1;export const y=2',"u.ts":'import {y} from "./a.ts"',"c.json":"[]","v.ts":'const {y}=await import("./a.ts")'};g=steps(["n.ts"],["a.ts","u.ts","c.json","v.ts"],old,now);assert g==[["n.ts"],["a.ts"],["u.ts","c.json","v.ts"]],g
    assert faults({"u.ts":now["u.ts"],"a.ts":old["a.ts"]},lambda q:None)==[("u.ts","a.ts","y")] and faults({"a.ts":now["a.ts"]},lambda q:None)[0][2]=="no file" and not faults(now,lambda q:None)
    assert steps(["n.ts","🧪️tests/t.ts"],["c.json"],old,now)==[["n.ts"],["c.json","🧪️tests/t.ts"]]
    assert steps([],["a.ts"],{"a.ts":"1"},{"a.ts":"2"})==[["a.ts"]];assert imports("a.ts",'if(x){return;}\\ntry{const {y}=await import("./b.ts")')[0]==("b.ts",["y"]);print("all good")
if __name__=="__main__":sys.exit(test() if sys.argv[1:]==["test"] else main(*sys.argv[1:]) if len(sys.argv)==3 else __doc__)
