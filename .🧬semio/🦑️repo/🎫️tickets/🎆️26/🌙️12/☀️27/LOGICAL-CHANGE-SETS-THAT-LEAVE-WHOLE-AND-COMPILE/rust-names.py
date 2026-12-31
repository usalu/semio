"""🦀️ Reports names a mounted Rust module imports and its target module does not define, and path calls with a wrong number of arguments.
Modules are followed from every lib/bin/test root (mod, #[path], inline modules, include!); what no root mounts is never judged. Whatever is not certain is counted as "not judged" with its reason, never reported.
Usage: python3 -I rust-names.py [--overlay DIR] [--why] <crate folder | Cargo.toml | file.rs | folder of crates> ...
  --overlay DIR  texts below DIR (repository-relative, like a rollback folder) replace live's
  --why          list what was not judged
Hook into names-watch.py (do not copy the logic): load with importlib as `rs`, let the journal loop also take `p.endswith(".rs")`, return `rs.breaks(p,sha,base)` from its breaks() for such a path, and ask `k not in rs.still(k)` instead of n["lacks"] when k[0] ends in ".rs".
Not searched: a mount of a file from a crate outside the file's plugin, framework module or product (unless that crate's root lies above the file)."""
import hashlib,json,os,pickle,re,subprocess,sys,time
ROOT="/Users/ueli/Documents/semio/";BLOBS="/Users/Shared/semio-store/v1/blobs/";HERE=os.path.dirname(os.path.abspath(__file__));GEN=HERE+"/🗑️generated"
TOKEN=re.compile(r'''(?P<skip>\s+|//[^\n]*)|(?P<block>/\*)|(?P<raw>[bc]?r(?P<h>\#*)".*?"(?P=h))|(?P<str>[bc]?"(?:\\.|[^"\\])*")|(?P<chr>b?'(?:\\(?:u\{[^}]*\}|x..|.)|[^\\'\n])')|(?P<tok>'\w+|(?:r\#)?[^\W\d]\w*|\d\w*(?:\.\d\w*)?|::|->|=>|\|\||&&|\.\.=|\.\.|.)''',re.S)
PAIR={"{":"}","(":")","[":"]"}
BUILTIN=set("cfg cfg_attr derive doc allow warn deny forbid expect inline must_use repr path test macro_export macro_use non_exhaustive no_mangle export_name link link_name link_section used cold track_caller deprecated should_panic ignore automatically_derived global_allocator proc_macro proc_macro_derive proc_macro_attribute serde default rustfmt clippy feature unsafe recursion_limit no_std".split())
STD_DERIVE=set("Debug Clone Copy PartialEq Eq Hash PartialOrd Ord Default Serialize Deserialize".split())
EXTERNAL=("std","core","alloc","proc_macro","test")

STAMP=hashlib.sha1(open(__file__,"rb").read()).hexdigest()[:10]

class G(list):
    """🌳️ One bracketed token group."""
    def __init__(self,o):super().__init__();self.o=o

def tree(text):
    """🌲️ Token tree of a Rust text, or None when the brackets do not close."""
    top=G("");stack=[top];i=0;n=len(text)
    while i<n:
        m=TOKEN.match(text,i);k=m.lastgroup;i=m.end()
        if k=="skip":continue
        if k=="block":
            d=1
            while d and i<n:
                a=text.find("/*",i);b=text.find("*/",i)
                if b<0:return None
                if 0<=a<b:d+=1;i=a+2
                else:d-=1;i=b+2
            continue
        t=m.group(k)
        if k in("raw","str"):stack[-1].append('"'+t[t.index('"')+1:t.rindex('"')]);continue
        if t in PAIR:g=G(t);stack[-1].append(g);stack.append(g)
        elif t in("}",")","]"):
            if len(stack)<2 or PAIR[stack[-1].o]!=t:return None
            stack.pop()
        else:stack[-1].append(t)
    return top if len(stack)==1 else None

def ident(t):
    """🔤️ Whether a token is an identifier."""
    return isinstance(t,str) and (t[:1].isalpha() or t[:1]=="_")

def angles(s,i):
    """📐️ Index after the generic list opening at s[i]."""
    d=0
    while i<len(s):
        d+=1 if s[i]=="<" else -1 if s[i]==">" else 0;i+=1
        if not d:break
    return i

def words(g):
    """🗣️ Every plain token below a group."""
    for t in g:
        if isinstance(t,G):yield from words(t)
        else:yield t

def leaves(s,prefix=()):
    """🍃️ (path, alias) for every leaf of one use tree; alias "*" marks a glob."""
    path=list(prefix);i=0
    while i<len(s):
        t=s[i]
        if t=="::":
            if not path and not i:path.append("::")
        elif t=="*":yield (tuple(path),"*");return
        elif isinstance(t,G):
            part=[]
            for x in [*t,","]:
                if x=="," :
                    if part:yield from leaves(part,tuple(path))
                    part=[]
                else:part.append(x)
            return
        elif t=="as":
            if path[-1:]==["self"] and len(path)>1:path.pop()
            if i+1<len(s):yield (tuple(path),s[i+1])
            return
        elif ident(t):path.append(t[2:] if t.startswith("r#") else t)
        i+=1
    if path:
        if path[-1]=="self" and len(path)>1:path.pop()
        yield (tuple(path),path[-1])

