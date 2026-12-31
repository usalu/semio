"""🦀️ Reports names a mounted Rust module imports and its target module does not define, path calls with a wrong number of arguments, and mentions: paths in expression, pattern or type position whose last followed name a workspace module or enum does not have.
A mention is judged only when the names before it resolve to a module or an enum of this workspace. Names of an enum that are not written like a variant (a trait or derive may make them), macro arguments, locals, generic parameters and everything behind a cfg are skipped.
When a caller says which variants a change adds (World.added), it also reports the matches on that enum which name two or more of its variants, have no catch-all and do not name the new one.
Modules are followed from every lib/bin/test root (mod, #[path], inline modules, include!); what no root mounts is never judged. Whatever is not certain is counted as "not judged" with its reason, never reported.
Usage: python3 -I rust-names-2.py [--overlay DIR] [--why] <crate folder | Cargo.toml | file.rs | folder of crates> ...
  --overlay DIR  texts below DIR (repository-relative, like a rollback folder) replace live's
  --why          list what was not judged
Hook into names-watch.py (do not copy the logic): load with importlib as `rs`, let the journal loop also take `p.endswith(".rs")`, return `rs.breaks(p,sha,base)` from its breaks() for such a path, and ask `k not in rs.still(k)` instead of n["lacks"] when k[0] ends in ".rs".
Not searched: a mount of a file from a crate outside the file's plugin, framework module or product (unless that crate's root lies above the file)."""
import hashlib,importlib.util,json,os,pickle,re,resource,subprocess,sys,time
ROOT="/Users/ueli/Documents/semio/";BLOBS="/Users/Shared/semio-store/v1/blobs/";HERE=os.path.dirname(os.path.abspath(__file__));GEN=HERE+"/🗑️generated"
TOKEN=re.compile(r'''(?P<skip>\s+|//[^\n]*)|(?P<block>/\*)|(?P<raw>[bc]?r(?P<h>\#*)".*?"(?P=h))|(?P<str>[bc]?"(?:\\.|[^"\\])*")|(?P<chr>b?'(?:\\(?:u\{[^}]*\}|x..|.)|[^\\'\n])')|(?P<tok>'\w+|(?:r\#)?[^\W\d]\w*|\d\w*(?:\.\d\w*)?|::|->|=>|\|\||&&|\.\.=|\.\.|.)''',re.S)
PAIR={"{":"}","(":")","[":"]"}
BUILTIN=set("cfg cfg_attr derive doc allow warn deny forbid expect inline must_use repr path test macro_export macro_use non_exhaustive no_mangle export_name link link_name link_section used cold track_caller deprecated should_panic ignore automatically_derived global_allocator proc_macro proc_macro_derive proc_macro_attribute serde default rustfmt clippy feature unsafe recursion_limit no_std".split())
STD_DERIVE=set("Debug Clone Copy PartialEq Eq Hash PartialOrd Ord Default Serialize Deserialize".split())
EXTERNAL=("std","core","alloc","proc_macro","test")
ITEMS=("fn","struct","union","enum","trait","type","const","static")
KEYWORDS=set("if while return match in else break let mut as move".split())
DECLARES=re.compile(r"\bmod\s+(?:r\#)?\w+\s*[;{]|include!")
SCAN=re.compile(r'''//[^\n]*|(?P<block>/\*)|[bc]?r(?P<h>\#*)".*?"(?P=h)|\#\s*\[\s*path\s*=\s*"(?P<path>[^"]*)"\s*\]|include!\s*\(\s*"(?P<inc>[^"]*)"|[bc]?"(?:\\.|[^"\\])*"|b?'(?:\\.[^'\n]*|[^\\'\n])'|\bmod\s+(?:r\#)?(?P<mod>\w+)\s*(?P<end>[;{])|(?P<brace>[{}])''',re.S)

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

def bare(t):
    """🏷️ A name without its raw prefix."""
    return t[2:] if t.startswith("r#") else t

