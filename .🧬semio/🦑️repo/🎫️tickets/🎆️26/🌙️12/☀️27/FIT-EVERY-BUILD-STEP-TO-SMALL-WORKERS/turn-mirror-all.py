#!/usr/bin/env python3
"""♻️ One standing light copy per turn, brought up to date instead of laid anew: turn-mirror-all.py <stage folder> <copy> <test file>... | --test [rounds]
What lies in it: every program source and manifest below `🧰️framework`, `✏️s` and `🌎️hub` as a file of its own, whatever the tests name, so no module a test loads has its real path in live (not below node_modules, target, dist, .cache, 🗑️generated or behind links; a folder that is real only for such a file keeps its other files as links), with the `🧬️schema` folder beside each of these sources and the `.json` files they quote; the files the source authorizer's lists declare; whatever a caller names besides (`Mirror(..., also={"some/folder"})`); and, with their whole folders as files of their own, every file the stage's files and the tests load or start, by path or by package name, every file beside one, and the `🧬️schema` folders beside and above all these, as files of its own; what a test puts together while it runs, as far as it can be read: a path from the root of the checkout in one of its strings or data files, and such a folder with one of the test's own endings (`join(root, owner, "📜️script.ts")`); the folder of every relative `.json` path a source quotes as a real folder, even when the file is absent (the source authorizer refuses a link on the way to either; `authorizer-sees-links.py <copy>` shows what is left); everything else as a link to live; the stage's text over it. What earlier runs brought stays, as live's present text.
Looked at each time, by size, time and change time: every own file against its record (a test wrote to it) and against live (live moved), every own folder and its counterpart on live (something came or went), every folder below the three source folders against its record (only a changed one is listed again). The looks run in threads. Only what differs is laid again, through gentle-copy.py (one lock, rests, the beat of the sync). The record beside the copy is taken away while it works, so a copy whose update was cut off is never believed: it is moved aside and laid whole.
No write goes through a link: before each one the real path of its folder must be its place in the copy, else the program ends; an own folder that became a link is made a folder again. The caller runs it under no-write-to-live.sh besides.
Not seen: a change that keeps size, time and change time, which only a program with rights over the clock can make."""
import collections,contextlib,gc,importlib.util,json,os,random,re,shutil,stat,sys,tempfile,time
from concurrent.futures import ThreadPoolExecutor
HERE=os.path.dirname(os.path.abspath(__file__))
def beside(name):
    """🧲️ A program of this folder as a module, without a change to the search path and without written bytecode."""
    s=importlib.util.spec_from_file_location(name.replace("-","_"),f"{HERE}/{name}.py");m=importlib.util.module_from_spec(s)
    with open(s.origin,encoding="utf8") as f:exec(compile(f.read(),s.origin,"exec"),m.__dict__)
    return m
by_name=beside("by_name");Names,NAME=by_name.Names,by_name.NAME
JOIN=re.compile(r'(?:join|resolve)\(\s*import\.meta\.dir\s*,((?:\s*["\'][^"\'\n]+["\']\s*,?)+)\)');PART=re.compile(r'["\']([^"\'\n]+)["\']');JSONS=re.compile(r'(["\'`])(\.{1,2}/[^"\'`\\\r\n$]+\.json)\1');SOURCE=(".ts",".tsx",".mts",".cts",".mjs",".cjs",".js",".jsx");PATHS=re.compile(r'["\'](\.{1,2}/[^"\'\n]+)["\']')
SCHEMA="🧬️schema";STRINGS=re.compile(r'(["\'`])([^"\'`\\\n$]{1,240})\1');SKIP=("node_modules","target","dist",".cache","🗑️generated");ROOT={"package.json","📋️project.json"};GIVEN={"node_modules",".cache",".🧬semio"};VERSION=2
TOPS=("🧰️framework","✏️s","🌎️hub");MANIFESTS=("package.json","📋️project.json");UNNAMED=("node_modules","target","dist",".cache");THREADS=32;HOLD=120
LIBRARY="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library";AUTHORIZER=LIBRARY+"/⚡️caching/🚀️bootstrap/🛠️tools/🔏️authorizers/🧬️schema/🔣️.json";ROSTER=LIBRARY+"/🏗️build/🕸️graph/🔐️authority/📋️sources/🔣️.json"
def program(n):return n.endswith(SOURCE) or n in MANIFESTS or n.startswith("tsconfig") and n.endswith(".json")
def look(path,own=False):
    try:s=os.lstat(path) if own else os.stat(path)
    except OSError:return None
    return [s.st_size,s.st_mtime_ns,s.st_ctime_ns,s.st_mode]
def up(rel):
    if os.path.isabs(rel):raise SystemExit("not a path from the root of the checkout: "+rel)
    while rel:
        rel=os.path.dirname(rel);yield rel