def cfg_of(attrs):
    """🚦️ "" without cfg, "test" for cfg(test), else "gated"."""
    out=""
    for a in attrs:
        if a and a[0]=="cfg":
            inner=list(a[1]) if len(a)>1 and isinstance(a[1],G) else []
            if inner!=["test"]:return "gated"
            out="test"
    return out

def arity(g):
    """🔢️ Number of parameters in a definition's parentheses, None when a cfg decides it."""
    n=0;d=0;seen=False
    for t in g:
        if t=="<":d+=1
        elif t==">":d-=1
        elif t=="#":return None
        if t=="," and not d:n+=seen;seen=False
        else:seen=True
    return n+seen

def arguments(g):
    """🔢️ Number of arguments in a call's parentheses, None when unsure."""
    n=0;d=0;seen=False;i=0;typed=False
    while i<len(g):
        t=g[i]
        if t=="|" and (not seen or g[i-1] in("&","&&","mut","move","async","=","=>","return")):
            i+=1
            while i<len(g) and g[i]!="|":i+=1
            seen=True;i+=1;continue
        if t=="<" and (d or typed or (i and g[i-1]=="::") or not seen):d+=1
        elif t==">" and d:d-=1
        elif t in("as","->"):typed=True
        elif t=="#":return None
        if t=="," and not d:n+=seen;seen=False;typed=False
        else:seen=True
        i+=1
    return None if d else n+seen

def parse_items(s,mod,cfg):
    """🧱️ Fills one module record from a token list; inline modules nest."""
    i=0;attrs=[];n=len(s)
    while i<n:
        t=s[i]
        if t=="#":
            j=i+1+(i+1<n and s[i+1]=="!")
            if j<n and isinstance(s[j],G):
                if j==i+1:attrs.append(s[j])
                i=j+1;continue
        if t=="pub":
            i+=1+(i+1<n and isinstance(s[i+1],G) and s[i+1].o=="(");continue
        if t in("default","async","unsafe","auto","safe") and i+1<n and ident(s[i+1]):i+=1;continue
        if t=="const" and i+1<n and s[i+1] in("fn","async","unsafe","extern"):i+=1;continue
        gate=cfg_of(attrs);here="gated" if "gated" in(gate,cfg) else gate or cfg
        names=[a[0] for a in attrs if a and ident(a[0])]
        macro=any(x not in BUILTIN for x in names) or any(a and a[0]=="derive" and len(a)>1 and any(ident(w) and w not in STD_DERIVE for w in words(a[1])) for a in attrs)
        def add(name,kind,**more):
            mod["items"].setdefault(name,[]).append(dict(kind=kind,cfg=here,**more))
            if macro:mod["tainted"].add(name)
        nxt=s[i+1] if i+1<n else None
        if t=="use" :
            j=i+1
            while j<n and s[j]!=";":j+=1
            for path,alias in leaves(s[i+1:j]):mod["uses"].append((path,alias,here,False))
            i=j+1
        elif t=="extern" and nxt=="crate":
            j=i+2;name=s[j];alias=s[j+2] if j+2<n and s[j+1]=="as" else name
            mod["externs"].append((name,alias));i=s.index(";",i)+1
        elif t=="extern" :
            j=i+1+(isinstance(nxt,str) and nxt.startswith('"'))
            if j<n and isinstance(s[j],G) and s[j].o=="{":parse_items(s[j],mod,here);i=j+1
            else:i=j
        elif t=="mod" and ident(nxt):
            path=next((a[2][1:] for a in attrs if len(a)>2 and a[0]=="path" and a[1]=="="),None)
            odd=any(a and a[0]=="cfg_attr" and "path" in words(a) for a in attrs)
            body=s[i+2] if i+2<n and isinstance(s[i+2],G) else None
            sub=None
            if body is not None:sub=new_record();parse_items(body,sub,here)
            add(nxt,"mod",path=path,body=sub,odd=odd);i+=3
        elif t=="fn" and ident(nxt):
            j=i+2
            if j<n and s[j]=="<":mod["generics"]|=set(w for w in s[j:angles(s,j)] if ident(w));j=angles(s,j)
            count=arity(s[j]) if j<n and isinstance(s[j],G) else None
            add(nxt,"fn",arity=None if macro else count)
            for a in attrs:
                if a and a[0]=="proc_macro_derive" and len(a)>1:add(a[1][0],"macro")
            while j+1<n and not(isinstance(s[j+1],G) and s[j+1].o=="{") and s[j+1]!=";":j+=1
            if j+1<n and isinstance(s[j+1],G):scan(s[j+1],mod,here)
            i=j+2
        elif t in("struct","union","enum","trait","type") and ident(nxt):
            j=i+2
            if j<n and s[j]=="<":mod["generics"]|=set(w for w in s[j:angles(s,j)] if ident(w))
            body=None
            while j<n and s[j]!=";" and not(isinstance(s[j],G) and s[j].o=="{"):j+=1
            if j<n and isinstance(s[j],G):body=s[j]
            if t=="enum" and body is not None:
                variants=set();k=0;expect=True;unsure=False
                while k<len(body):
                    x=body[k]
                    if x=="#":k+=2;continue
                    if x==",":expect=True
                    elif expect and ident(x):variants.add(x);expect=False;unsure=unsure or (k+1<len(body) and body[k+1]=="!")
                    k+=1
                add(nxt,"enum",variants=variants,unsure=unsure)
            else:add(nxt,t)
            i=j+1
        elif t in("const","static") and (ident(nxt)):
            name=s[i+2] if nxt=="mut" else nxt
            j=i+1
            while j<n and s[j]!=";":j+=1
            add(name,t);scan(s[i+2:j],mod,here);i=j+1
        elif t=="impl" or (t=="trait"):
            j=i+1
            if j<n and s[j]=="<":mod["generics"]|=set(w for w in s[j:angles(s,j)] if ident(w));j=angles(s,j)
            head=[]
            while j<n and not(isinstance(s[j],G) and s[j].o=="{"):
                if s[j]=="<":j=angles(s,j);continue
                head.append(s[j]);j+=1
            body=s[j] if j<n else G("{")
            inner=new_record();parse_items(body,inner,here)
            mod["generics"]|=inner["generics"];mod["local"]|=inner["local"];mod["calls"]+=inner["calls"];mod["uses"]+=inner["uses"]
            if "where" in head:head=head[:head.index("where")]
            if "for" not in head and head and ident(head[-1]):
                mod["impls"].append((tuple(w for w in head if ident(w) and w!="dyn"),{k:[(None if macro else x.get("arity"),x["cfg"]) for x in v if x["kind"]=="fn"] for k,v in inner["items"].items()}))
            i=j+1
        elif t=="macro_rules" and nxt=="!":
            add(s[i+2],"macro",export="macro_export" in names);i+=4
        elif t=="macro" and ident(nxt):add(nxt,"macro");i+=3
        elif ident(t):
            j=i
            while j+2<n and s[j+1]=="::":j+=2
            if j+2<n and s[j+1]=="!" and isinstance(s[j+2],G):
                name=s[j];g=s[j+2]
                if name=="include":
                    if len(g)==1 and isinstance(g[0],str) and g[0].startswith('"'):mod["includes"].append(g[0][1:])
                    else:mod["opaque"]="include! of a computed path"
                elif name=="thread_local":parse_items(g,mod,here)
                elif name not in("compile_error","assert","const_assert"):mod["opaque"]="item macro "+name+"!"
                i=j+3
            else:i+=1
        else:i+=1
        attrs=[]