def both(cfg,gate):
    """🚧️ The stricter of two cfg marks."""
    return "gated" if "gated" in(cfg,gate) else cfg or gate

def variable(t):
    """🧷️ Whether a token can be the name of a local variable."""
    return ident(t) and (t[0].islower() or t[0]=="_")

def camel(t):
    """🐫️ Whether a name is written like an enum variant."""
    return t[:1].isupper() and any(c.islower() for c in t)

def generic_names(s):
    """🧬️ Names of the generic parameters declared anywhere in a token span."""
    out=set();n=len(s)
    for i,t in enumerate(s):
        if isinstance(t,G):out|=generic_names(t);continue
        j=i+1 if t=="impl" else i+2 if t in("fn","struct","enum","trait","type","union") else n
        if j>=n or s[j]!="<":continue
        d=0
        for k in range(j,angles(s,j)):
            d+=1 if s[k]=="<" else -1 if s[k]==">" else 0
            if d==1 and s[k] in("<",",") and k+1<n:
                k+=1+(s[k+1]=="const")
                if k<n and ident(s[k]):out.add(s[k])
    return out

def bound_names(s):
    """🪢️ Variables a token span binds by let or as parameters."""
    out=set();n=len(s)
    for i,t in enumerate(s):
        if isinstance(t,G):out|=bound_names(t);continue
        if t=="fn" and i+2<n:
            j=angles(s,i+2) if s[i+2]=="<" else i+2
            if j<n and isinstance(s[j],G):out|={x for k,x in enumerate(s[j]) if variable(x) and s[j][k+1:k+2]==[":"]}
        if t!="let":continue
        todo=[]
        for x in s[i+1:]:
            if x in("=",";",":"):break
            todo.append(x)
        while todo:
            x=todo.pop(0)
            after=todo[0] if todo else None
            if isinstance(x,G):todo[:0]=x
            elif variable(x) and after!="::" and not isinstance(after,G):out.add(x)
    return out

def frame(s):
    """🖼️ (imports, globs, shadowing names) that one block declares for itself."""
    uses={};globs=[];names=set();i=0;n=len(s);gated=False
    while i<n:
        t=s[i]
        if t=="#" and i+1<n and isinstance(s[i+1],G):gated=gated or cfg_of([s[i+1]])=="gated";i+=2;continue
        if t=="use":
            j=i+1
            while j<n and s[j]!=";":j+=1
            for path,alias in leaves(s[i+1:j]):
                if alias=="*":globs.append(path)
                elif gated or uses.get(alias,path)!=path:names.add(alias)
                else:uses[alias]=path
            i=j;continue
        if t in("fn","struct","enum","trait","type","union","mod","const","static") and i+1<n and ident(s[i+1]):names.add(s[i+1])
        if t==";":gated=False
        i+=1
    return tuple(sorted(uses.items())),tuple(globs),frozenset(names)

def split(s,at):
    """✂️ A token list cut at one separator."""
    out=[[]]
    for t in s:
        if t==at:out.append([])
        else:out[-1].append(t)
    return out

def pattern(s,itself):
    """🧩️ One pattern as ("*",) catch-all, ("|", alternatives), ("p", path, slots) or ("o",)."""
    s=list(s)
    while s and s[0] in("&","&&","mut","ref","box","|"):s.pop(0)
    if "|" in s:return ("|",tuple(pattern(x,itself) for x in split(s,"|") if x))
    if "@" in s:return pattern(s[s.index("@")+1:],itself)
    if not s:return ("o",)
    if len(s)==1 and(s[0] in("_","..") or variable(s[0]) and s[0] not in("true","false")):return ("*",)
    if isinstance(s[0],G) and s[0].o=="(":
        parts=split(s[0],",")
        return pattern(parts[0],itself) if len(parts)==1 else ("p",("()",),slots(parts,itself))
    if not ident(s[0]):return ("o",)
    path=[bare(s[0])];j=1
    while j+1<len(s) and s[j]=="::" and ident(s[j+1]):path.append(bare(s[j+1]));j+=2
    if path[0]=="Self" and itself:path[0]=itself
    g=s[j] if j<len(s) and isinstance(s[j],G) else None
    if g is None:return ("p",tuple(path),())
    if g.o=="(":return ("p",tuple(path),slots(split(g,","),itself))
    fields=[x for x in split(g,",") if x and x!=[".."]]
    return ("p",tuple(path),tuple((x[0],pattern(x[2:],itself)) if x[1:2]==[":"] else (x[-1],("*",)) for x in fields))

