#!/usr/bin/env python3
"""🚪 Refuses a light test copy whose test would run live's text of a changed file: Bun loads a file by its REAL path, so a module behind a linked folder takes its own imports from live. Follows, by real path, every relative path written in the loaded sources and every `join(import.meta.dir, "...")`, inside the copy and on into live. Exit 7 when a live file is reached that the stage changes (the way there is named), else 0; files of live that lead to no changed file are counted only. In a copy that holds whole folders (`.copy-whole`) only what a source loads is followed, not every path it names; there the kernel ends any program that reads those folders of live. Not seen: paths put together from variables.
Usage: leaves-the-copy.py --stage=<stage folder> <copy> <test file>... | --test"""
import collections,hashlib,os,pickle,re,shutil,sys,tempfile
sys.dont_write_bytecode=True;sys.path.insert(0,os.path.dirname(os.path.abspath(__file__)));from by_name import Names,NAME
JOIN=re.compile(r'(?:join|resolve)\(\s*import\.meta\.dir\s*,((?:\s*["\'][^"\'\n]+["\']\s*,?)+)\)');PART=re.compile(r'["\']([^"\'\n]+)["\']')
LOADS=re.compile(r'(?:\bfrom|\bimport|\brequire)\s*\(?\s*["\'](\.{1,2}/[^"\'\n]+)["\']|new URL\(\s*["\'](\.{1,2}/[^"\'\n]+)["\']')
def loaded(text): return [a or b for a,b in LOADS.findall(text)]+["/".join(PART.findall(m)) for m in JOIN.findall(text)]
def named(text): return re.findall(r'["\'](\.{1,2}/[^"\'\n]+)["\']',text)+["/".join(PART.findall(m)) for m in JOIN.findall(text)]
TYPES=re.compile(r'\b(?:import|export)\s+type\s+(?:[\w$]+|\*(?:\s+as\s+[\w$]+)?|\{[^}]*\})\s+from\s*["\'][^"\'\n]+["\']');LAZY=re.compile(r'\bimport\(\s*["\'][^"\'\n]+["\']\s*\)');TAKEN=re.compile(r'(?:\bfrom|\bimport|\brequire(?:\.resolve)?)\s*\(?\s*(["\'][^"\'\n]+["\'])')
def sure(text,own):
    """🎯️ What is loaded for certain: no imports of types, and imports made only when a line is reached count in the stage's own files and the tests alone."""
    text=TYPES.sub("",text);return text if own else LAZY.sub("",text)
class Facts:
    """🗃️ What the sources name, kept from run to run in one file beside the copy (`LINK_FACTS`, else nothing is kept). A row counts only while the file has the same number, size, time of its text and time of its last change of any kind, and while this program and `by_name.py` have the same text; so an answer is always that of the text as it stands."""
    def __init__(self):
        self.at=os.environ.get("LINK_FACTS");self.rows={};self.used={};here=os.path.dirname(os.path.abspath(__file__));self.by=hashlib.sha256(b"".join(open(f,"rb").read() for f in(os.path.abspath(__file__),here+"/by_name.py"))).hexdigest()
        try:
            by,rows=pickle.load(open(self.at,"rb")) if self.at else ("",{})
            if by==self.by:self.rows=rows
        except (OSError,ValueError,EOFError,TypeError,pickle.UnpicklingError):pass
    def of(self,path,own):
        s=os.stat(path);sign=(s.st_ino,s.st_dev,s.st_size,s.st_mtime_ns,s.st_ctime_ns);k=(path,own);row=self.rows.get(k)
        if row is None or row[0]!=sign:
            text=open(path,encoding="utf8",errors="ignore").read();plain=sure(text,own);row=(sign,NAME.findall(text),loaded(text),named(text),NAME.findall("\n".join(TAKEN.findall(plain))),loaded(plain))
        self.used[k]=row;return row[1:]
    def keep(self):
        if not self.at:return
        with open(f"{self.at}.{os.getpid()}","wb") as f:pickle.dump((self.by,self.used),f,4)
        os.replace(f"{self.at}.{os.getpid()}",self.at)
