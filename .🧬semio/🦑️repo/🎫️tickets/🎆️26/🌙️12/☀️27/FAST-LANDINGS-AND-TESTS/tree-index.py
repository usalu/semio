"""🗂️ Index of who names whom in the tree, so a landing finds users without reading the tree. It learns of changes from the sync's journals; a full walk is the first build and a rare check. Anything it cannot vouch for is raised as `Unusable`, and the caller searches the old way. Usage from the checkout root: python3 -I tree-index.py --full | --refresh | --status | --test. Environment: SEMIO_TREE_INDEX (database), SEMIO_STORE (sync store)."""
import contextlib,glob,hashlib,json,os,re,signal,sqlite3,stat,subprocess,sys,tempfile,time

USE_KINDS=(".ts",".tsx",".mjs",".mts",".rs",".toml",".json")
NAME_KINDS=(".ts",".tsx",".cts",".mts")
CODE=(".ts",".tsx",".mjs",".mts",".cts")
ROOTS=("✏️s","🌎️hub","🎓️teaching","♻️mit-bestand","🏢️semio-tech","🧰️framework")
MAX_WALK_AGE,MAX_ATTEST_AGE=72*3600,600
NAME=r"[A-Za-z_$][\w$]*"
LITERAL=re.compile(r'["\'`](\.{1,2}/[^"\'`\n]+)["\'`]')
SPECIFIER=re.compile(r'''(?:\bfrom|\bimport|\brequire)\s*\(?\s*["'](\.{1,2}/[^"'\n]+)["']''')
NAMED=re.compile(r"(?:import|export)\s+(?:type\s+)?(?:[\w$]+\s*,\s*)?\{([^}]*)\}\s*from\s*[\"'](\.[^\"']+)[\"']")
STAR=re.compile(r"export\s+\*\s+from\s+[\"'](\.[^\"']+)[\"']")
ESC=re.compile(r"\\u\{([0-9a-fA-F]{1,6})\}|\\u([0-9a-fA-F]{4})")
SCHEMA="""
CREATE TABLE IF NOT EXISTS meta(key TEXT PRIMARY KEY,value TEXT);
CREATE TABLE IF NOT EXISTS file(id INTEGER PRIMARY KEY,path TEXT UNIQUE,size INTEGER,mtime INTEGER,ctime INTEGER,bits INTEGER);
CREATE TABLE IF NOT EXISTS ref(target TEXT,file INTEGER,seq INTEGER,imp INTEGER);
CREATE TABLE IF NOT EXISTS imp(name TEXT,base TEXT,file INTEGER,seq INTEGER);
CREATE TABLE IF NOT EXISTS star(base TEXT,file INTEGER);
CREATE TABLE IF NOT EXISTS exp(file INTEGER,name TEXT);
CREATE INDEX IF NOT EXISTS ref_t ON ref(target);CREATE INDEX IF NOT EXISTS ref_f ON ref(file);
CREATE INDEX IF NOT EXISTS imp_n ON imp(name,base);CREATE INDEX IF NOT EXISTS imp_f ON imp(file);
CREATE INDEX IF NOT EXISTS star_b ON star(base);CREATE INDEX IF NOT EXISTS star_f ON star(file);
CREATE INDEX IF NOT EXISTS exp_f ON exp(file);
"""

class Unusable(Exception):
    """🚧️ The index cannot vouch for a complete answer."""

def plain(spec):
    """🔤️ An import path as JavaScript reads it: `\\u{1fa86}` and `\\uFE0F` are the characters they name."""
    try:return ESC.sub(lambda k:chr(int(k[1] or k[2],16)),spec).encode("utf-16","surrogatepass").decode("utf-16")
    except (ValueError,OverflowError):return spec

def join(importer,spec):
    """🧭️ The tree path a relative literal of a file points at."""
    return os.path.normpath(os.path.join(os.path.dirname(importer),spec)).replace(os.sep,"/")

def forms(base):
    """🪢️ The files an import without extension may mean."""
    return {base,base+".ts",base+".tsx",base+"/index.ts",re.sub(r"\.js$",".ts",base)}

def bases(target):
    """🔙️ The inverse of `forms`: what an import of this file may have been resolved to."""
    found={target}
    for end,new in ((".ts",""),(".tsx",""),("/index.ts",""),(".ts",".js")):
        if target.endswith(end):found.add(target[:-len(end)]+new)
    return found