def scan(s,mod,cfg):
    """🔎️ Collects uses, local names and path calls inside bodies; macro arguments are skipped."""
    i=0;n=len(s);attrs=[]
    while i<n:
        t=s[i]
        if t=="#" and i+1<n and isinstance(s[i+1],G):attrs.append(s[i+1]);i+=2;continue
        if t=="!" and i and ident(s[i-1]):
            j=i+1+(i+1<n and ident(s[i+1]))
            if j<n and isinstance(s[j],G):i=j+1;continue
        here="gated" if "gated" in(cfg_of(attrs),cfg) else cfg_of(attrs) or cfg
        if t=="use":
            j=i+1
            while j<n and s[j]!=";":j+=1
            for path,alias in leaves(s[i+1:j]):mod["uses"].append((path,alias,here,True));mod["local"].add(alias)
            i=j+1;attrs=[];continue
        if t in("fn","struct","enum","trait","type","mod","const","static","union") and i+1<n and ident(s[i+1]):
            mod["local"].add(s[i+1]);i+=2
            if i<n and s[i]=="<":mod["generics"]|=set(w for w in s[i:angles(s,i)] if ident(w))
            continue
        if isinstance(t,G):scan(t,mod,here);attrs=[];i+=1;continue
        if ident(t) and not(i and s[i-1] in(".","::")):
            path=[t];j=i+1
            while j+1<n and s[j]=="::":
                if s[j+1]=="<":j=angles(s,j+1);continue
                if not ident(s[j+1]):break
                path.append(s[j+1]);j+=2
            if len(path)>1 and j<n and isinstance(s[j],G) and s[j].o=="(":
                count=arguments(s[j])
                if count is not None:mod["calls"].append((tuple(path),count,here))
            i=j;continue
        if t in(";",","):attrs=[]
        i+=1

