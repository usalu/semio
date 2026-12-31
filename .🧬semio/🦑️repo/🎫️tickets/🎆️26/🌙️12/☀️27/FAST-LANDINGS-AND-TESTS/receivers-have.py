#!/usr/bin/env python3
"""📡️ receivers-have.py <stage>: before a landing, asks every receiving machine whether it has what the changed files of the stage newly ask for: a file they load for the first time, or one from which they take a name (or a JSON file they load) that their text on live did not take, also when that file lies outside the stage. Types are left out, they are gone when a program runs. Asked anew each time (`who-has.py --ask`), never from an older reading. Exit 0: all have it, or nothing new is asked for; 1: a machine lacks something, it is named; 2: a machine could not be read, or a new file of the stage is asked for that is not on live yet (then the stage needs two landings). NOT seen: names through `import * as`, a changed meaning under an old name, a key asked of a table that was loaded before, Rust. | --test"""
import json,os,re,subprocess,sys
S=os.path.expanduser("~/.local/share/semio/");L=os.path.expanduser("~/Documents/semio/");W=os.path.dirname(os.path.abspath(__file__))+"/../EVERY-WORKER-READY-AND-SELF-HEALING/who-has.py"
ALL="m02,m03,m06,m07,m08,m10,m11,m14,m15,m16,m17,m18,m20,m21,m22"
TAKES=re.compile(r"""\b(?:import|export)\b\s*(type\b(?!\s*,|\s*from)\s*)?([^;"']*?)\s*\bfrom\s*["'](\.[^"']+)["']|\bimport\s*\(?\s*["'](\.[^"']+)["']|new URL\(\s*["'](\.[^"']+)["']\s*,\s*import\.meta\.url""")
def asks(path,text):
    got={}
    for m in TAKES.finditer(re.sub(r"/\*.*?\*/","",text,flags=re.S)):
        if m[1]:continue
        to=os.path.normpath(os.path.join(os.path.dirname(path),m[3] or m[4] or m[5]));names={n.split(" as ")[0].strip() for g in re.findall(r"\{([^}]*)\}",m[2] or "") for n in g.split(",") if n.strip() and not n.strip().startswith("type ")}
        got.setdefault(to,set()).update(names)
    return got
LAZY=re.compile(r"""\{([^{}]*)\}\s*=\s*await\s+import\(\s*["'](\.[^"']+)["']\s*\)|\(\s*await\s+import\(\s*["'](\.[^"']+)["']\s*\)\s*\)\s*\.\s*([\w$]+)""")
def lazy(path,text):
    """🦥️ Names taken from a file that is loaded only when a line is reached."""
    got={}
    for m in LAZY.finditer(text):got.setdefault(os.path.normpath(os.path.join(os.path.dirname(path),m[2] or m[3])),set()).update([n.split(":")[0].strip() for n in m[1].split(",") if n.strip()] if m[1] else [m[4]])
    return got
def gives(text):
    """🎁️ The names a file exports."""
    return set(re.findall(r"^\s*export\s+(?:declare\s+)?(?:abstract\s+)?(?:async\s+)?(?:function\*?|const|let|class|enum)\s+([\w$]+)",text,re.M))|{n.split(" as ")[-1].strip() for g in re.findall(r"^\s*export\s*\{([^}]*)\}",text,re.M) for n in g.split(",") if n.strip()}
def news(path,old,new):
    a,b=asks(path,old),asks(path,new)
    for g,t in((a,old),(b,new)):
        for to,n in lazy(path,t).items():g.setdefault(to,set()).update(n)
    return {to:sorted(b[to]-a.get(to,set())) for to in b if to not in a or b[to]-a[to]}