def kinds(path):
    """🏷️ Which searches can hit a path: 1 users of deleted files, 2 users of names."""
    parts=path.split("/");use=path.endswith(USE_KINDS) and not path.startswith(".🧬semio/")
    names=path.endswith(NAME_KINDS) and parts[0] in ROOTS and not any(p.startswith(".") or p in("node_modules","🗑️generated") for p in parts)
    return (1 if use else 0)|(2 if names else 0)

def exported(text):
    """📤️ The names a TypeScript text exports."""
    names=set(re.findall(rf"^\s*export\s+(?:declare\s+)?(?:default\s+)?(?:abstract\s+)?(?:async\s+)?(?:function\*?|const|let|var|class|type|interface|enum|namespace)\s+({NAME})",text,re.M))
    for block in re.findall(r"^\s*export\s+(?:type\s+)?\{([^}]*)\}",text,re.M):names|={part.split(" as ")[-1].replace("type ","").strip() for part in block.split(",") if part.strip()}
    for line in re.findall(r"^\s*export\s+(?:const|let|var)\s+(.*)$",text,re.M):names|=set(re.findall(rf"(?:^|,)\s*({NAME})\s*(?::[^=,]+)?=(?!=|>)",line))
    return names

def parse(path,text,bits):
    """🔬️ The rows one file contributes: literal targets, named imports, star re-exports, exports."""
    refs,imports,stars=[],[],[]
    if bits&1:
        specifiers=set(SPECIFIER.findall(text)) if path.endswith(CODE) else set()
        for seq,spec in enumerate(LITERAL.findall(text)):
            imp=spec in specifiers;read=plain(spec);read=read.split("?")[0] if imp else read
            refs+=[(target,seq,int(imp)) for target in {join(path,spec),join(path,read)}]
    if bits&2:
        for seq,(names,spec) in enumerate(NAMED.findall(text)):
            base=join(path,plain(spec).split("?")[0])
            imports+=[(name,base,seq) for name in {n.split(" as ")[0].replace("type ","").strip() for n in names.split(",")} if name]
        stars=[join(path,plain(spec).split("?")[0]) for spec in STAR.findall(text)]
    return refs,imports,stars,sorted(exported(text)) if bits&2 else []

def read_text(path):
    """📖️ A file as the old searches read it; a binary file gives none."""
    with open(path,"rb") as handle:data=handle.read()
    return None if b"\0" in data[:8000] else data.decode("utf8","replace").replace("\r\n","\n").replace("\r","\n")

def load(path,default=None):
    """📥️ A JSON file, or the default when it cannot be read."""
    try:
        with open(path,encoding="utf8") as handle:return json.load(handle)
    except (OSError,ValueError):return default

class Journal:
    """📓️ The sync's journals: which paths changed since a remembered place per origin."""
    def __init__(self,root):
        self.store=os.environ.get("SEMIO_STORE") or "/Users/Shared/semio-store/v1"
        self.cache=os.path.join(root,".cache","f")

    def applied(self):
        """✅️ How far this machine has put each origin's journal into its tree."""
        origin=(load(os.path.join(self.cache,"replica-status.json")) or {}).get("origin")
        attest=origin and load(os.path.join(self.store,"origins",origin,"attest.json"))
        if not attest:raise Unusable("the sync gives no account of what it applied")
        if time.time()-attest.get("wallMs",0)/1000>MAX_ATTEST_AGE:raise Unusable("the sync has not reported for more than ten minutes")
        if (attest.get("eventSource") or {}).get("state")!="live":raise Unusable("the sync's file watcher is not live")
        return {o:[c["segment"],c["bytes"]] for o,c in attest["cursors"].items()}

    def since(self,cursors):
        """⏭️ The paths journalled after the cursors, and the cursors to remember: never past what was applied."""
        applied=self.applied();paths=set();new={}
        for folder in glob.glob(os.path.join(glob.escape(self.store),"origins","*","segments")):
            origin=os.path.basename(os.path.dirname(folder));files={int(f[:-6]):os.path.join(folder,f) for f in os.listdir(folder) if re.fullmatch(r"\d+\.jsonl",f)}
            if not files:continue
            segment,offset=cursors.get(origin,[0,0])
            if min(files)>max(segment,1) or (segment in files and os.path.getsize(files[segment])<offset):raise Unusable(f"the journal of {origin} no longer reaches back to the last refresh")
            end=[segment,offset]
            for number in sorted(n for n in files if n>=segment):
                with open(files[number],"rb") as handle:
                    handle.seek(offset if number==segment else 0);data=handle.read();data=data[:data.rfind(b"\n")+1]
                    end=[number,handle.tell() if not data else (offset if number==segment else 0)+len(data)]
                for line in data.splitlines():
                    try:paths.add(json.loads(line)["path"])
                    except (ValueError,KeyError):raise Unusable(f"a journal line of {origin} cannot be read")
            new[origin]=min(end,applied.get(origin,[segment,offset]))
        return paths,new

    def unshared(self):
        """🕳️ Paths the journals may be silent about: held back, refused, or just landed."""
        paths=set((load(os.path.join(self.cache,"not-live.json")) or {}).get("open") or {})
        paths|={r["path"] for r in (load(os.path.join(self.cache,"refused-paths.json")) or {}).get("recent",[]) if r.get("reason")!="ignored"}
        paths|={p for p,v in (load(os.path.join(self.cache,"landed-recent.json")) or {}).items() if isinstance(v,dict) and time.time()-v.get("at",0)<3600}
        return paths