class Mirror:
    def __init__(self,stage,copy,live,lay,also=()):
        if os.path.islink(copy):raise SystemExit("the copy itself is a link, nothing written: "+copy)
        self.T=stage+"/tree/";self.W=os.path.realpath(copy);self.L=os.path.realpath(live)+"/";self.lay=lay;self.record=self.W+".state.json";self.mine={os.path.relpath(os.path.join(a,f),self.T) for a,_,fs in os.walk(self.T) for f in fs if not f.startswith("._")};self.told=collections.Counter();self.memo={};self.also={os.path.normpath(a) for a in also};self.stats={};self.files={};self.folders=set();self.solid=set();self.want=set();self.touched=set();self.moved=False
    def st(self,path):
        """👁️ One look at a place outside the copy, kept for the rest of the update."""
        if path not in self.stats:self.stats[path]=look(path)
        return self.stats[path]
    def isfile(self,path):s=self.st(path);return s is not None and stat.S_ISREG(s[3])
    def isdir(self,path):s=self.st(path);return s is not None and stat.S_ISDIR(s[3])
    def many(self,work,items):
        """🧵️ The same work for many items, in portions on threads, answers in order; few items at once."""
        if len(items)<=128:return [work(i) for i in items]
        with ThreadPoolExecutor(THREADS) as pool:return [x for part in pool.map(lambda part:[work(i) for i in part],[items[i:i+128] for i in range(0,len(items),128)]) for x in part]
    def see(self,item):
        """🔭️ One folder below the source folders: its times, its programs (in a schema folder: all its files) and its folders; listed only when its times are not those of the record."""
        d,was=item[:2];path=self.L+d
        try:s=os.lstat(path)
        except OSError:return None
        if not stat.S_ISDIR(s.st_mode):return None
        stamp=[s.st_mtime_ns,s.st_ctime_ns]
        if was and was[:2]==stamp:return [*stamp,was[2],list(was[3])]
        schema=SCHEMA in d.split("/");skip=("node_modules",) if schema else SKIP;files=[];subs=[]
        try:
            with os.scandir(path) as rows:
                for e in rows:
                    if e.is_dir(follow_symlinks=False):
                        if e.name not in skip:subs.append(e.name)
                    elif (schema or program(e.name)) and not e.name.startswith("._") and e.is_file(follow_symlinks=False):files.append(e.name)
        except OSError:return None
        return [*stamp,sorted(files),sorted(subs)]
    def scan(self,old):
        """🌲️ The folders below the source folders as a tree of [mtime, ctime, files, folders], level by level."""
        tree={};level=[(t,old.get(t),tree,t) for t in TOPS]
        while level:
            seen=self.many(self.see,level);next_=[]
            for (d,was,into,name),node in zip(level,seen):
                if node is None:continue
                subs=node[3];node[3]={};into[name]=node;next_+=[(d+"/"+n,was[3].get(n) if was else None,node[3],n) for n in subs]
            level=next_
        return tree
    def sources(self,tree):
        """🌾️ Every program below the source folders, the files of each schema folder beside one, and the folders of those schema folders: what the source authorizer reads without following a link."""
        files=set();folders=set()
        def whole(d,node):
            folders.add(d);files.update(d+"/"+f for f in node[2])
            for n,c in node[3].items():whole(d+"/"+n,c)
        def walk(d,node):
            mine=[d+"/"+f for f in node[2] if program(f)] if not set(SKIP)&set(d.split("/")) else [];files.update(mine)
            for n,c in node[3].items():walk(d+"/"+n,c)
            if SCHEMA in node[3] and any(f.endswith(SOURCE) for f in mine):whole(d+"/"+SCHEMA,node[3][SCHEMA])
        for t,node in tree.items():walk(t,node)
        return files,folders
    def named(self):
        """🙋️ What the caller names besides: files, and folders with all below them."""
        files=set();folders=set()
        for a in self.also:
            if a.startswith(("..","/")) or a.split("/")[0] in GIVEN|{"."}:continue
            if os.path.isfile(self.source(a)):files.add(a)
            for base,below,fs in os.walk(self.L+a):
                d=os.path.relpath(base,self.L);folders.add(d);below[:]=[n for n in below if n not in UNNAMED and not os.path.islink(os.path.join(base,n))]
                files.update(d+"/"+f for f in fs if not f.startswith("._") and not os.path.islink(os.path.join(base,f)))
        return files,folders
    def declared(self):
        """📜️ The files the source authorizer's own lists name, whatever their kind: it refuses a link to one or on the way to one."""
        out=set()
        for rel,names in((AUTHORIZER,lambda s:[p for row in s["$defs"]["RuntimeDataCompanions"]["const"] for p in row["paths"]]),(ROSTER,lambda s:[s["workspaceLibraryPath"]+"/"+n for n in [s["graphAuthority"]]+s["graphSelf"]+s["graphAdditional"]])):
            try:
                with open(self.source(rel),encoding="utf8") as f:out.update(names(json.load(f)))
            except FileNotFoundError:pass
        return {p for p in out if not p.startswith(("..","/")) and p.split("/")[0] not in GIVEN and self.isfile(self.source(p))}
    def quotes(self,rel):
        try:
            with open(self.source(rel),encoding="utf8") as f:return sorted({p for _,p in JSONS.findall(f.read())})
        except (OSError,UnicodeDecodeError):return []
    def quoted(self,held,files,also):
        """🧷️ The `.json` files and their folders that the sources under `files` quote; a source is read again only when it changed."""
        read=[r for r in files if r.endswith(SOURCE) and (r in also or r not in self.files or self.files[r][1]!=self.st(self.source(r)))]
        for r,c in zip(read,self.many(self.quotes,read)):
            if c:held[r]=c
            else:held.pop(r,None)
        for r in [r for r in held if r not in files]:del held[r]
        found=set();folders=set()
        for q in {os.path.normpath(os.path.join(os.path.dirname(r),p)) for r,c in held.items() for p in c}:
            if q.startswith(("..",".git")) or q.split("/")[0]==".🧬semio" or set(SKIP)&set(q.split("/")):continue
            if self.isfile(self.source(q)):found.add(q)
            d=os.path.dirname(q)
            while d and not self.isdir(self.L+d) and not self.isdir(self.T+d):d=os.path.dirname(d)
            if d:folders.add(d)
        return found,folders
    def source(self,rel):return self.T+rel if rel in self.mine else self.L+rel
    def specs(self,rel):
        """🧾️ The paths and package names a source writes, remembered by size and times of the file."""
        s=self.st(self.source(rel))
        if s is None:return [],[],[]
        held=self.memo.get(rel)
        if held and held[0]==s[:3] and len(held)==4:return held[1:]
        try:t=open(self.source(rel),encoding="utf8").read()
        except (OSError,UnicodeDecodeError):return [],[],[]
        a=sorted(set(PATHS.findall(t)+["/".join(PART.findall(m)) for m in JOIN.findall(t)]));b=sorted(set(NAME.findall(t)));c=sorted({p for _,p in JSONS.findall(t)});self.memo[rel]=[s[:3],a,b,c];return a,b,c
    def needed(self,tests):
        names=Names(self.L,self.source);found=set(tests)|self.mine;queue=collections.deque(sorted(found))
        def follow():
            while queue:
                rel=queue.popleft()
                if not rel.endswith(SOURCE):continue
                a,b,_=self.specs(rel)
                for n in [os.path.normpath(os.path.join(os.path.dirname(rel),x)) for x in a]+[f for x in b for f in names.files(x)]:
                    if n not in found and not n.startswith("..") and self.isfile(self.source(n)):found.add(n);queue.append(n)
        follow();self.put_together(found,queue);follow()
        for d in {os.path.dirname(r) for r in self.mine|set(tests)}:
            held=[]
            for a,below,fs in os.walk(self.L+d):
                below[:]=[n for n in below if n not in SKIP and not os.path.islink(os.path.join(a,n))];held+=[os.path.relpath(os.path.join(a,f),self.L) for f in fs if not f.startswith("._")]
                if len(held)>3000:held=[];break
            found|=set(held)
        self.bare=set();gone=set()
        while True:
            above={d for r in found for d in up(r)}-gone
            if not above:break
            gone|=above
            for d in above:
                for a,below,fs in os.walk(os.path.join(self.L,d,SCHEMA)):
                    self.bare.add(os.path.relpath(a,self.L));below[:]=[n for n in below if n!="node_modules" and not os.path.islink(os.path.join(a,n))]
                    for n in (os.path.relpath(os.path.join(a,f),self.L) for f in fs if not f.startswith("._")):
                        if n not in found and self.isfile(self.source(n)):found.add(n);queue.append(n)
            follow()
        for r in found:
            for p in self.specs(r)[2] if r.endswith(SOURCE) else ():
                d=os.path.dirname(os.path.normpath(os.path.join(os.path.dirname(r),p)))
                if d.startswith("..") or {"node_modules",".cache"}&set(d.split("/")):continue
                while d and not self.isdir(self.L+d) and not self.isdir(self.T+d):d=os.path.dirname(d)
                if d:self.bare.add(d)
        return found|{r for r in ROOT if self.isfile(self.L+r)}
    def own(self,d):
        """🔗️ Whether a folder of the copy really lies in the copy at its place, no link on the way."""
        p=os.path.join(self.W,d) if d else self.W;return os.path.realpath(p)==p
    def inside(self,rel):
        """⛔️ The place of an entry, only if no link leads out of the copy on the way there."""
        if not self.own(os.path.dirname(rel)):raise SystemExit("would write through a link, nothing written there: "+os.path.join(self.W,rel))
        return os.path.join(self.W,rel)
    def put_together(self,found,queue):
        """🧩️ Files a test reaches by a path from the root or by a folder from the root and an ending. Only for tests, and never through the package list at the root: that names every package."""
        tops={e for e in os.listdir(self.L) if e not in GIVEN and not e.startswith((".git","target")) and os.path.isdir(self.L+e)}
        def rooted(text):return {v.rstrip("/") for _,v in STRINGS.findall(text) if v.split("/")[0] in tops and "/node_modules/" not in v and ".." not in v.split("/")}
        def read(rel):
            try:return open(self.source(rel),encoding="utf8").read()
            except (OSError,UnicodeDecodeError):return ""
        def lay(rel):
            if rel not in found and "node_modules" not in rel.split("/") and self.isfile(self.source(rel)):found.add(rel);queue.append(rel)
        for r in sorted(found):
            if "🧪️tests" not in r or not r.endswith(SOURCE):continue
            text=read(r);a,_,c=self.specs(r);bases=rooted(text)
            for q in {os.path.normpath(os.path.join(os.path.dirname(r),x)) for x in a+c if x.endswith(".json")}:
                if "/" in q and not q.startswith("..") and (self.st(self.source(q)) or [1<<30])[0]<400000:bases|=rooted(read(q))
            endings={v for _,v in STRINGS.findall(text) if v.endswith(SOURCE) and not v.startswith((".","/","@")) and v.split("/")[0] not in tops}
            for b in bases:
                if b.endswith(SOURCE+(".json",)):lay(b)
                else:
                    for v in endings:lay(os.path.normpath(b+"/"+v))
    def drop(self,rel):
        """🗑️ Takes one entry out of the copy: a link or file is unlinked, a folder is moved aside, never cleared here."""
        p=self.inside(rel);self.touched.add(os.path.dirname(rel))
        if os.path.islink(p) or os.path.isfile(p):os.unlink(p)
        elif os.path.lexists(p):self.told["aside"]+=1;os.rename(p,f"{os.path.dirname(self.W)}/.gone-{os.path.basename(self.W)}-{time.time_ns()}")
    def put(self,rel):
        """📄️ Lays one file and records what was laid; the look at the source comes first, so a change meanwhile is seen next time."""
        getattr(self.lay,'turn',bool)();a=self.source(rel);s=look(a);self.moved|=a in self.stats and self.stats[a]!=s;self.stats[a]=s;self.drop(rel);p=self.inside(rel)
        try:self.lay.file(self.source(rel),p)
        except FileNotFoundError:self.files.pop(rel,None);return
        self.files[rel]=["stage" if rel in self.mine else "live",s,look(p,True)];self.told["laid"]+=1
    def folder(self,d):
        """📁️ Makes every entry of one own folder right: own files, own folders, else links to live. Every file of a whole folder is an own file, of another folder only those wanted or brought before."""
        here=self.inside(d) if d else self.W;self.touched.update((d,os.path.dirname(d)));whole=d in self.solid
        if os.path.islink(here) or not os.path.isdir(here):
            if d:self.drop(d)
            self.lay.folder(here)
        there=set(os.listdir(self.L+d)) if os.path.isdir(self.L+d) else set();want=there|self.stage.get(d,set())
        for n in sorted(set(os.listdir(here))|want):
            r=os.path.join(d,n);p=os.path.join(here,n)
            if (not d and n in GIVEN) or n=="node_modules":
                if n in there and not os.path.lexists(p):self.lay.link(self.L+r,p)
                continue
            if r in self.folders:continue
            if n not in want:self.drop(r);self.files.pop(r,None);self.told["taken"]+=1
            elif (whole or r in self.want or r in self.files) and self.isfile(self.source(r)):
                if r not in self.files or os.path.islink(p) or not os.path.isfile(p):self.put(r)
            elif not os.path.islink(p) or os.readlink(p)!=self.L+r:self.drop(r);self.files.pop(r,None);self.lay.link(self.L+r,p);self.told["linked"]+=1
        self.told["folders"]+=1
    def update(self,tests):
        """🔄️ Brings the copy up to date for these tests and gives the files they need. All reading and planning comes before the first thing laid, so before the lock; a file that moved between the plan and its laying has the plan made once more. No collector of cycles runs meanwhile: the record is millions of small values without any."""
        collects=gc.isenabled();gc.disable()
        try:
            need=self.bring(tests)
            if self.moved:getattr(self.lay,"close",lambda:None)();need=self.bring(tests)
            return need
        finally:collects and gc.enable()
    def bring(self,tests):
        state={}
        if os.path.isdir(self.W):
            try:
                with open(self.record,encoding="utf8") as f:state=json.loads(f.read())
            except (OSError,ValueError):pass
            if state.get("version")!=VERSION or state.get("live")!=self.L:
                state={};os.rename(self.W,f"{os.path.dirname(self.W)}/.gone-{os.path.basename(self.W)}-{time.time_ns()}")
        with contextlib.suppress(FileNotFoundError):os.unlink(self.record)
        os.makedirs(self.W,exist_ok=True);self.files=state.get("files",{});dirs=state.get("dirs",{});self.memo=state.get("memo",{});quoted=state.get("quoted",{});self.stats={};self.touched=set();self.moved=False;self.__dict__.pop("kids",None)
        deps=os.path.realpath(self.L+"node_modules");deps=[deps,look(deps) and look(deps)[1]]
        for n in (".cache",".🧬semio")+(("node_modules",) if state.get("deps")!=deps else ()):
            if os.path.lexists(os.path.join(self.W,n)):self.drop(n)
        tree=self.scan(state.get("tree",{}));sources,schema=self.sources(tree);also,named=self.named();sources|=also
        def ask(paths):
            paths=list(paths);self.stats.update(zip(paths,self.many(look,paths)))
        ask({self.source(r) for r in sources.union(self.files)}|{self.L+d for d in dirs})
        need=self.needed(tests);data,folders=self.quoted(quoted,sources,also);self.want=need|sources|data|self.declared();self.stage=collections.defaultdict(set)
        for r in self.mine:
            for d in up(r):
                self.stage[d].add((r[len(d)+1:] if d else r).split("/")[0])
        self.solid={d for r in need for d in up(r)}|{d for b in self.bare for d in [b,*up(b)]}|{d for d,h in dirs.items() if h[2] and (self.isdir(self.L+d) or d in self.stage)}
        folders|=schema|named;self.folders=self.solid|{d for r in self.want for d in up(r)}|{d for b in folders for d in [b,*up(b)]}|{d for d in dirs if self.isdir(self.L+d) or d in self.stage}
        ask({self.L+d for d in self.folders}-set(self.stats))
        places=list(self.folders.union(self.files));own_now=dict(zip(places,self.many(lambda r:look(os.path.join(self.W,r),True),places)))
        def times(s):return s and s[1:3]
        for r,(origin,src,own) in list(self.files.items()):
            now="stage" if r in self.mine else "live";s=self.st(self.source(r))
            if os.path.dirname(r) not in self.folders:self.files.pop(r)
            elif s is None or not stat.S_ISREG(s[3]):self.own(os.path.dirname(r)) and self.drop(r);self.files.pop(r);dirs.pop(os.path.dirname(r),None)
            elif now!=origin or s!=src or own_now[r]!=own:
                if self.own(os.path.dirname(r)) and os.path.isdir(os.path.dirname(os.path.join(self.W,r))):self.put(r)
                else:self.files.pop(r)
                dirs.pop(os.path.dirname(r),None) if now!=origin else None
        def linked(d):s=own_now.get(d);return s is None or not stat.S_ISDIR(s[3])
        for d in sorted(self.folders,key=lambda d:(d.count("/") if d else -1,d)):
            held=dirs.get(d);new=any(linked(os.path.join(d,n)) for n in self.below(d)) if held else True
            here=look(os.path.join(self.W,d),True) if d in self.touched or not d else own_now[d]
            if held is None or new or (d in self.solid and not held[2]) or held[:2]!=[times(self.st(self.L+d)),times(here or [0,0,0])] or self.stage.get(d) or d in state.get("stage",{}):self.folder(d)
        for r in self.want:
            if r not in self.files and self.isfile(self.source(r)):self.put(r)
        out={d:[times(self.st(self.L+d)),times(look(os.path.join(self.W,d),True) if d in self.touched or not d else own_now[d]),int(d in self.solid)] for d in self.folders}
        part=self.record+".part"
        with open(part,"w",encoding="utf8") as f:f.write(json.dumps({"version":VERSION,"live":self.L,"deps":deps,"files":self.files,"dirs":out,"stage":{d:1 for d in self.stage},"memo":self.memo,"quoted":quoted,"tree":tree},ensure_ascii=False,separators=(",",":")))
        os.replace(part,self.record);return need
    def below(self,d):
        if not hasattr(self,"kids"):
            self.kids=collections.defaultdict(set)
            for f in self.folders:
                if f:self.kids[os.path.dirname(f)].add(os.path.basename(f))
        return self.kids[d]