def new_record():
    """🗃️ An empty parse record of one module body."""
    return dict(items={},uses=[],impls=[],calls=[],externs=[],includes=[],local=set(),generics=set(),tainted=set(),opaque=None)

def toml(text):
    """📒️ The part of TOML that manifests use."""
    tok=re.findall(r'''\#[^\n]*|"""[\s\S]*?"""|\'\'\'[\s\S]*?\'\'\'|"(?:\\.|[^"\\\n])*"|'[^'\n]*'|\n|[\[\]{}=,.]|[^\s\[\]{}=,."'\#]+''',text)
    tok=[t for t in tok if not t.startswith("#")];pos=[0];doc={};cur=doc
    def peek():return tok[pos[0]] if pos[0]<len(tok) else None
    def take():pos[0]+=1;return tok[pos[0]-1]
    def key():
        k=[take().strip("\"'")]
        while peek()==".":take();k.append(take().strip("\"'"))
        return k
    def value():
        t=take()
        if t in("[","{"):
            close="]" if t=="[" else "}";out=[] if t=="[" else {}
            while peek() not in(close,None):
                if peek() in(",","\n"):take();continue
                if t=="[":out.append(value())
                else:assign(out,key())
            if peek():take()
            return out
        if t[:1] in "\"'":return t.strip(t[0])
        while peek() not in(None,"\n",",","]","}"):t+=take()
        return t
    def walk(d,k):
        for part in k:
            d=d.setdefault(part,{})
            if isinstance(d,list):d=d[-1]
        return d
    def assign(d,k):
        take();walk(d,k[:-1])[k[-1]]=value()
    while peek() is not None:
        if peek()=="\n":take()
        elif peek()=="[":
            take();many=peek()=="["
            if many:take()
            k=key()
            while peek()=="]":take()
            if many:walk(doc,k[:-1]).setdefault(k[-1],[]).append({});cur=walk(doc,k[:-1])[k[-1]][-1]
            else:cur=walk(doc,k)
        else:assign(cur,key())
    return doc