def slots(parts,itself):
    """🕳️ Positional sub-patterns, up to a rest marker."""
    out=[]
    for i,x in enumerate(parts):
        if x==[".."]:break
        if x:out.append((i,pattern(x,itself)))
    return tuple(out)

def arms(g,itself):
    """🦾️ ((guarded, pattern), …) of a match body, None when the arms cannot be told apart for sure."""
    out=[];i=0;n=len(g)
    while i<n:
        while i+1<n and g[i]=="#" and isinstance(g[i+1],G):
            if cfg_of([g[i+1]])=="gated":return None
            i+=2
        j=i
        while j<n and g[j]!="=>":j+=1
        if j==n:break
        head=list(g[i:j]);guarded="if" in head
        out.append((guarded,pattern(head[:head.index("if")] if guarded else head,itself)))
        k=j+1
        if k<n and isinstance(g[k],G) and g[k].o=="{" and(k+1==n or g[k+1] not in(".","?","as")):k+=1+(k+1<n and g[k+1]==",")
        else:
            while k<n and g[k]!=",":k=angles(g,k+1) if g[k]=="::" and k+1<n and g[k+1]=="<" else k+1
            k+=1
        i=k
    return tuple(out) if len(out)==sum(t=="=>" for t in g) and i>=n else None

def places(node,chain=()):
    """📍️ (wrappers, path) of every path of two or more names in a pattern."""
    if node[0]=="|":
        for x in node[1]:yield from places(x,chain)
    elif node[0]=="p":
        if len(node[1])>1:yield chain,node[1]
        for slot,sub in node[2]:yield from places(sub,chain+((node[1][-1],slot),))

def catches(node,chain):
    """🕸️ Whether a pattern takes anything at the place a chain of wrappers leads to."""
    if node[0]=="*":return True
    if node[0]=="|":return any(catches(x,chain) for x in node[1])
    if not chain or node[0]!="p" or node[1][-1]!=chain[0][0]:return False
    sub=dict(node[2]).get(chain[0][1])
    return sub is None or catches(sub,chain[1:])

def mentions(s,out,scope,cfg,itself=""):
    """🕵️ Collects (path, scope, cfg) for every path of two or more names below a token span, and (arms, scope, cfg) for every match."""
    if isinstance(s,G) and s.o=="{":
        own=frame(s)
        if any(own):scope=scope+(own,)
    i=0;n=len(s);gate=cfg
    while i<n:
        t=s[i]
        if t=="#":
            j=i+1+(i+1<n and s[i+1]=="!")
            if j<n and isinstance(s[j],G):gate=both(gate,cfg_of([s[j]]));i=j+1;continue
        if isinstance(t,G):mentions(t,out,scope,gate,itself);i+=1;continue
        if t=="match":
            j=i+1
            while j<n and s[j]!=";" and not(isinstance(s[j],G) and s[j].o=="{" and "=>" in s[j]):j+=1
            found=arms(s[j],itself) if j<n and s[j]!=";" else None
            if found:out["matches"][found,scope,gate]=None
        if t==";":gate=cfg
        if t=="use":
            while i<n and s[i]!=";":i+=1
            continue
        if t=="mod" and i+2<n and isinstance(s[i+2],G):i+=3;continue
        if t=="macro_rules" and i+3<n and s[i+1]=="!":i+=4;continue
        if t=="!" and i and ident(s[i-1]) and s[i-1] not in KEYWORDS:
            j=i+1+(i+1<n and ident(s[i+1]))
            if j<n and isinstance(s[j],G):i=j+1;continue
        if ident(t) and not(i and s[i-1] in(".","::","$")):
            path=[bare(t)];j=i+1
            while j+1<n and s[j]=="::" and ident(s[j+1]):path.append(bare(s[j+1]));j+=2
            macro=j+1<n and s[j]=="!" and isinstance(s[j+1],G)
            if len(path)>1 and not macro:out["mentions"][tuple(path),scope,gate]=None
            i=j;continue
        i+=1