def missing(stage,live,tests):
    """🕵️ The test files that are no path from the root of the checkout to a file, neither in the stage nor on live; asked before anything is looked at or locked."""
    return [t for t in tests if os.path.isabs(t) or not any(os.path.isfile(os.path.join(b,t)) for b in(stage+"/tree",live))]
class Turns:
    """🚪️ Lays through the lock of the machine, taken only when something is to be laid and handed to the next in line after HOLD seconds."""
    def __init__(self,gentle):self.gentle,self.held,self.lay,self.since,self.waited=gentle,None,None,0.0,0.0
    def turn(self):
        if self.held and time.monotonic()-self.since>=HOLD:self.close()
        if not self.held:self.held=self.gentle.laying();self.lay=self.held.__enter__();self.since=time.monotonic()
        return self.lay
    def folder(self,p):self.turn().folder(p)
    def link(self,t,p):self.turn().link(t,p)
    def file(self,a,b):self.turn().file(a,b)
    def close(self):
        if self.held:self.waited+=self.lay.waited;self.held.__exit__(None,None,None);self.held=None
class Plain:
    count=0
    def folder(self,p):self.count+=1;os.makedirs(p,exist_ok=True)
    def link(self,t,p):self.count+=1;os.symlink(t,p)
    def file(self,a,b):self.count+=1;shutil.copy2(os.path.realpath(a),b)