def test():
    old='import {a,b as c} from "./x.ts";import t from "./t.json";import type {T} from "./k.ts"'
    assert news("d/f.ts",old,old)=={};assert news("d/f.ts",old,old.replace("a,","a,n,"))=={"d/x.ts":["n"]};assert news("d/f.ts",old,old+';import "../y.ts";const z=await import("./z.ts")')=={"y.ts":[],"d/z.ts":[]}
    assert news("d/f.ts",old,old+';import type {U} from "./u.ts";import {type V} from "./x.ts"')=={},"types are gone at run time";assert news("d/f.ts",old,'import {a} from "./x.ts"')=={};assert news("d/f.ts","",'export {q} from "./q.ts"')=={"d/q.ts":["q"]};assert news("d/f.ts",old,old+';import{q}from"./q.ts";import z,{w as v}from"../w.ts";export*from"./e.ts"')=={"d/q.ts":["q"],"w.ts":["w"],"d/e.ts":[]},"without spaces";assert news("d/f.ts",old,old+';import type{U}from"./u.ts"')=={};assert news("d/f.ts",old,old+';import type from "./t.ts"')=={"d/t.ts":[]}
    assert news("d/f.ts",old,old+';function f(){const{q,w:v}=await import("./l.ts")};(await import("./m.ts")).run()')=={"d/l.ts":["q","w"],"d/m.ts":["run"]},"names of files loaded late";assert gives("export async function a(){}\nexport const b=1;\nexport{c as d,e};\nexport type T=1")=={"a","b","d","e"}
    print("passes")
def main(s):
    stage=json.load(open(S+s+"/stage.json"));gone=set(stage.get("deletes",[]));b={p:h for p,h in stage["bases"].items() if p not in gone};need={};wait=[];absent=[]
    for p in b:
        if not re.search(r"\.[cm]?[jt]sx?$",p) or "🧪️tests/" in p or re.search(r"\.test\.",p):continue
        new=open(S+s+"/tree/"+p,encoding="utf8").read();old=open(L+p,encoding="utf8").read() if b[p] and os.path.isfile(L+p) else None
        if old is None:continue
        for to,names in news(p,old,new).items():need.setdefault(to,set()).update(names or ["the file"])
    if not need:print("RECEIVERS: nothing new is asked for by a changed file");return 0
    for to in list(need):
        print("asked for:",", ".join(sorted(need[to])),"|",to[-90:])
        if to in b and open(S+s+"/tree/"+to,"rb").read()!=(open(L+to,"rb").read() if os.path.isfile(L+to) else None):
            if b[to] and os.path.isfile(L+to) and "the file" not in need[to] and need[to]<=gives(open(L+to,encoding="utf8").read()):print("  live's text of it gives these names already, so the order of the two files does not matter for loading; its meaning is for the author to judge")
            else:wait.append(to)
        elif not os.path.isfile(L+to):print("NOT A FILE ON LIVE:",to);return 2
        elif re.search(r"\.[cm]?tsx?$",to):
            t=open(L+to,encoding="utf8").read();miss=need[to]-{"the file","default"}-gives(t)
            if miss and not re.search(r"^\s*export\s*\*",t,re.M):absent.append((to,sorted(miss)))
    if absent:
        for to,m in absent:print("NOT ON LIVE YET, another stage must land first:",", ".join(m),"|",to[-90:])
        return 2
    if wait:print("TWO LANDINGS: the stage brings this itself and it is not on live yet:",*wait,sep="\n  ");return 2
    r=subprocess.run([sys.executable,"-I",W,"--ask","--only",ALL,*sorted(need)],cwd=L,capture_output=True,text=True);out=[l for l in r.stdout.split("\n") if re.match(r"(ok|NOT|\S+) +m\d\d ",l)];print("\n".join(l[:200] for l in out));seen={m for l in out for m in re.findall(r"^\S+ +(m\d\d) ",l)};bad=[l for l in out if not l.startswith("ok")];lost=sorted(set(ALL.split(","))-seen)
    if lost:print("RECEIVERS: not read:",", ".join(lost));return 2
    print("RECEIVERS:","all 15 have it" if not bad else f"{len(bad)} lack something");return 1 if bad else 0
if __name__=="__main__":sys.exit(test() if sys.argv[1:]==["--test"] else main(sys.argv[1]) if len(sys.argv)==2 else __doc__)