class Index:
    """🗃️ The database and its upkeep for the tree in the current folder."""
    def __init__(self):
        self.root=os.getcwd();self.path=os.environ.get("SEMIO_TREE_INDEX") or os.path.expanduser("~/.local/share/semio/tree-index.sqlite")
        os.makedirs(os.path.dirname(self.path),exist_ok=True)
        self.db=sqlite3.connect(self.path,timeout=30,isolation_level=None);self.db.execute("PRAGMA journal_mode=WAL");self.db.execute("PRAGMA synchronous=NORMAL")
        self.db.executescript(SCHEMA);self.journal=Journal(self.root);self.changed=0

    def get(self,key):
        """🔑️ A remembered value."""
        row=self.db.execute("SELECT value FROM meta WHERE key=?",(key,)).fetchone();return json.loads(row[0]) if row else None

    def put(self,key,value):
        """💾️ Remembers a value."""
        self.db.execute("INSERT OR REPLACE INTO meta VALUES(?,?)",(key,json.dumps(value)))

    @contextlib.contextmanager
    def write(self):
        """🔒️ One write transaction: a row is always set from the state on disk while no other writer acts."""
        self.db.execute("BEGIN IMMEDIATE")
        try:yield
        except BaseException:self.db.execute("ROLLBACK");raise
        self.db.execute("COMMIT")

    def git(self,*arguments,stdin=None):
        """🌿️ Read-only git in the tree; a folder that is no repository answers nothing."""
        run=subprocess.run(["git","-c","core.fsmonitor=false","-c","core.quotepath=off",*arguments],input=stdin,capture_output=True,env={**os.environ,"GIT_OPTIONAL_LOCKS":"0"})
        if run.returncode==128 and not os.path.exists(".git"):return []
        if run.returncode>1:raise Unusable("git failed: "+run.stderr.decode("utf8","replace")[:200])
        return [p for p in run.stdout.decode("utf8","surrogateescape").split("\0") if p]

    def admitted(self,paths):
        """🛂️ Kinds of paths new to the index, after the ignore rules each search follows."""
        found={p:kinds(p) for p in paths if kinds(p)}
        if not found:return found
        stdin="\0".join(found).encode("utf8","surrogateescape")
        for bit,extra in ((1,()),(2,("--no-index",))):
            for p in self.git("check-ignore","-z","--stdin",*extra,stdin=stdin):
                if p in found:found[p]&=~bit
        return found

    def forget(self,key):
        """🧹️ Drops the rows a file contributed."""
        for table in ("ref","imp","star","exp"):self.db.execute(f"DELETE FROM {table} WHERE file=?",(key,))

    def update(self,path,bits=None):
        """♻️ Brings one path up to date; reads it only if size or a time changed."""
        row=self.db.execute("SELECT id,size,mtime,ctime,bits FROM file WHERE path=?",(path,)).fetchone()
        bits=row[4] if row and bits is None else bits
        try:
            info=os.lstat(path)
            if not stat.S_ISREG(info.st_mode) or not bits:raise FileNotFoundError
            key=(info.st_size,info.st_mtime_ns,info.st_ctime_ns)
            if row and row[1:4]==key and row[4]==bits:return
            text=read_text(path)
        except (FileNotFoundError,NotADirectoryError):
            if row:self.forget(row[0]);self.db.execute("DELETE FROM file WHERE id=?",(row[0],));self.changed+=1
            return
        except OSError as error:raise Unusable(f"cannot read {path[-80:]}: {error.strerror}")
        if row:
            number=row[0];self.forget(number);self.db.execute("UPDATE file SET size=?,mtime=?,ctime=?,bits=? WHERE id=?",(*key,bits,number))
        else:number=self.db.execute("INSERT INTO file(path,size,mtime,ctime,bits) VALUES(?,?,?,?,?)",(path,*key,bits)).lastrowid
        refs,imports,stars,names=parse(path,text or "",bits);self.changed+=1
        self.db.executemany("INSERT INTO ref VALUES(?,?,?,?)",((t,number,s,i) for t,s,i in refs))
        self.db.executemany("INSERT INTO imp VALUES(?,?,?,?)",((n,b,number,s) for n,b,s in imports))
        self.db.executemany("INSERT INTO star VALUES(?,?)",((b,number) for b in stars))
        self.db.executemany("INSERT INTO exp VALUES(?,?)",((number,n) for n in names))

    def apply(self,items,deadline=None,say=None):
        """📦️ Updates many paths in small committed batches, so an interrupted run goes on where it stopped."""
        done,shown=0,time.time()
        while done<len(items):
            if deadline and time.time()>deadline:raise Unusable(f"refresh over its time limit with {len(items)-done} paths left")
            with self.write():
                start=time.time()
                for path,bits in items[done:done+500]:
                    self.update(path,bits);done+=1
                    if time.time()-start>2:break
            if say and (time.time()-shown>10 or done==len(items)):shown=time.time();say(f"{done}/{len(items)} paths, {self.changed} read or dropped")

    def refresh(self,budget=60,oldest=MAX_WALK_AGE):
        """🔄️ Takes in what the journals name; raises `Unusable` if the answer would not be complete."""
        deadline=time.time()+budget if budget else None;walk=self.get("walk")
        if not walk:raise Unusable("never built: run tree-index.py --full")
        if self.get("root")!=self.root:raise Unusable("built for another tree")
        if oldest and time.time()-walk>oldest:raise Unusable("the last full walk is too old: run tree-index.py --full")
        paths,cursors=self.journal.since(self.get("cursors"))
        paths={p for p in paths|self.journal.unshared() if kinds(p)}
        known={p for p in paths if self.db.execute("SELECT 1 FROM file WHERE path=?",(p,)).fetchone()}
        new=self.admitted([p for p in paths-known if os.path.lexists(p)])
        self.apply([(p,None) for p in sorted(known)]+sorted(new.items()),deadline)
        with self.write():self.put("cursors",cursors)
        return len(paths)

    def walk(self):
        """🚶️ The files both searches can hit, listed from the tree itself."""
        run=subprocess.run(["rg","--files","-0","--no-messages","-j4","--hidden","--no-ignore-dot","--type-add",f"idx:*.{{{','.join(k[1:] for k in sorted(set(USE_KINDS+NAME_KINDS)))}}}","-tidx","-g","!.git","-g","!/.🧬semio","."],capture_output=True)
        if run.returncode>1 or run.stderr:raise Unusable("the walk was incomplete: "+run.stderr.decode("utf8","replace")[:200])
        listed={}
        for raw in run.stdout.split(b"\0"):
            if not raw:continue
            try:path=raw.decode("utf8")
            except UnicodeDecodeError:raise Unusable("a file name is not UTF-8")
            path=path[2:] if path.startswith("./") else path
            if kinds(path):listed[path]=kinds(path)
        for path in self.git("ls-files","-z","-ci","--exclude-standard"):
            if kinds(path)&1:listed[path]=listed.get(path,0)|1
        return listed

    def full(self,say=print):
        """🏗️ First build and rare check: walks the tree and counts what the journals had not told."""
        missed=None
        if self.get("walk") and self.get("root")==self.root:
            try:self.refresh(budget=None,oldest=None);missed=0
            except Unusable as error:say(f"journal refresh not possible: {error}")
        cursors=self.journal.applied();started=time.time();say("listing the tree");listed=self.walk();say(f"{len(listed)} files listed in {time.time()-started:.0f} s")
        gone=[p for (p,) in self.db.execute("SELECT path FROM file") if p not in listed]
        self.changed=0;self.apply(sorted(listed.items())+[(p,None) for p in gone],say=say)
        with self.write():self.put("walk",started);self.put("root",self.root);self.put("cursors",cursors)
        if missed is not None:say(f"the journals had not told of {self.changed} files (includes changes made during this run)")

    def rows(self,query,values):
        """🔍️ Query results for a list of values of any length."""
        values=sorted(values)
        for start in range(0,len(values),500):
            part=values[start:start+500];yield from self.db.execute(query.format(",".join("?"*len(part))),part)

    def verified(self,question):
        """🔁️ Asks, checks the files in the answer against the disk, and asks again if one had moved on."""
        for _ in range(3):
            found=question();before=self.changed
            with self.write():
                for path in sorted({row[0] for row in found}):self.update(path)
            if self.changed==before:return found
        raise Unusable("files keep changing under the search")

    def users_of_deleted(self,deleted,after):
        """🪓️ (file, target) for every literal outside the deleted files that leads to one; `after` maps the stage's paths to their new text."""
        deleted=set(deleted);wanted={}
        for d in deleted:
            for b in bases(d):wanted.setdefault(b,set()).add(d)
        def lives(path):
            return path not in deleted and (path in after or os.path.isfile(path))
        def hit(target,imp):
            if target in deleted:return target
            if not imp or any(lives(f) for f in forms(target)):return None
            return next(iter(sorted(forms(target)&deleted)),None)
        def indexed():
            return self.verified(lambda:list(self.rows("SELECT path,seq,target,imp FROM ref JOIN file ON file.id=ref.file WHERE target IN ({})",wanted)))
        found=[(p,s,t,i) for p,s,t,i in indexed() if p not in after]
        for path,text in after.items():
            if text is not None and kinds(path)&1:found+=[(path,s,t,i) for t,s,i in parse(path,text,1)[0]]
        hits={}
        for path,seq,target,imp in found:
            if path in deleted or path.startswith(".🧬semio/"):continue
            to=hit(target,imp)
            if to:hits[path,seq]=to
        return [(path,to) for (path,_),to in sorted(hits.items())]

    def stars(self,targets,after):
        """⭐️ Files that pass on everything of one of the targets through `export * from`."""
        near=set().union(*(bases(t) for t in targets))
        found=self.verified(lambda:list(self.rows("SELECT path,base FROM star JOIN file ON file.id=star.file WHERE base IN ({})",near)))
        found=[(p,b) for p,b in found if p not in after]
        for path,text in after.items():
            if text is not None and kinds(path)&2:found+=[(path,b) for b in parse(path,text,2)[2]]
        return {path for path,base in found if forms(base)&targets}

    def importers(self,names,targets,after):
        """📨️ (file, names) for each import statement that takes one of the names from one of the targets."""
        near=set().union(*(bases(t) for t in targets))
        found=self.verified(lambda:list(self.rows("SELECT path,name,base,seq FROM imp JOIN file ON file.id=imp.file WHERE name IN ({})",names)))
        found=[row for row in found if row[0] not in after]
        for path,text in after.items():
            if text is not None and kinds(path)&2:found+=[(path,n,b,s) for n,b,s in parse(path,text,2)[1]]
        hits={}
        for path,name,base,seq in found:
            if name in names and base in near and forms(base)&targets:hits.setdefault((path,seq),set()).add(name)
        return [(path,sorted(taken)) for (path,_),taken in sorted(hits.items())]