class World:
    """🌍️ The repository as the judge sees it: live texts, an optional overlay, parse cache by content hash."""
    parsed={};manifests={};listed=[0,[]]
    def __init__(self,overlay=None,root=ROOT):
        self.root=root;self.overlay=overlay or {};self.texts={};self.crates={};self.skipped={};self.hashes={};self.targets={};self.externs={}
    def read(self,p):
        """📖️ Text of a repository path, overlay first."""
        if p not in self.texts:
            if p in self.overlay:self.texts[p]=self.overlay[p]
            else:
                try:self.texts[p]=open(self.root+p,encoding="utf8").read()
                except(OSError,UnicodeDecodeError):self.texts[p]=None
        return self.texts[p]
    def record(self,p):
        """🧾️ Parse record of a file, None when it is missing."""
        x=self.read(p)
        if x is None:return None
        h=hashlib.sha1(x.encode()).digest()
        if h not in self.parsed:
            r=new_record();t=tree(x)
            if t is None:r["opaque"]="brackets do not close"
            else:
                try:parse_items(t,r,"")
                except Exception as e:r["opaque"]="parser gave up: "+type(e).__name__
            self.parsed[h]=r
        return self.parsed[h]
    def manifest(self,p):
        """📦️ Parsed Cargo.toml, cached by its text."""
        if p in self.hashes:return self.manifests[self.hashes[p]]
        x=self.read(p)
        if x is None:return None
        h=self.hashes[p]=hashlib.sha1(x.encode()).digest()
        if h not in self.manifests:
            try:self.manifests[h]=toml(x)
            except Exception:self.manifests[h]={}
        return self.manifests[h]
    def all_manifests(self):
        """🗂️ Every tracked Cargo.toml outside the repository's own state, listed at most every ten minutes."""
        if os.path.exists(self.root+".git") and time.time()-self.listed[0]>600:
            a=subprocess.run(["git","-c","core.fsmonitor=false","-c","core.quotepath=off","ls-files","-z","Cargo.toml","*/Cargo.toml"],cwd=self.root,capture_output=True,env={**os.environ,"GIT_OPTIONAL_LOCKS":"0"}).stdout.decode()
            self.listed[:]=[time.time(),[p for p in a.split("\0") if p and not p.startswith(".")]]
        return sorted(set(self.listed[1] if os.path.exists(self.root+".git") else ())|{p for p in self.overlay if p.endswith("Cargo.toml")})
    def workspace(self,p,m):
        """🏢️ (manifest path, data) of the workspace a package belongs to."""
        d=os.path.dirname(p)
        given=m.get("package",{}).get("workspace")
        if isinstance(given,str):q=os.path.normpath(os.path.join(d,given,"Cargo.toml"));return q,self.manifest(q) or {}
        while True:
            q=os.path.join(d,"Cargo.toml");w=self.manifest(q)
            if w and "workspace" in w:return q,w
            if not d:return q,{}
            d=os.path.dirname(d)
    def deps(self,p):
        """🔗️ Code name → manifest path of a path dependency, or None for one outside the repository."""
        m=self.manifest(p) or {};wp,w=self.workspace(p,m);out={}
        tables=[m]+list(m.get("target",{}).values())
        for t in tables:
            for section in("dependencies","dev-dependencies","build-dependencies"):
                for key,v in t.get(section,{}).items():
                    base=os.path.dirname(p)
                    if isinstance(v,dict) and v.get("workspace") in("true",True):v=w.get("workspace",{}).get("dependencies",{}).get(key);base=os.path.dirname(wp)
                    q=os.path.normpath(os.path.join(base,v["path"],"Cargo.toml")) if isinstance(v,dict) and "path" in v else None
                    name=key
                    if q and not(isinstance(v,dict) and "package" in v):name=(self.manifest(q) or {}).get("lib",{}).get("name",key)
                    out[name.replace("-","_")]=q
        return out
    def roots(self,p):
        """🌱️ (kind, root file) for every target of a manifest."""
        if p not in self.targets:self.targets[p]=self.find_roots(p)
        return self.targets[p]
    def find_roots(self,p):
        """🔦️ Looks the targets up in a manifest and beside it."""
        m=self.manifest(p) or {}
        if "package" not in m:return []
        d=os.path.dirname(p);join=lambda x:os.path.normpath(os.path.join(d,x));exists=lambda x:self.read(x) is not None;out=[]
        lib=join(m.get("lib",{}).get("path","src/lib.rs"))
        if exists(lib):out.append(("lib",lib))
        for kind,folder in(("bin","src/bin"),("test","tests"),("example","examples"),("bench","benches")):
            for t in m.get(kind,[]):
                q=t.get("path") or f"{folder}/{t.get('name')}.rs"
                if exists(join(q)):out.append((kind,join(q)))
            if os.path.isdir(self.root+join(folder)) and m.get("package",{}).get("auto"+kind+("es" if kind=="bench" else "s")) not in("false",False):
                out+=[(kind,join(folder+"/"+f)) for f in sorted(os.listdir(self.root+join(folder))) if f.endswith(".rs") and ("",join(folder+"/"+f)) not in out]
        if exists(join("src/main.rs")) and not m.get("bin"):out.append(("bin",join("src/main.rs")))
        return list(dict((r,(k,r)) for k,r in out).values())
    def crate(self,p,kind,root):
        """🧺️ The module tree of one target."""
        key=(p,root)
        if key not in self.crates:
            c=dict(manifest=p,kind=kind,root=root,mods=[],exported=set(),files=set(),deps=None);self.crates[key]=c
            c["top"]=self.module(c,None,"crate",root,os.path.dirname(root),os.path.dirname(root),"")
        return self.crates[key]
    def module(self,c,parent,name,file,path_base,child_base,cfg,record=None):
        """🌿️ One module: merges included files, then mounts its children."""
        m=dict(crate=c,parent=parent,name=name,file=file,cfg=cfg,children={},items={},uses=[],impls=[],calls=[],externs=[],local=set(),generics=set(),tainted=set(),opaque=None)
        c["mods"].append(m);todo=[(record if record is not None else self.record(file),file,path_base,child_base)]
        if record is None:c["files"].add(file)
        seen={file}
        while todo:
            r,f,pb,cb=todo.pop(0)
            if r is None:m["opaque"]="file missing: "+f;continue
            m["opaque"]=m["opaque"] or r["opaque"]
            for k,v in r["items"].items():
                m["items"].setdefault(k,[]).extend((x,f,pb,cb) for x in v)
            for k in("uses","calls"):m[k]+=[(*x,f) for x in r[k]]
            for k in("impls","externs"):m[k]+=r[k]
            for k in("local","generics","tainted"):m[k]|=r[k]
            for inc in r["includes"]:
                q=os.path.normpath(os.path.join(os.path.dirname(f),inc))
                if q in seen or not q.endswith(".rs"):m["opaque"]="include! of "+inc;continue
                seen.add(q);c["files"].add(q);todo.append((self.record(q),q,os.path.dirname(q),os.path.dirname(q)))
        for k,v in list(m["items"].items()):
            for x,f,pb,cb in v:
                if x["kind"]=="macro" and x.get("export"):c["exported"].add(k)
                if x["kind"]!="mod":continue
                gate="gated" if "gated" in(cfg,x["cfg"]) else x["cfg"] or cfg
                if x["body"] is not None:
                    d=os.path.normpath(os.path.join(pb,x["path"]) if x["path"] else os.path.join(cb,k))
                    d="" if d=="." else d
                    child=self.module(c,m,k,f,d,d,gate,x["body"])
                else:
                    if x["path"]:q=os.path.normpath(os.path.join(pb,x["path"]));modrs=True
                    else:
                        q=os.path.join(cb,k+".rs");modrs=False
                        if self.read(q) is None and self.read(os.path.join(cb,k,"mod.rs")) is not None:q=os.path.join(cb,k,"mod.rs");modrs=True
                    if q in self.chain(m):continue
                    d=os.path.dirname(q);child=self.module(c,m,k,q,d,d if modrs or q.endswith("/mod.rs") else os.path.splitext(q)[0],gate)
                if x["odd"]:child["opaque"]="cfg_attr path"
                m["children"].setdefault(k,child)
        return m
    def chain(self,m):
        """⛓️ Files of a module and its parents, against cycles."""
        out=set()
        while m:out.add(m["file"]);m=m["parent"]
        return out
    def extern(self,m,name):
        """🛰️ Target of a crate name: ("mod", top module), ("unknown", why) or None."""
        key=(m["crate"]["manifest"],m["crate"]["root"],name)
        if key not in self.externs:
            out=self.find_extern(m,name)
            if not m["crate"].get("top"):return out
            self.externs[key]=out
        return self.externs[key]
    def find_extern(self,m,name):
        """🛸️ Uncached crate name resolution."""
        c=m["crate"]
        if c["deps"] is None:c["deps"]=self.deps(c["manifest"])
        for real,alias in c["top"]["externs"]:
            if alias==name!=real:
                if real=="self":return ("mod",c["top"])
                return self.extern(m,real)
        if name in EXTERNAL:return ("unknown","standard library")
        own=self.manifest(c["manifest"]) or {}
        if c["kind"]!="lib" and name==own.get("lib",{}).get("name",own.get("package",{}).get("name","")).replace("-","_"):
            for kind,root in self.roots(c["manifest"]):
                if kind=="lib":return ("mod",self.crate(c["manifest"],kind,root)["top"])
        if name not in c["deps"]:return None
        q=c["deps"][name]
        if q is None:return ("unknown","crate outside the repository")
        for kind,root in self.roots(q):
            if kind=="lib":return ("mod",self.crate(q,kind,root)["top"])
        return ("unknown","dependency has no readable lib root")
    def lookup(self,m,name,seen):
        """🧭️ What a name means inside a module: ("mod"|"item"|"bound"|"unknown"|"missing", …)."""
        if (id(m),name) in seen:return ("missing",m,name)
        seen=seen|{(id(m),name)}
        if name in m["children"]:return ("mod",m["children"][name])
        items=[x for x in m["items"].get(name,[]) if x[0]["kind"]!="mod"]
        if items:return ("item",m,name,items)
        for real,alias in m["externs"]:
            if alias==name:return self.extern(m,name if name!=real else real) or ("unknown","extern crate")
        bound=[u for u in m["uses"] if u[1]==name and not u[3]]
        for path,alias,cfg,local,f in bound:
            if path==(name,):
                e=self.extern(m,name)
                if e:return e
                return ("unknown","re-export of a textual macro")
            got=self.path(m,path,seen)
            if got[0] in("mod","item"):return got
        if bound:return ("unknown","behind an import that does not resolve here")
        unknown=None
        for path,alias,cfg,local,f in m["uses"]:
            if alias!="*" or local:continue
            got=self.path(m,path,seen)
            if got[0]=="mod":
                found=self.lookup(got[1],name,seen)
                if found[0] in("mod","item"):return found
                if found[0]=="unknown":unknown=found
            elif got[0]=="item":
                for x,*_ in got[3]:
                    if name in x.get("variants",()):return ("item",got[1],name,[({"kind":"variant","cfg":""},)])
            else:unknown=("unknown",got[1] if got[0]=="unknown" else "glob that does not resolve here")
        if not m["parent"] and name in m["crate"]["exported"]:return ("item",m,name,[({"kind":"macro","cfg":""},)])
        if unknown:return unknown
        if m["opaque"]:return ("unknown",m["opaque"])
        flat=name.replace("_","").lower()
        if any(t.replace("_","").lower() in flat for t in m["tainted"]):return ("unknown","may be made by a derive or attribute macro")
        return ("missing",m,name)
    def path(self,m,path,seen=frozenset()):
        """🛤️ Follows a path from a module."""
        i=0;head=path[0];here=("mod",m)
        if head=="::":
            if len(path)<2:return ("unknown","bare ::")
            here=self.extern(m,path[1]) or ("unknown","unknown crate "+path[1]);i=2
        elif head=="crate" or head=="$crate":here=("mod",m["crate"]["top"]);i=1
        elif head=="self":i=1
        elif head=="super":
            while i<len(path) and path[i]=="super":
                if not m["parent"]:return ("unknown","super above the crate root")
                m=m["parent"];i+=1
            here=("mod",m)
        else:
            local=head in m["children"] or head in m["items"] or any(u[1]==head and not u[3] and u[0]!=(head,) for u in m["uses"])
            e=None if local else self.extern(m,head)
            if e:here=e;i=1
            else:
                here=self.lookup(m,head,seen);i=1
                if here[0]=="missing" and head[:1].isupper():return ("unknown","prelude or primitive type")
                if here[0]=="missing" and head in("bool","char","str","u8","u16","u32","u64","u128","usize","i8","i16","i32","i64","i128","isize","f32","f64"):return ("unknown","primitive type")
        for name in path[i:]:
            if here[0]=="mod":here=self.lookup(here[1],name,seen)
            elif here[0]=="item":
                x=here[3][0][0]
                if x["kind"]!="enum" or x["unsure"]:return ("unknown","path through a "+x["kind"])
                if name not in x["variants"]:return ("missing",here[1],name)
                here=("item",here[1],name,[({"kind":"variant","cfg":""},)])
            else:return here
        return here
    def signature(self,m,path):
        """✍️ (argument count, defining file) of the one function a path call means, else None."""
        head=path[0]
        if head in("Self",) or head in m["generics"] or head in m["local"]:return None
        if head not in("crate","self","super","::") and not(head in m["children"] or head in m["items"] or any(u[1]==head and not u[3] for u in m["uses"]) or self.extern(m,head)):return None
        got=self.path(m,path[:-1]);name=path[-1]
        if got[0]=="mod":
            fn=self.lookup(got[1],name,frozenset())
            if fn[0]!="item" or len(fn[3])!=1:return None
            x=fn[3][0]
            if x[0]["kind"]!="fn" or x[0]["cfg"]=="gated" or x[0]["arity"] is None:return None
            return x[0]["arity"],x[1]
        if got[0]!="item" or len(got[3])!=1 or got[3][0][0]["kind"] not in("struct","enum","union"):return None
        owner,what=got[1],got[2];found=[]
        for mod in owner["crate"]["mods"]:
            for head,fns in mod["impls"]:
                if head[-1]!=what and not any(u[1]==head[-1] and u[0][-1]==what for u in mod["uses"]):continue
                at=self.path(mod,head)
                if at[0]=="item" and at[1] is owner and at[2]==what:found+=[(n,g,mod["file"]) for n,g in fns.get(name,[])]
                elif at[0]!="item" and fns.get(name):return None
        if len({n for n,_,_ in found})!=1 or found[0][0] is None or any(g=="gated" for _,g,_ in found):return None
        return found[0][0],found[0][2]
    def skip(self,why,key):
        """🤷️ Counts one thing left unjudged."""
        self.skipped.setdefault(why,set()).add(key)
    def judge(self,c,only=None):
        """⚖️ Findings {(importer, name, target): note} of one crate target."""
        out={}
        for m in list(c["mods"]):
            for path,alias,cfg,local,f in m["uses"]:
                if only is not None and f not in only:continue
                gate="gated" if "gated" in(cfg,m["cfg"]) else cfg or m["cfg"]
                if local and path[0] not in("crate","self","super","::") and not self.extern(m,path[0]):self.skip("use inside a body through a local name",(f,path));continue
                if alias=="*" or len(path)>1:got=self.path(m,path)
                elif self.extern(m,path[0]) or path[0] in m["items"] or path[0] in m["children"]:continue
                else:self.skip("single-name use (textual macro or prelude)",(f,path));continue
                if got[0]=="unknown":self.skip(got[1].split(": ")[0],(f,path))
                elif got[0]=="missing":
                    if gate=="gated":self.skip("import behind a cfg feature or target",(f,path))
                    else:out[(f,got[2],got[1]["file"])]=("cfg(test) " if gate=="test" else "")+"use "+"::".join(path)+("::*" if alias=="*" else "")+f"  [module {got[1]['name']}]"
            for path,count,cfg,f in m["calls"]:
                sig=self.signature(m,path)
                if not sig or sig[0]==count:continue
                gate="gated" if "gated" in(cfg,m["cfg"]) else cfg or m["cfg"]
                if only is not None and f not in only and sig[1] not in only:continue
                if gate=="gated":self.skip("call behind a cfg feature or target",(f,path));continue
                name="::".join(path[-2:])
                out[(f,f"{name} ({count} arguments, takes {sig[0]})",sig[1])]=("cfg(test) " if gate=="test" else "")+"call "+"::".join(path)
        return out
    def scope(self,p):
        """🔭️ Manifests that may mount a file: those of its plugin, module or product, and those above it."""
        parts=p.split("/");depth=3 if parts[0] in("✏️s","🧰️framework") else 1
        top="/".join(parts[:min(depth,len(parts)-1)])+"/"
        out=[q for q in self.all_manifests() if q.startswith(top) or p.startswith(os.path.dirname(q)+"/" if "/" in q else "\0")]
        d=os.path.dirname(p)
        while d:
            for q in(d+"/Cargo.toml",d+"/📦️packages/🦀️rust/Cargo.toml"):
                if self.read(q) is not None:out.append(q)
            d=os.path.dirname(d)
        return list(dict.fromkeys(out))
    def mounting(self,p):
        """🪝️ Crate targets that mount a file."""
        out=[]
        for q in self.scope(p):
            for kind,root in self.roots(q):
                c=self.crate(q,kind,root)
                if p in c["files"]:out.append(c)
        return out