def seen(root,live):
    """🔎️ What a program finds in a copy: every own file with its text, every link with its aim."""
    out={}
    for a,ds,fs in os.walk(root):
        for n in list(ds)+fs:
            p=os.path.join(a,n);r=os.path.relpath(p,root)
            if os.path.islink(p):out[r]=("link",os.readlink(p).replace(live,"LIVE"))
            elif os.path.isfile(p):out[r]=("file",open(p).read())
    return out
def linked():
    """🪤️ Own folders of a copy replaced by links into live, near and far above a file: an update never writes through them and makes them folders again; each single write through one is refused."""
    for aim in("a","a/b"):
        for change in("nothing","live","stage","gone"):
            with tempfile.TemporaryDirectory() as box:
                box=os.path.realpath(box);live=box+"/live";write=lambda p,x:(os.makedirs(os.path.dirname(p),exist_ok=True),open(p,"w").write(x))
                for r in("a/f.ts","a/b/g.ts","a/b/c/h.ts","a/b/c/i.ts","package.json"):write(live+"/"+r,"1")
                write(box+"/s/tree/a/b/c/h.ts","2");write(box+"/s/tree/a/b/c/new.ts","2");tests=["a/b/c/i.ts","a/b/g.ts"];Mirror(box+"/s",box+"/turn",live,Plain()).update(tests)
                os.rename(f"{box}/turn/{aim}",box+"/moved");os.symlink(f"{live}/{aim}",f"{box}/turn/{aim}")
                if change=="live":write(live+"/a/b/c/i.ts","3")
                if change=="stage":write(box+"/s/tree/a/b/c/h.ts","4")
                if change=="gone":os.unlink(live+"/a/b/g.ts");tests=tests[:1]
                def state():return {r:(x,os.lstat(live+"/"+r).st_mtime_ns,os.lstat(live+"/"+r).st_ino) for r,x in seen(live,live).items()}
                before=state();m=Mirror(box+"/s",box+"/turn",live,Plain());m.files={};m.folders=set();m.stage={}
                for act in(lambda:m.put("a/b/c/h.ts"),lambda:m.drop("a/b/c/h.ts"),lambda:m.folder("a/b/c/deep")):
                    try:act()
                    except SystemExit as e:assert "through a link" in str(e),e
                    else:raise AssertionError(("not refused",aim,change))
                    assert state()==before,("live was written to",aim,change)
                Mirror(box+"/s",box+"/turn",live,Plain()).update(tests);assert state()==before,("live was written to",aim,change)
                for r in("a/b/c/h.ts","a/b/c/new.ts","a/b/c/i.ts"):assert os.path.realpath(f"{box}/turn/{r}")==f"{box}/turn/{r}" and open(f"{box}/turn/{r}").read()==open((box+"/s/tree/" if r[-4:]!="i.ts" else live+"/")+r).read(),(aim,change,r)
    with tempfile.TemporaryDirectory() as box:
        os.makedirs(box+"/live");os.symlink(box+"/live",box+"/turn")
        try:Mirror(box+"/s",box+"/turn",box+"/live",Plain())
        except SystemExit:pass
        else:raise AssertionError("a copy that is a link must be refused")
    print("passes: links into live in 8 cases, each write through one refused, live untouched")