def ready(budget=60):
    """🚦️ A refreshed index, or `None` after saying why the old search has to run."""
    try:
        index=Index();started=time.time();count=index.refresh(budget)
        print(f"tree index: {count} journalled paths checked in {time.time()-started:.1f} s, last full walk {(time.time()-index.get('walk'))/3600:.1f} h ago",file=sys.stderr);return index
    except (Unusable,sqlite3.Error,OSError,KeyError,ValueError) as error:print(f"tree index not usable ({error}); searching the old way",file=sys.stderr);return None

def nice():
    """🐢️ Lowest priority where the system has one, and a clean stop on request."""
    if hasattr(os,"nice"):os.nice(19)
    signal.signal(signal.SIGTERM,lambda *_:sys.exit(143))

def main():
    """🚀️ Command line."""
    command=sys.argv[1] if len(sys.argv)>1 else ""
    if command=="--test":return test()
    if command not in("--full","--refresh","--status"):print(__doc__);return 2
    try:
        index=Index()
        if command=="--full":nice();index.full(lambda line:print(time.strftime("%T"),line,flush=True))
        elif command=="--refresh":started=time.time();count=index.refresh(None);print(f"{count} journalled paths, {index.changed} read or dropped, {time.time()-started:.1f} s")
    except Unusable as error:print("incomplete:",error);return 1
    except KeyboardInterrupt:print("interrupted; run again to go on");return 130
    walk=index.get("walk");size=sum(os.path.getsize(index.path+e) for e in("","-wal") if os.path.exists(index.path+e))
    print(f"{index.db.execute('SELECT count(*) FROM file').fetchone()[0]} files, {size/1e6:.1f} MB, "+(f"last full walk {(time.time()-walk)/3600:.1f} h ago" if walk else "never completed"))
    return 0