def load_cache():
    """💾️ Takes parse records of earlier runs from the ticket's generated folder."""
    try:
        with open(f"{GEN}/rust-names-{stamp()}.pickle","rb") as h:World.parsed.update(pickle.load(h))
    except Exception:pass

def save_cache():
    """💽️ Keeps parse records for the next run."""
    os.makedirs(GEN,exist_ok=True)
    with open(f"{GEN}/rust-names-{stamp()}.tmp{os.getpid()}","wb") as h:pickle.dump(World.parsed,h,4)
    os.replace(h.name,f"{GEN}/rust-names-{stamp()}.pickle")

def stamp():
    """🔖️ Identity of this parser, so records of an older one are not reused."""
    return STAMP

def blob(sha):
    """🧊️ Text of a journalled content."""
    try:return open(f"{BLOBS}{sha[:2]}/{sha}",encoding="utf8").read()
    except(OSError,UnicodeDecodeError,TypeError):return None

def defined(x):
    """🪧️ Names and function signatures a text offers, for spotting what a change took away."""
    out=set();t=tree(x or "")
    if t is None:return out
    def walk(r):
        for k,v in r["items"].items():
            for i in v:
                out.add((k,i.get("arity")));out.update((a,None) for a in i.get("variants",()))
                if i.get("body"):walk(i["body"])
        out.update((a,None) for _,a,_,local in r["uses"] if not local and a!="*")
        for _,fns in r["impls"]:out.update((k,n) for k,v in fns.items() for n,_ in v)
    r=new_record()
    try:parse_items(t,r,"");walk(r)
    except Exception:pass
    return out