def schemas():
    """🧬️ Schema folders beside and above a needed file are real folders with live's or the stage's text, one far from every needed file stays behind its link."""
    with tempfile.TemporaryDirectory() as box:
        box=os.path.realpath(box);live=box+"/live";write=lambda p,x:(os.makedirs(os.path.dirname(p),exist_ok=True),open(p,"w").write(x))
        for r in("a/b/t.ts","a/b/🧬️schema/near.json","a/🧬️schema/deep/above.json","🧬️schema/top.json","far/x.ts","far/🧬️schema/far.json","code/c.ts","package.json"):write(live+"/"+r,"1")
        write(live+"/a/🧬️schema/s.ts",'import "../../code/c.ts"');write(box+"/s/tree/a/🧬️schema/deep/above.json","2");Mirror(box+"/s",box+"/turn",live,Plain()).update(["a/b/t.ts"]);real=lambda r:os.path.realpath(f"{box}/turn/{r}")==f"{box}/turn/{r}"
        assert [real(r) for r in("a/b/🧬️schema/near.json","a/🧬️schema/deep/above.json","🧬️schema/top.json","code/c.ts","far/🧬️schema/far.json")]==[True,True,True,True,False];assert open(box+"/turn/a/🧬️schema/deep/above.json").read()=="2"
        for r in("data/here/other.txt","data/deep/x/other.txt","a/🧬️schema/dist/made.json"):write(live+"/"+r,"1")
        write(live+"/a/b/t.ts",'const p="../../data/here/absent.json",q=`../../data/deep/x/y/none.json`');os.makedirs(live+"/a/🧬️schema/empty")
        Mirror(box+"/s",box+"/turn",live,Plain()).update(["a/b/t.ts"]);assert [real(r) for r in("data/here","data/deep/x","a/🧬️schema/dist/made.json","a/🧬️schema/empty","far")]==[True,True,True,True,False] and real("data/here/other.txt")
        import subprocess;look=lambda:subprocess.run([sys.executable,"-I",HERE+"/authorizer-sees-links.py",box+"/turn"],capture_output=True,text=True).returncode
        assert look()==0;shutil.rmtree(box+"/turn/data/here");os.symlink(live+"/data/here",box+"/turn/data/here");assert look()==1
        for r,x in(("t/🧪️tests/x.ts",'import list from "./list.json";for(const o of list)await import(join(root,o,"run.ts"));read("own/whole/path.ts")'),("t/🧪️tests/list.json",'["own/one","own/two","own/none"]'),("own/one/run.ts",'import "../../code/deep/used.ts"'),("own/one/other.ts","1"),("own/two/run.ts","1"),("own/whole/path.ts","1"),("code/deep/used.ts","1"),("own/three/run.ts","1"),("t/plain.ts",'join(root,"own/three","run.ts")')):write(live+"/"+r,x)
        Mirror(box+"/s",box+"/turn",live,Plain()).update(["t/🧪️tests/x.ts","t/plain.ts"]);assert [real(r) for r in("own/one/run.ts","own/two/run.ts","own/whole/path.ts","code/deep/used.ts","own/three/run.ts")]==[True,True,True,True,False]
    print("passes: schema folders beside and above, the folders of quoted .json paths and what a test puts together are real")