def lay(copy,live,rel):
    """📥️ Makes one file of live's a file of the copy's own; links on the way become folders whose entries are links as before. Removes only links inside the copy."""
    at=copy
    for q in os.path.dirname(rel).split("/"):
        at+="/"+q
        if os.path.islink(at):
            to=os.path.realpath(at);os.unlink(at);os.mkdir(at)
            for n in os.listdir(to):os.symlink(to+"/"+n,at+"/"+n)
        if os.path.realpath(at)!=at:raise SystemExit("would leave the copy: "+at)
    o=copy+"/"+rel
    if os.path.islink(o):os.unlink(o)
    shutil.copyfile(live+"/"+rel,o);return o
def look(stage,copy,tests,live):
    folders={"/":"/"};asked=set()
    def folder(d):
        """📁️ The real path of a folder, by that of the folder above it, so each folder is looked at once."""
        if d not in folders:
            p=folder(os.path.dirname(d)).rstrip("/")+"/"+os.path.basename(d);folders[d]=os.path.realpath(p) if os.path.islink(p) else p
        return folders[d]
    def real(place):
        """🧭️ The real path, with every folder resolved once."""
        d,b=os.path.split(place);p=folder(d).rstrip("/")+"/"+b;return os.path.realpath(p) if os.path.islink(p) else p
    copy,live=os.path.realpath(copy),os.path.realpath(live);tree=stage+"/tree";changed={os.path.relpath(os.path.join(a,f),tree) for a,_,fs in os.walk(tree) for f in fs if not f.startswith("._")}
    whole=os.path.isfile(copy+"/.copy-whole");names=Names(copy);far=Names(live);came={};edges={};firm={};own=changed|{os.path.normpath(t) for t in tests};todo=collections.deque((os.path.join(copy,t),None) for t in tests);bad=[];facts=Facts()
    while todo:
        place,by=todo.popleft()
        if place in asked: continue
        asked.add(place);path=real(place)
        if whole and os.environ.get("LAY")=="1" and path.startswith(live+os.sep) and not path.startswith(copy+os.sep) and path[len(live)+1:] not in changed and not path[len(live)+1:].startswith((".🧬semio/",".cache/",".git/")) and "/node_modules/" not in path[len(live):] and os.path.isfile(path): path=lay(copy,live,path[len(live)+1:]);folders.clear();folders["/"]="/"
        if path in came or "/node_modules/" in path.replace(copy,"").replace(live,"") or not os.path.isfile(path): continue
        came[path]=by
        if path.startswith(live+os.sep) and not path.startswith(copy+os.sep) and path[len(live)+1:] in changed: bad.append(path);continue
        if not path.endswith((".ts",".tsx",".mts",".mjs",".cjs",".js")): continue
        home=copy if path.startswith(copy+os.sep) else live;packs,loads,says,packs_sure,loads_sure=facts.of(path,os.path.relpath(path,home) in own);far_or_near=names if home==copy else far;here=os.path.dirname(path)
        files=lambda specs:[os.path.join(home,n) for n in sorted({f for spec in specs for f in far_or_near.files(spec)})]
        pack=files(packs);edges[path]=pack+[os.path.normpath(os.path.join(here,n)) for n in loads]
        if os.environ.get("LOADED_LIST"):firm[path]=files(packs_sure)+[os.path.normpath(os.path.join(here,n)) for n in loads_sure]
        for n in pack: todo.append((n,path))
        for name in (loads if whole else says): todo.append((os.path.normpath(os.path.join(here,name)),path))
    facts.keep()
    if os.environ.get("LOADED_LIST"):
        for ways_on,end in((edges,""),(firm,".sure")):
            really=set();more=collections.deque(real(os.path.join(copy,x)) for x in tests)
            while more:
                p=more.popleft()
                if p in really or p not in came:continue
                really.add(p);more.extend(real(x) for x in ways_on.get(p,[]))
            with open(os.environ["LOADED_LIST"]+end,"a",encoding="utf8") as f:f.write("".join(p[len(copy)+1:]+"\n" for p in sorted(really) if p.startswith(copy+os.sep)))
    outside=sum(p.startswith(live+os.sep) and not p.startswith(copy+os.sep) for p in came);ways=[]
    for p in bad:
        way=[p]
        while came[way[-1]]: way.append(came[way[-1]])
        ways.append([("live " if w.startswith(live+os.sep) and not w.startswith(copy+os.sep) else "copy ")+w.split("/🔨️modules/")[-1][-70:] for w in reversed(way)])
    return len(came),outside,ways,[p[len(live)+1:] for p in came if p.startswith(live+os.sep) and not p.startswith(copy+os.sep)]