def breaks(path,sha_after,base_sha):
    """🔔️ {(importer path, name, target path)} broken with `path` holding blob `sha_after` on live; `base_sha` tells what it took away."""
    after=blob(sha_after) or "";w=World({path:after});mounted=w.mounting(path);out=set()
    for c in mounted:out|={k for k in w.judge(c) if path in(k[0],k[2])}
    before=blob(base_sha) if base_sha else None
    gone={n for n,_ in defined(before)-defined(after)} if before else set()
    if gone and mounted:
        owners={c["manifest"] for c in mounted};word=re.compile(r"\b(?:"+"|".join(map(re.escape,gone))+r")\b")
        for q in w.all_manifests():
            x=w.read(q)
            if q not in owners and x and owners&set(w.deps(q).values()):
                for kind,root in w.roots(q):
                    c=w.crate(q,kind,root)
                    if any(word.search(w.read(f) or "") for f in c["files"]):out|={k for k in w.judge(c) if k[2]==path}
    return out

def still(key):
    """🩹️ {key} while the break is on live, else empty."""
    w=World();out=set()
    for c in w.mounting(key[0]):out|={k for k in w.judge(c,{key[0]}) if k==tuple(key)}
    return out

def main(argv):
    """🏁️ Command line."""
    overlay={};why=False;args=[]
    while argv:
        a=argv.pop(0)
        if a=="--why":why=True
        elif a=="--overlay":
            base=os.path.abspath(argv.pop(0))
            for d,_,files in os.walk(base):
                for f in files:
                    if f.endswith((".rs","Cargo.toml")):overlay[os.path.relpath(os.path.join(d,f),base)]=open(os.path.join(d,f),encoding="utf8").read()
        else:args.append(os.path.relpath(os.path.abspath(a),ROOT))
    t=time.time();load_cache();before=len(World.parsed);w=World(overlay);crates=[];out={}
    for a in args:
        if a.endswith(".rs"):
            m=w.mounting(a)
            if not m:print("not mounted:",a)
            crates+=m
        else:
            qs=[a] if a.endswith("Cargo.toml") else [q for q in w.all_manifests() if q.startswith(a.rstrip("/")+"/")]
            crates+=[w.crate(q,k,r) for q in qs for k,r in w.roots(q)]
    unique={(c["manifest"],c["root"]):c for c in crates}
    for c in unique.values():out.update(w.judge(c))
    for k,note in sorted(out.items()):print(f"MISSING {k[1]}\n  importer {k[0]}\n  target   {k[2]}\n  {note}")
    print(f"{len(out)} findings; {len(unique)} crate targets, {len(set().union(*[c['files'] for c in unique.values()]) if unique else set())} files; not judged {sum(map(len,w.skipped.values()))}: "+"; ".join(f"{k} {len(v)}" for k,v in sorted(w.skipped.items(),key=lambda x:-len(x[1]))),f"; {time.time()-t:.1f} s")
    if why:
        for k,v in w.skipped.items():
            for x in sorted(v)[:40]:print(" ",k,"|",x[0][-90:],"::".join(x[1]))
    if len(World.parsed)>before:save_cache()
    return 1 if out else 0

if __name__=="__main__":sys.exit(main(sys.argv[1:]))