def lasting():
    """🗂️ Sources nobody names are own files, the data beside them links; what live gains, changes and loses arrives; a second update lays nothing; what a caller names is real."""
    with tempfile.TemporaryDirectory() as box:
        box=os.path.realpath(box);live=box+"/live";write=lambda p,x:(os.makedirs(os.path.dirname(p),exist_ok=True),open(p,"w").write(x))
        S="✏️s/p";F="🧰️framework/m"
        for r,x in((S+"/far/a.ts",'import w from "../d/quoted.json"'),(S+"/far/data.txt","1"),(S+"/far/tsconfig.base.json","{}"),(S+"/far/📋️project.json","{}"),(S+"/d/quoted.json","{}"),(S+"/d/other.txt","1"),(F+"/🧬️schema/deep/s.json","{}"),(F+"/src/b.mjs","1"),(F+"/index.ts","1"),(F+"/dist/built.js","1"),(F+"/node_modules/x/i.js","1"),("🌎️hub/only/data.bin","1"),("other/n.ts","1"),("other/named/x/data.bin","1"),("other/named/dist/made.js","1"),("other/single.bin","1"),("t/t.ts","1"),("package.json","{}")):write(live+"/"+r,x)
        os.symlink(live+"/other",live+"/✏️s/linked")
        def run(**more):
            m=Mirror(box+"/s",box+"/turn",live,Plain(),**more);m.update(["t/t.ts"]);return m
        real=lambda r:os.path.realpath(f"{box}/turn/{r}")==f"{box}/turn/{r}";text=lambda r:open(f"{box}/turn/{r}").read()
        os.makedirs(box+"/s/tree");run()
        assert all(real(r) for r in(S+"/far/a.ts",S+"/far/tsconfig.base.json",S+"/far/📋️project.json",S+"/d/quoted.json",F+"/🧬️schema/deep/s.json",F+"/src/b.mjs")),"own files"
        assert not any(real(r) for r in(S+"/far/data.txt",S+"/d/other.txt",F+"/dist/built.js",F+"/node_modules/x/i.js","🌎️hub/only/data.bin","✏️s/linked/n.ts","other/n.ts","other/named/x/data.bin","other/single.bin")),"links"
        again=run();assert not again.told["laid"] and not again.told["linked"] and not again.told["taken"] and not again.told["folders"],dict(again.told)
        write(live+"/"+S+"/far/new.ts","n");write(live+"/"+S+"/fresh/deeper/c.tsx","c");write(live+"/"+F+"/src/b.mjs","changed");os.unlink(live+"/"+S+"/far/tsconfig.base.json");write(live+"/🌎️hub/only/late.js","l");run()
        assert [real(r) and text(r) for r in(S+"/far/new.ts",S+"/fresh/deeper/c.tsx",F+"/src/b.mjs","🌎️hub/only/late.js")]==["n","c","changed","l"] and not os.path.lexists(box+"/turn/"+S+"/far/tsconfig.base.json") and not real("🌎️hub/only/data.bin")
        assert not run().told["laid"]
        m=run(also={"other/named","other/single.bin"});assert real("other/named/x/data.bin") and real("other/single.bin") and not real("other/named/dist/made.js") and not m.told["taken"]
        assert not run(also={"other/named","other/single.bin"}).told["laid"]
        run(also={S+"/d"});assert real(S+"/d/other.txt")
        Mirror(box+"/s",box+"/turn",live,Plain()).update(["t/t.ts",S+"/far/a.ts"]);assert real(S+"/far/data.txt"),"a folder a test needs is whole"
        import subprocess;check=lambda:subprocess.run([sys.executable,"-I",HERE+"/authorizer-sees-links.py",box+"/turn"],capture_output=True,text=True).returncode
        G=F+"/native/msvc/packages/go";write(live+"/"+AUTHORIZER,json.dumps({"$defs":{"RuntimeDataCompanions":{"const":[{"owner":F+"/src/b.mjs","paths":[G+"/main.go"]}]}}}));write(live+"/"+ROSTER,json.dumps({"workspaceLibraryPath":F,"graphAuthority":"graph/a.toml","graphSelf":["graph/self.rs"],"graphAdditional":[]}))
        for r in(G+"/main.go",G+"/other.go",F+"/graph/a.toml",F+"/graph/self.rs"):write(live+"/"+r,"1")
        run();assert all(real(r) for r in(G+"/main.go",F+"/graph/a.toml",F+"/graph/self.rs")) and not real(G+"/other.go") and check()==0
        os.unlink(f"{box}/turn/{G}/main.go");os.symlink(f"{live}/{G}/main.go",f"{box}/turn/{G}/main.go");assert check()==1
    print("passes: unnamed sources real, data beside them links, changes of live arrive, a second update lays nothing, named and declared extras real")