def test():
    with tempfile.TemporaryDirectory() as d:
        def put(p,t): os.makedirs(os.path.dirname(d+"/"+p),exist_ok=True);open(d+"/"+p,"w").write(t)
        put("live/a/x.ts","export const v=1");put("live/b/y.ts",'import "../a/x.ts"');put("live/t/t.ts",'import "../b/y.ts"');put("live/t/s.ts",'spawn(join(import.meta.dir,"..","b","y.ts"))');put("live/c/z.ts","1");put("live/t/u.ts",'import "../c/z.ts";import "../a/x.ts"');put("stage/tree/a/x.ts","export const v=2")
        for p in("a/x.ts","t/t.ts","t/s.ts","t/u.ts"): put("copy/"+p,open(d+"/"+("stage/tree/" if p=="a/x.ts" else "live/")+p).read())
        for n in "bc": os.symlink(f"{d}/live/{n}",f"{d}/copy/{n}")
        run=lambda t:look(d+"/stage",d+"/copy",[t],d+"/live")
        assert len(run("t/t.ts")[2])==1 and len(run("t/s.ts")[2])==1,"an import and a started program behind a linked folder must be refused"
        assert run("t/u.ts")[1:3]==(1,[]),"a linked folder that leads to no changed file is only counted"
        os.unlink(d+"/copy/b");put("copy/b/y.ts",'import "../a/x.ts"');assert run("t/t.ts")[1:3]==(0,[]) and run("t/s.ts")[1:3]==(0,[]),"real folders pass"
        os.environ["LOADED_LIST"]=d+"/list";put("copy/t/w.ts",'import "../a/x.ts";const only="../c2/m.ts"');put("copy/c2/m.ts","1");run("t/w.ts");assert sorted(open(d+"/list").read().split())==["a/x.ts","t/w.ts"],open(d+"/list").read();os.unlink(d+"/list");os.unlink(d+"/list.sure");put("copy/k/a.ts","1");put("copy/k/b.ts",'import "./e.ts"');put("copy/k/c.ts","1");put("copy/k/e.ts","1");put("copy/k/m.ts",'import type { A } from "./c.ts";const f=()=>import("./b.ts")');put("copy/t/v.ts",'import "../k/m.ts";await import("../k/a.ts")');run("t/v.ts");assert sorted(open(d+"/list.sure").read().split())==["k/a.ts","k/m.ts","t/v.ts"],open(d+"/list.sure").read();assert len(open(d+"/list").read().split())==6;del os.environ["LOADED_LIST"]
    with tempfile.TemporaryDirectory() as d:
        os.environ["LINK_FACTS"]=d+"/facts";f=d+"/f.ts";open(f,"w").write('import "./one.ts"');s=os.stat(f);x=Facts();assert x.of(f,False)[1]==["./one.ts"];x.keep();assert Facts().rows
        open(f,"w").write('import "./two.ts"');os.utime(f,ns=(s.st_atime_ns,s.st_mtime_ns));assert os.stat(f).st_size==s.st_size and Facts().of(f,False)[1]==["./two.ts"],"a new text with the old size and time is read again";del os.environ["LINK_FACTS"]
    print("passes")
if __name__=="__main__":
    if sys.argv[1:]==["--test"]: test();sys.exit()
    stage=sys.argv[1].split("=",1)[1];n,outside,ways,far=look(stage,sys.argv[2],sys.argv[3:],os.path.expanduser("~/Documents/semio"));print(f"[copy] {n} files read, {outside} of them live's, {len(ways)} live texts of changed files reached"+(": live's are "+", ".join(p[-90:] for p in far[:3]) if far else ""))
    for w in ways[:5]:
        door=next(i for i,x in enumerate(w) if x.startswith("live "));print(f"  {w[0]} ... {w[door-1]}  ->  {w[door]} ... {w[-1]} ({len(w)} steps)")
    sys.exit(7 if ways else 0)
