#!/usr/bin/env python3
"""🧰️ tools-left-behind.py lay <part of a path>... | test: a tool file that live names and nobody has received keeps every Mac from taking over new tools (`📸️snapshot/🗃️entries/🔌️capture.ts`, 1 January 2027, 13:23). Lays those of left-behind-now.json whose path holds one of the parts as a HELD stage `left-behind-tools-<day>-<time>`, byte for byte from the Mac whose sent text asks for them, with what they name themselves and nobody has either. New files only; stops at a name its Mac does not have. What opens a way for all: the coordinating session's rule of 1 January 2027, 13:20; a would-promote with the stage must be green before anybody lifts it.
@see workspace-bell.py, arrivals-complete.py, promote-chain.sh"""
import importlib.util,json,os,re,subprocess,sys,time
T=os.path.dirname(os.path.abspath(__file__));KEPT=os.path.expanduser("~/.local/share/semio/fast-landings");S=os.path.expanduser("~/.local/share/semio/");L=os.path.expanduser("~/Documents/semio/")
def names(path,text):
    """🔗️ The files a text loads by a relative path with an ending."""
    return {os.path.normpath(os.path.join(os.path.dirname(path),x)) for x in re.findall(r'''(?:from|import)\s*\(?\s*["'](\.{1,2}/[^"'\n]+\.(?:ts|tsx|mts|mjs|json|py|c|zig))["']''',text)}
def gather(want,fetch,there):
    """🧺️ want: path to Mac. Every wanted file and, step by step, what it names and live lacks, from the same Mac. Gives texts by path and what a Mac does not have."""
    got,lost={},[]
    while want:
        new={}
        for m in sorted(set(want.values())):new.update(fetch(m,[p for p,x in want.items() if x==m]))
        lost+=[p for p in want if p not in new];got.update({p:(want[p],b) for p,b in new.items()})
        want={q:want[p] for p,b in new.items() for q in names(p,b.decode("utf8","replace")) if q not in got and q not in lost and not there(q)}
    return got,lost
def lay(parts):
    spec=importlib.util.spec_from_file_location("bell",T+"/workspace-bell.py");bell=importlib.util.module_from_spec(spec);spec.loader.exec_module(bell)
    rows=json.load(open(KEPT+"/left-behind-now.json",encoding="utf8"))["files"];want={p:r["sender"] for p,r in rows.items() if any(x in p for x in parts) and not os.path.exists(L+p)};got,lost=gather(want,bell.fetch,lambda q:os.path.exists(L+q))
    for p in lost:print("ITS MAC DOES NOT HAVE IT:",p)
    if not got or lost:return 1
    n="left-behind-tools-"+time.strftime("%d-%H%M%S");d=S+n+"-stage/";subprocess.run([sys.executable,"-I",T+"/held.py","--hold",n,"laid by tools-left-behind.py, to be looked at"],capture_output=True)
    for p,(m,b) in got.items():os.makedirs(os.path.dirname(d+"tree/"+p),exist_ok=True);open(d+"tree/"+p,"wb").write(b);print(m,len(b),p)
    json.dump({"version":1,"id":n,"lane":"agent","title":f"{len(got)} tool files that the sync of {', '.join(sorted({m for m,b in got.values()}))} left behind; sent texts on live name them, and no Mac can take over new tools without them","after":[],"deletes":[],"bases":{p:None for p in got}},open(d+"stage.json","w",encoding="utf8"),ensure_ascii=False,indent=1);print(n+"-stage",subprocess.run([sys.executable,"-I",T+"/stage-sum.py",n+"-stage"],capture_output=True,text=True).stdout.strip());return 0
def test():
    F={"m":{"a/b.ts":b'import {x} from "./c.ts";\nimport y from "../live.ts";const s="./no.ts";',"a/c.ts":b'await import("./gone.ts")'},"n":{"z.ts":b""}};f=lambda m,ps:{p:F[m][p] for p in ps if p in F[m]}
    got,lost=gather({"a/b.ts":"m","z.ts":"n"},f,lambda q:q=="live.ts");assert sorted(got)==["a/b.ts","a/c.ts","z.ts"] and lost==["a/gone.ts"] and got["a/c.ts"][0]=="m";print("all good")
if __name__=="__main__":
    if sys.argv[1:]==["test"]:test()
    elif sys.argv[1:2]==["lay"] and len(sys.argv)>2:sys.exit(lay(sys.argv[2:]))
    else:print(__doc__)