def turns():
    """🚪️ The lock is taken only when something is laid, and let go and taken again after HOLD seconds."""
    said=[]
    class Lock:
        @contextlib.contextmanager
        def laying(self):
            said.append("in");lay=Plain();lay.waited=1.0;yield lay;said.append("out")
    t=Turns(Lock());t.close();assert not said
    with tempfile.TemporaryDirectory() as box:
        t.link("nowhere",box+"/a");t.link("nowhere",box+"/b");assert said==["in"];t.since-=HOLD;t.link("nowhere",box+"/c")
        t.close();t.close();assert said==["in","out","in","out"] and t.waited==2.0 and len(os.listdir(box))==3
    print("passes: the lock is taken only to lay and handed on after a while")
def planned():
    """🗺️ The plan is made before the lock is taken and made again only when a file moved meanwhile; a path that is none is refused before both."""
    said=[]
    with tempfile.TemporaryDirectory() as box:
        box=os.path.realpath(box);live=box+"/live";write=lambda p,x:(os.makedirs(os.path.dirname(p),exist_ok=True),open(p,"w").write(x))
        for r,x in(("t/t.ts",'import "./a.ts"'),("t/a.ts","1"),("b/b.ts","1"),("package.json","{}")):write(live+"/"+r,x)
        os.makedirs(box+"/s/tree");meanwhile=[]
        class Lock:
            @contextlib.contextmanager
            def laying(self):
                said.append("lock");lay=Plain();lay.waited=0.0
                while meanwhile:write(live+"/t/a.ts",meanwhile.pop())
                yield lay
        class Watched(Mirror):
            def needed(self,tests):said.append("plan");return super().needed(tests)
        def run():
            said.clear()
            with contextlib.closing(Turns(Lock())) as lay:Watched(box+"/s",box+"/turn",live,lay).update(["t/t.ts"])
            return said
        assert run()==["plan","lock"];assert run()==["plan"],"nothing to lay, no lock"
        write(live+"/t/a.ts","2");meanwhile.append('import "../b/b.ts"');assert run()==["plan","lock","plan","lock"],said
        assert os.path.realpath(box+"/turn/b/b.ts")==box+"/turn/b/b.ts" and open(box+"/turn/t/a.ts").read()=='import "../b/b.ts"'
        assert missing(box+"/s",live,["t/t.ts","/t/t.ts","t/none.ts","t"])==["/t/t.ts","t/none.ts","t"]
        for act in(lambda:list(up("/a/b")),lambda:Mirror(box+"/s",box+"/turn",live,Plain()).update(["/t/t.ts"])):
            try:act()
            except SystemExit as e:assert "not a path from the root" in str(e),e
            else:raise AssertionError("an absolute path must be refused")
    print("passes: planned before the lock, again only when a file moved, absolute and missing paths refused")