def parse_items(s,mod,cfg,scope=(),itself=""):
    """🧱️ Fills one module record from a token list; inline modules nest."""
    i=0;attrs=[];n=len(s)
    while i<n:
        t=s[i];start=i;called=False
        if t=="#":
            j=i+1+(i+1<n and s[i+1]=="!")
            if j<n and isinstance(s[j],G):
                if j==i+1:attrs.append(s[j])
                elif cfg_of([s[j]])=="gated":mod["shut"]=True
                i=j+1;continue
        if t=="pub":
            i+=1+(i+1<n and isinstance(s[i+1],G) and s[i+1].o=="(");continue
        if t in("default","async","unsafe","auto","safe") and i+1<n and ident(s[i+1]):i+=1;continue
        if t=="const" and i+1<n and s[i+1] in("fn","async","unsafe","extern"):i+=1;continue
        gate=cfg_of(attrs);here="gated" if "gated" in(gate,cfg) else gate or cfg
        names=[a[0] for a in attrs if a and ident(a[0])]
        macro=any(x not in BUILTIN for x in names) or any(a and a[0]=="derive" and len(a)>1 and any(ident(w) and w not in STD_DERIVE for w in words(a[1])) for a in attrs)
        def add(name,kind,**more):
            mod["items"].setdefault(bare(name),[]).append(dict(kind=kind,cfg=here,**more))
            if macro:mod["tainted"].add(bare(name))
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
                    unsure=unsure or x=="!"
                    if x==",":expect=True
                    elif expect and ident(x):variants.add(bare(x));expect=False
                    k+=1
                add(nxt,"enum",variants=variants,unsure=unsure,rewritten=any(x not in BUILTIN for x in names),open="non_exhaustive" in names)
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
            inner=new_record();around=scope
            own=generic_names(s[i:j])
            if own:around=scope+(((),(),frozenset(own)),)
            after=head[head.index("for")+1:] if "for" in head else head
            after=after[:after.index("where")] if "where" in after else after
            of=[w for w in after if ident(w)]
            mentions(s[i+1:j],mod,around,here);parse_items(body,inner,here,around,of[-1] if of else "")
            mod["mentions"].update(inner["mentions"]);mod["matches"].update(inner["matches"])
            mod["generics"]|=inner["generics"];mod["local"]|=inner["local"];mod["calls"]+=inner["calls"];mod["uses"]+=inner["uses"]
            if "where" in head:head=head[:head.index("where")]
            mod["assoc"].append((of[-1] if of else "",frozenset(inner["items"]),bool(inner["opaque"] or inner["tainted"])))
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
                i=j+3;called=True
            else:i+=1
        else:i+=1
        if t in ITEMS and not called:
            span=s[start:i];names=generic_names(span)|bound_names(span)
            mentions(span,mod,scope+(((),(),frozenset(names)),) if names else scope,here,itself)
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
    return dict(items={},uses=[],impls=[],calls=[],externs=[],includes=[],local=set(),generics=set(),tainted=set(),opaque=None,mentions={},matches={},assoc=[],shut=False)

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
    parsed={};manifests={};listed=[0,[]];learned=False
    def __init__(self,overlay=None,root=ROOT):
        self.root=root;self.overlay=overlay or {};self.texts={};self.crates={};self.skipped={};self.hashes={};self.targets={};self.externs={};self.shakes={};self.members={};self.added={};self.listing={};self.filesets={};self.known=recall() if root==ROOT else {}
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
        d=os.path.dirname(p);join=lambda x:os.path.normpath(os.path.join(d,x));exists=self.has;out=[]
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
    def has(self,p):
        """🫙️ Whether a file is there."""
        return p in self.overlay or os.path.isfile(self.root+p)
    def fetch(self,p):
        """🫴️ Text of a repository path without keeping it."""
        if p in self.overlay:return self.overlay[p]
        if p in self.texts:return self.texts[p]
        try:
            with open(self.root+p,encoding="utf8") as h:return h.read()
        except(OSError,UnicodeDecodeError):return None
    def mounts(self,p):
        """🗺️ (modules, includes) a file declares, found without parsing it; None when it is missing. A file with the size and time of an earlier run is not read again."""
        if p not in self.listing:
            stamp=None
            if p not in self.overlay:
                try:st=os.stat(self.root+p);stamp=(st.st_mtime_ns,st.st_size)
                except OSError:pass
            if stamp and self.known.get(p,(None,))[0]==stamp:self.listing[p]=self.known[p][1]
            else:
                x=self.fetch(p)
                self.listing[p]=None if x is None else scan_mounts(x)
                if stamp:self.known[p]=(stamp,self.listing[p]);World.learned=True
        return self.listing[p]
    def files(self,root):
        """🧾️ Files a target mounts, found without parsing them."""
        if root not in self.filesets:
            out=set();done=set();todo=[(root,os.path.dirname(root),os.path.dirname(root))]
            while todo:
                f,pb,cb=todo.pop()
                if(f,pb,cb) in done:continue
                done.add((f,pb,cb));out.add(f);listed=self.mounts(f)
                if listed is None:continue
                for inc in listed[1]:
                    q=os.path.normpath(os.path.join(os.path.dirname(f),inc))
                    if q.endswith(".rs"):todo.append((q,os.path.dirname(q),os.path.dirname(q)))
                under=[(x,pb,cb) for x in listed[0]]
                while under:
                    (name,path,body),b,c=under.pop()
                    if body is not None:
                        d=os.path.normpath(os.path.join(b,path) if path else os.path.join(c,name));d="" if d=="." else d
                        under+=[(x,d,d) for x in body];continue
                    if path:q=os.path.normpath(os.path.join(b,path));own=True
                    else:
                        q=os.path.join(c,name+".rs");own=False
                        if not self.has(q) and self.has(os.path.join(c,name,"mod.rs")):q=os.path.join(c,name,"mod.rs");own=True
                    d=os.path.dirname(q);todo.append((q,d,d if own or q.endswith("/mod.rs") else os.path.splitext(q)[0]))
            self.filesets[root]=frozenset(out)
        return self.filesets[root]
    def mounters(self,p):
        """🪝️ (manifest, kind, root) of the targets that mount a file."""
        return [(q,kind,root) for q in self.scope(p) for kind,root in self.roots(q) if p in self.files(root)]
    def crate(self,p,kind,root):
        """🧺️ The module tree of one target."""
        key=(p,root)
        if key not in self.crates:
            c=dict(manifest=p,kind=kind,root=root,mods=[],exported=set(),files=set(),deps=None);self.crates[key]=c
            c["top"]=self.module(c,None,"crate",root,os.path.dirname(root),os.path.dirname(root),"")
        return self.crates[key]
    def module(self,c,parent,name,file,path_base,child_base,cfg,record=None):
        """🌿️ One module: merges included files, then mounts its children."""
        m=dict(crate=c,parent=parent,name=name,file=file,cfg=cfg,children={},items={},uses=[],impls=[],calls=[],externs=[],local=set(),generics=set(),tainted=set(),opaque=None,mentions=[],matches=[],assoc=[],shut=False)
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
            for k in("impls","externs","assoc"):m[k]+=r[k]
            m["shut"]=m["shut"] or r["shut"]
            for k in("mentions","matches"):m[k]+=[(what,at,"gated" if r["shut"] else gate,f) for what,at,gate in r[k]]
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
    def shaky(self,m,name):
        """🎲️ Whether a module imports or declares a name in two ways, or only under a cfg."""
        key=(id(m),name)
        if key not in self.shakes:
            paths=[(u[0],u[2]) for u in m["uses"] if u[1]==name and not u[3]]
            mods=[x for x in m["items"].get(name,[]) if x[0]["kind"]=="mod"]
            self.shakes[key]=len(mods)>1 or len({p for p,_ in paths})>1 or any(g=="gated" for _,g in paths)
        return self.shakes[key]
    def member(self,m,name):
        """🗝️ lookup() of one name of a module, remembered."""
        key=(id(m),name)
        if key not in self.members:self.members[key]=self.lookup(m,name,frozenset())
        return self.members[key]
    def follow(self,m,path):
        """🧵️ path() from one module, remembered."""
        key=(id(m),path)
        if key not in self.members:self.members[key]=self.path(m,path)
        return self.members[key]
    def shut(self,m):
        """🔒️ Whether a module exists only under a cfg feature or target."""
        while m:
            if m["shut"] or m["cfg"]=="gated":return True
            m=m["parent"]
        return False
    def start(self,m,path,scope):
        """🚪️ ("at", resolved leading part, names left) or ("skip", why) for a mention."""
        for uses,globs,names in reversed(scope):
            if path[0] in("crate","self","super"):break
            if path[0] in names:return ("skip","local item, variable or generic parameter of that name")
            uses=dict(uses);seen=set()
            while path[0] in uses and path[0] not in seen:
                seen.add(path[0]);path=uses[path[0]]+path[1:]
            if seen:continue
            for glob_path in globs:
                got=self.follow(m,glob_path)
                if got[0]=="mod":
                    found=self.member(got[1],path[0])
                    if found[0] in("mod","item"):return ("at",found,path[1:])
                    if found[0]=="unknown":return ("skip","glob import inside a body that cannot be followed")
                elif got[0]!="item" or any(path[0] in x[0].get("variants",()) for x in got[3]):return ("skip","glob import inside a body that cannot be followed")
        head=path[0];k=1
        if head=="Self":return ("skip","Self")
        if head=="super":
            while k<len(path) and path[k]=="super":k+=1
        elif head!="crate" and self.shaky(m,head):return ("skip","imported or declared in two ways or behind a cfg")
        got=self.follow(m,path[:k])
        if got[0]=="unknown":return ("skip",got[1].split(": ")[0])
        if got[0]=="missing":return ("skip","leading name does not resolve")
        return ("at",got,path[k:])
    def mention(self,m,path,scope):
        """🔍️ None when a mentioned path holds, ("skip", why), or ("miss", name, target file, kind)."""
        got=self.start(m,path,scope)
        if got[0]=="skip":return got
        here,rest=got[1],got[2]
        for i,name in enumerate(rest):
            if here[0]=="mod":
                at=here[1]
                if self.shaky(at,name):return ("skip","imported or declared in two ways or behind a cfg")
                here=self.member(at,name)
                if here[0]=="unknown":return ("skip",here[1].split(": ")[0])
                if here[0]=="missing":
                    if self.shut(at):return ("skip","target behind a cfg feature or target")
                    return ("miss",name,at["file"],"module "+at["name"])
            elif here[0]=="item":
                owner,what,items=here[1],here[2],here[3]
                kinds={x[0]["kind"] for x in items}
                if kinds=={"variant"}:return None
                if kinds!={"enum"}:return ("skip","path through a "+"/".join(sorted(kinds-{"enum"})))
                if any(name in x[0]["variants"] for x in items):return None
                if any(x[0]["unsure"] for x in items):return ("skip","enum body made by a macro")
                if any(x[0]["rewritten"] for x in items):return ("skip","attribute macro on the enum")
                if not camel(name):return ("skip","associated name that a trait or a derive may make")
                if owner["opaque"]:return ("skip","macro calls in the enum's module")
                impls=[x for mod in owner["crate"]["mods"] for x in mod["assoc"]]
                if any(name in names for _,names,_ in impls):return None
                if any(unsure for of,_,unsure in impls if of==what):return ("skip","impl of the enum made by a macro")
                if self.shut(owner) or all(x[0]["cfg"]=="gated" for x in items):return ("skip","target behind a cfg feature or target")
                return ("miss",name,items[0][1],"enum "+what)
            else:return None
        return None
    def variant_of(self,m,path,scope):
        """🎯️ (enum items, enum name) a path to a variant goes through, else None."""
        got=self.start(m,path,scope)
        if got[0]!="at":return None
        here,rest=got[1],got[2]
        for name in rest[:-1]:
            if here[0]!="mod":return None
            here=self.member(here[1],name)
        if not rest or here[0]!="item" or any(x[0]["kind"]!="enum" for x in here[3]):return None
        return here[3],here[2]
    def matching(self,m,found,scope):
        """🧮️ {(enum file, enum name, new variants): wrappers} of the places where one match misses a variant the change adds."""
        named={}
        for _,node in found:
            for chain,path in places(node):
                at=self.variant_of(m,path,scope)
                if not at:continue
                key=(at[0][0][1],at[1])
                if key in self.added and not any(x[0]["open"] for x in at[0]):named.setdefault((key,chain),set()).add(path[-1])
        out={}
        for (key,chain),names in named.items():
            new,old=self.added[key]
            if len(names&old)>=2 and new-names and not any(not guarded and catches(node,chain) for guarded,node in found):out[key+(", ".join(sorted(new-names)),)]=chain
        return out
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
            for found,scope,cfg,f in m["matches"] if self.added else ():
                if only is not None and f not in only:continue
                for file,name,new in self.matching(m,found,scope):
                    if "gated" in(cfg,m["cfg"]) or self.shut(m):self.skip("match behind a cfg feature or target",(f,(name,new)))
                    else:out[(f,f"match on {name} does not name {new}",file)]=("cfg(test) " if "test" in(cfg,m["cfg"]) else "")+f"match [enum {name}]"
            for path,scope,cfg,f in m["mentions"]:
                if only is not None and f not in only:continue
                got=self.mention(m,path,scope)
                if not got:continue
                gate=both(cfg,m["cfg"])
                if got[0]=="skip":self.skip(got[1],(f,path))
                elif gate=="gated" or self.shut(m):self.skip("mention behind a cfg feature or target",(f,path))
                else:out.setdefault((f,got[1],got[2]),("cfg(test) " if gate=="test" else "")+"mention "+"::".join(path)+f"  [{got[3]}]")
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
        """🧲️ Crate targets that mount a file."""
        return [self.crate(*t) for t in self.mounters(p)]