def test():
    """🧪️ A small made-up tree and sync store in a temporary folder."""
    here=os.path.dirname(os.path.abspath(__file__));before=os.getcwd();failed=[]
    def check(label,got,expected):
        print("ok  " if got==expected else "FAIL",label,"" if got==expected else f"{got!r} != {expected!r}")
        if got!=expected:failed.append(label)
    with tempfile.TemporaryDirectory() as folder:
        folder=os.path.realpath(folder);tree,store,home=(os.path.join(folder,n) for n in("tree","store","home"))
        def write(path,text):
            os.makedirs(os.path.dirname(os.path.join(folder,path)),exist_ok=True)
            with open(os.path.join(folder,path),"w",encoding="utf8") as handle:handle.write(text)
        def attest(applied=None,age=0,state="live"):
            size=os.path.getsize(f"{store}/origins/g1-server/segments/000000000001.jsonl")
            write("store/origins/g1-server/attest.json",json.dumps({"wallMs":(time.time()-age)*1000,"eventSource":{"state":state},"cursors":{"g1-server":{"segment":1,"bytes":size if applied is None else applied}}}))
        def journal(*paths):
            with open(f"{store}/origins/g1-server/segments/000000000001.jsonl","a",encoding="utf8") as handle:handle.writelines(json.dumps({"path":p},ensure_ascii=False)+"\n" for p in paths)
            attest()
        base="🧰️framework/m/";emoji=base+"🪆️kit️/🟦️.ts"
        files={base+"old.ts":"export const Gone = 1;\nexport const Kept = 2;\n",emoji:"export const doll = 1;\n",base+"direct.ts":"import { Gone } from './old.ts';\n",
            base+"escaped.ts":"import { doll } from './\\u{1fa86}\\uFE0Fkit\\uFE0F/\\u{1f7e6}\\uFE0F.ts';\n",base+"bare.ts":"import { Kept } from './old';\n",base+"one/star.ts":"export * from '../old.ts';\n",
            base+"two/star.ts":"export * from '../one/star';\n",base+"far.ts":"import { Gone, Kept } from './two/star.ts';\n",base+"data.json":'{"from":"./old.ts"}\n',base+"later.ts":"export {};\n",base+"dropped.ts":"import { Gone } from './old.ts';\n"}
        for path,text in files.items():write("tree/"+path,text)
        write("store/origins/g1-server/segments/000000000001.jsonl","");attest()
        write("tree/.cache/f/replica-status.json",'{"origin":"g1-server"}')
        saved={k:os.environ.get(k) for k in("SEMIO_STORE","SEMIO_TREE_INDEX","HOME")}
        os.environ.update(SEMIO_STORE=store,SEMIO_TREE_INDEX=os.path.join(folder,"index.sqlite"),HOME=home);os.chdir(tree)
        try:
            index=Index()
            def why(index):
                try:index.refresh();return "usable"
                except Unusable as error:return str(error).split(":")[0]
            def users(*deleted,after=None):
                return [p[len(base):] for p,_ in index.users_of_deleted(deleted,after or {d:None for d in deleted})]
            def named(names,after):
                targets={base+"old.ts"}
                for _ in range(4):targets|=index.stars(targets,after)
                return [p[len(base):] for p,_ in index.importers(names,targets,after)]
            check("never built is unusable",why(index),"never built")
            index.full(lambda line:None)
            check("deleted target: relative path, without extension, data file",users(base+"old.ts"),["bare.ts","data.json","direct.ts","dropped.ts","one/star.ts"])
            check("user by escaped emoji path",users(emoji),["escaped.ts"])
            check("export * over two levels",named({"Gone"},{base+"old.ts":"export const Kept = 2;\n"}),["direct.ts","dropped.ts","far.ts"])
            write("tree/"+base+"new.ts","import { Gone } from './old.ts';\n");journal(base+"new.ts")
            write("tree/"+base+"later.ts","import { Gone } from './old.ts';\n");journal(base+"later.ts")
            os.remove(base+"dropped.ts");journal(base+"dropped.ts");index.refresh()
            check("new untracked, changed and removed files",users(base+"old.ts"),["bare.ts","data.json","direct.ts","later.ts","new.ts","one/star.ts"])
            write("tree/"+base+"direct.ts","export {};\n")
            check("a hit that changed without a journal line is read again",users(base+"old.ts"),["bare.ts","data.json","later.ts","new.ts","one/star.ts"])
            check("the stage's own text decides",users(base+"old.ts",after={base+"old.ts":None,base+"new.ts":"export {};\n",base+"born.ts":"import './old';\n"}),["bare.ts","born.ts","data.json","later.ts","one/star.ts"])
            write("tree/"+base+"slow.ts","export {};\n");attest();applied=os.path.getsize(f"{store}/origins/g1-server/segments/000000000001.jsonl")
            journal(base+"slow.ts");attest(applied);os.remove(base+"slow.ts");index.refresh()
            write("tree/"+base+"slow.ts","import './old.ts';\n");index.refresh()
            check("an event not yet applied is looked at again",base+"slow.ts" in [p for p,_ in index.users_of_deleted([base+"old.ts"],{})],True)
            attest(age=3600);check("a silent sync is unusable",why(index),"the sync has not reported for more than ten minutes")
            attest(state="lost");check("a dead watcher is unusable",why(index),"the sync's file watcher is not live")
            attest();index.put("walk",time.time()-MAX_WALK_AGE-1);check("an old walk is unusable",why(index),"the last full walk is too old");index.put("walk",time.time())
            write("home/.local/share/semio/s/stage.json",json.dumps({"bases":{base+"old.ts":"x"},"deletes":[]}));write("home/.local/share/semio/s/tree/"+base+"old.ts","export const Kept = 2;\n")
            old=os.path.join(os.path.dirname(os.path.dirname(here)),"☀️17","SATURATE-WORK-FLEET-WITH-REMOTE-EXECUTION-AND-REMOTE-CACHE","dropped-names.py");new=os.path.join(here,"dropped-names.index-candidate.py")
            def run(program):
                done=subprocess.run([sys.executable,"-I",program,"s"],capture_output=True,text=True);return done.returncode,sorted(done.stdout.split("\n")),done.stderr
            check("both dropped-names programs are there",(os.path.exists(old),os.path.exists(new)),(True,True))
            if os.path.exists(old) and os.path.exists(new):
                a,b=run(old),run(new)
                check("the made-up stage breaks importers",a[0],1)
                check("dropped-names: same answer as the ripgrep search",b[:2],a[:2])
                check("dropped-names used the index","not usable" in b[2],False)
                index.put("walk",0);c=run(new)
                check("dropped-names falls back and says so",(c[:2],"searching the old way" in c[2]),(a[:2],True));index.put("walk",time.time())
            write("home/.local/share/semio/d/stage.json",json.dumps({"bases":{base+"old.ts":hashlib.sha256(open(base+"old.ts","rb").read()).hexdigest()},"deletes":[base+"old.ts"]}));os.makedirs(f"{home}/.local/share/semio/d/tree",exist_ok=True)
            done=subprocess.run([sys.executable,"-I",os.path.join(here,"apply-stage.index-candidate.py"),"d"],capture_output=True,text=True)
            check("apply-stage stops on the users the index names",(done.returncode,"bare.ts" in done.stdout and "direct.ts" not in done.stdout and "STOP" in done.stdout,"not usable" in done.stderr),(1,True,False))
            os.remove(f"{store}/origins/g1-server/segments/000000000001.jsonl");write("store/origins/g1-server/segments/000000000009.jsonl","");check("a gap in the journal is unusable",why(index).startswith("the journal of"),True)
        finally:
            os.chdir(before)
            for key,value in saved.items():
                if value is None:os.environ.pop(key,None)
                else:os.environ[key]=value
    print(len(failed),"failed");return 1 if failed else 0

if __name__=="__main__":sys.exit(main())