def test(rounds=60):
    for seed in range(rounds):
        rnd=random.Random(seed)
        with tempfile.TemporaryDirectory() as box:
            box=os.path.realpath(box);live=box+"/live";names=[f"{d}/f{i}.ts" for d in("a","a/b","✏️s/c","✏️s/c/d/e","t") for i in range(4)]
            def write(root,rel,text):os.makedirs(os.path.dirname(f"{root}/{rel}") or root,exist_ok=True);open(f"{root}/{rel}","w").write(text)
            def body():return "\n".join(f'import "{os.path.relpath(rnd.choice(names),rnd.choice(["a","✏️s/c","t","a/b"]))}"' if rnd.random()<.8 else 'x' for _ in range(rnd.randint(0,3)))+f"\n{rnd.random()}"
            for n in names:write(live,n,body())
            for n in ROOT:write(live,n,"{}")
            for g in GIVEN:write(live,g+"/x","1")
            write(live,"far/y.txt","1");stages=[]
            for k in range(3):
                for n in rnd.sample(names,3)+[f"a/new{k}.ts",f"n{k}/z.ts"]:write(f"{box}/s{k}/tree",n,body())
                stages.append(f"{box}/s{k}")
            for step in range(6):
                for _ in range(rnd.randint(0,3)):
                    n=rnd.choice(names);kind=rnd.random()
                    if kind<.5:write(live,n,body())
                    elif kind<.65 and os.path.exists(f"{live}/{n}"):os.unlink(f"{live}/{n}")
                    elif kind<.8:write(live,f"{os.path.dirname(n)}/extra{rnd.randint(0,3)}.txt",str(rnd.random()))
                    else:write(live,f"✏️s/c/more{rnd.randint(0,2)}/q.ts",body())
                if os.path.isdir(box+"/turn"):
                    own=[r for r,(k,_) in seen(box+"/turn",live).items() if k=="file" and r.split("/")[0] not in GIVEN]
                    for r in rnd.sample(own,min(2,len(own))):
                        if rnd.random()<.6:open(f"{box}/turn/{r}","a").write("dirty")
                        else:os.unlink(f"{box}/turn/{r}")
                    if rnd.random()<.5:write(box+"/turn","a/stray/deep.txt","s")
                    if rnd.random()<.15:os.unlink(box+"/turn.state.json")
                    d=rnd.choice(["a","a/b","✏️s/c","✏️s/c/d","t"])
                    if rnd.random()<.4 and os.path.isdir(f"{box}/turn/{d}") and os.path.realpath(f"{box}/turn/{d}")==f"{box}/turn/{d}" and os.path.isdir(f"{live}/{d}"):os.rename(f"{box}/turn/{d}",f"{box}/swapped-{seed}-{step}");os.symlink(f"{live}/{d}",f"{box}/turn/{d}")
                stage=rnd.choice(stages);tests=[t for t in rnd.sample(names,2) if os.path.exists(f"{live}/{t}")]
                held=seen(live,live);m=Mirror(stage,box+"/turn",live,Plain());need=m.update(tests);assert seen(live,live)==held,(seed,step,"live was written to");f=Mirror(stage,f"{box}/fresh{step}",live,Plain());f.update(tests);a,b=seen(box+"/turn",live),seen(f"{box}/fresh{step}",live)
                for r in need:assert a.get(r)==b.get(r) and a[r][0]=="file",(seed,step,r,a.get(r),b.get(r))
                for r,(k,v) in a.items():
                    if r.split("/")[0] in GIVEN:continue
                    if k=="file":assert v==open(m.source(r)).read(),(seed,step,"stale",r)
                    else:assert v=="LIVE/"+r and r not in m.mine and os.path.exists(f"{live}/{r}") and not (r.startswith("✏️s/") and r.endswith(".ts")),(seed,step,"link",r,v)
                for r in b:assert r in a or any(d in a and a[d][0]=="link" for d in up(r)) or (b[r][0]=="link" and os.path.isdir(f"{box}/turn/{r}") and set(os.listdir(f"{box}/turn/{r}"))==set(os.listdir(f"{live}/{r}"))|m.stage.get(r,set())),(seed,step,"missing",r)
                again=Mirror(stage,box+"/turn",live,Plain());again.update(tests);assert again.told["laid"]==0 and again.told["taken"]==0,(seed,step,dict(again.told))
    print(f"passes: {rounds} rounds of 6 updates, each like a fresh copy, a second update lays nothing")
if __name__=="__main__":
    if sys.argv[1:2]==["--test"]:sys.dont_write_bytecode=True;linked();schemas();lasting();turns();planned();test(int((sys.argv[2:] or ["60"])[0]));sys.exit()
    if len(sys.argv)<3:sys.exit(__doc__)
    home=os.path.realpath(os.path.expanduser("~/.local/share/semio/bounded-mirrors"))
    if os.path.dirname(os.path.realpath(sys.argv[2]))!=home or not re.fullmatch(r"turn-\d",os.path.basename(sys.argv[2])):sys.exit("the copy must be turn-<number> below bounded-mirrors")
    lost=missing(sys.argv[1],os.path.expanduser("~/Documents/semio"),sys.argv[3:])
    if lost:sys.exit("no such test file, neither in the stage nor on live (paths begin at the root of the checkout): "+", ".join(lost[:4])+(f" and {len(lost)-4} more" if len(lost)>4 else ""))
    lay=Turns(beside("gentle-copy"))
    with contextlib.closing(lay):
        m=Mirror(sys.argv[1],sys.argv[2],os.path.expanduser("~/Documents/semio"),lay);need=m.update(sys.argv[3:]);lay.close();print(f"copy: {len(need)} files needed, {len(m.files)} own files stand, {m.told['laid']} laid now, {m.told['taken']} taken out, {m.told['folders']} of {len(m.folders)} folders gone through, waited {lay.waited:.0f} s")