def scan_mounts(text):
    """🔭️ (modules, includes) of one text: a module is (name, path, inner modules or None)."""
    if not DECLARES.search(text):return (),()
    top=[];stack=[(0,top)];incs=[];depth=0;path=None;i=0;n=len(text)
    while True:
        m=SCAN.search(text,i)
        if not m:return top,incs
        i=m.end()
        if m["block"]:
            d=1
            while d and i<n:
                a=text.find("/*",i);b=text.find("*/",i)
                if b<0:i=n;break
                if 0<=a<b:d+=1;i=a+2
                else:d-=1;i=b+2
        elif m["path"] is not None:path=m["path"]
        elif m["inc"] is not None:incs.append(m["inc"])
        elif m["mod"]:
            body=[] if m["end"]=="{" else None
            stack[-1][1].append((m["mod"],path,body));path=None
            if body is not None:depth+=1;stack.append((depth,body))
        elif m["brace"]=="{":depth+=1
        elif m["brace"]=="}":
            if len(stack)>1 and stack[-1][0]==depth:stack.pop()
            depth-=1

def recall():
    """📼️ What earlier runs found each file to declare."""
    try:
        with open(f"{GEN}/rust-names-2-mounts.pickle","rb") as h:return pickle.load(h)
    except Exception:return {}

def remember(world):
    """🖊️ Keeps it for the next run."""
    if not World.learned:return
    os.makedirs(GEN,exist_ok=True);held={**recall(),**world.known}
    with open(f"{GEN}/rust-names-2-mounts.tmp{os.getpid()}","wb") as h:pickle.dump(held,h,4)
    os.replace(h.name,f"{GEN}/rust-names-2-mounts.pickle")

def parser(name):
    """🧰️ A sibling parser by file name, or this one."""
    if name=="rust-names-2":return sys.modules[__name__]
    z=importlib.util.spec_from_file_location(name.replace("-","_"),f"{HERE}/{name}.py");rs=importlib.util.module_from_spec(z);z.loader.exec_module(rs);return rs

def child():
    """🐣️ Judges the targets of one job read from standard input, so that its memory ends with it."""
    job=json.load(sys.stdin);rs=parser(job["parser"]);w=rs.World(job["overlay"]);out=[]
    if job["added"]:w.added={(f,name):(set(new),set(old)) for f,name,new,old in job["added"]}
    for t in job["targets"]:
        c=w.crate(*t)
        out+=[[list(k),v,t] for k,v in w.judge(c).items()]
    json.dump(dict(found=out,skipped={k:len(v) for k,v in w.skipped.items()},rss=resource.getrusage(resource.RUSAGE_SELF).ru_maxrss),sys.stdout)

def spread(name,overlay,targets,added=(),size=100,progress=False):
    """🚚️ ([(key, note, target)], skipped counts, peak bytes of one child) of targets judged in batches, one process at a time."""
    out=[];skipped={};peak=0;targets=list(targets)
    for i in range(0,len(targets),size):
        job=dict(parser=name,overlay=overlay,added=list(added),targets=targets[i:i+size])
        got=subprocess.run([sys.executable,"-I",os.path.abspath(__file__),"--child"],input=json.dumps(job),capture_output=True,text=True)
        if got.returncode:raise RuntimeError(got.stderr[-600:])
        r=json.loads(got.stdout);out+=[(tuple(k),v,tuple(t)) for k,v,t in r["found"]];peak=max(peak,r["rss"])
        for k,v in r["skipped"].items():skipped[k]=skipped.get(k,0)+v
        if progress:print(f"judged {min(i+size,len(targets))} of {len(targets)} targets, {len(out)} findings, {r['rss']>>20} MB",file=sys.stderr,flush=True)
    return out,skipped,peak

def load_cache():
    """💾️ Takes parse records of earlier runs from the ticket's generated folder."""
    try:
        with open(f"{GEN}/rust-names-2-{stamp()}.pickle","rb") as h:World.parsed.update(pickle.load(h))
    except Exception:pass

def save_cache():
    """💽️ Keeps parse records for the next run."""
    os.makedirs(GEN,exist_ok=True)
    with open(f"{GEN}/rust-names-2-{stamp()}.tmp{os.getpid()}","wb") as h:pickle.dump(World.parsed,h,4)
    os.replace(h.name,f"{GEN}/rust-names-2-{stamp()}.pickle")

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

if __name__=="__main__":sys.exit(child() if sys.argv[1:]==["--child"] else main(sys.argv[1:]))
