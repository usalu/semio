"""Small Rust source helpers: masking, items, use trees."""
import re

def mask(s, keep_strings=False):
    """Blank comments, strings and chars, preserving length and newlines."""
    out=list(s); i=0; n=len(s)
    def blank(a,b):
        for k in range(a,b):
            if out[k]!='\n': out[k]=' '
    while i<n:
        c=s[i]
        if s.startswith('//',i):
            j=s.find('\n',i); j=n if j<0 else j; blank(i,j); i=j
        elif s.startswith('/*',i):
            d=1; j=i+2
            while j<n and d:
                if s.startswith('/*',j): d+=1; j+=2
                elif s.startswith('*/',j): d-=1; j+=2
                else: j+=1
            blank(i,j); i=j
        elif c in 'rb' and (i==0 or not (s[i-1].isalnum() or s[i-1]=='_')) and re.match(r'b?r#*"|b"',s[i:i+12]):
            m=re.match(r'b?r(#*)"',s[i:i+12])
            if m:
                end='"'+m.group(1); j=s.find(end,i+m.end()); j=n if j<0 else j+len(end)
            else:
                j=i+2
                while j<n and s[j]!='"': j+=2 if s[j]=='\\' else 1
                j+=1
            if not keep_strings: blank(i+1,j-1)
            i=j
        elif c=='"':
            j=i+1
            while j<n and s[j]!='"': j+=2 if s[j]=='\\' else 1
            if not keep_strings: blank(i+1,j)
            i=j+1
        elif c=="'":
            m=re.match(r"'(\\x[0-9a-fA-F]{2}|\\u\{[0-9a-fA-F]+\}|\\.|[^\\'\n])'",s[i:i+14])
            if m: blank(i+1,i+m.end()-1); i+=m.end()
            else: i+=1
        else: i+=1
    return ''.join(out)

def depth_at(m, pos):
    return m.count('{',0,pos)-m.count('}',0,pos)

def item_span(s, kind_re, name):
    """Span (start,end) of the top-level item, with its attributes and comments."""
    m=mask(s)
    if kind_re=='impl':
        rx=r'(?m)^impl(<[^>]*>)?\s+%s\b'%name
    else:
        rx=r'(?m)^(pub(\([^)]*\))?\s+)?(async\s+)?(const\s+)?%s\s+%s\b'%(kind_re,name)
    hits=[h for h in re.finditer(rx,m) if depth_at(m,h.start())==0]
    if len(hits)!=1: raise KeyError(f'{kind_re} {name}: {len(hits)} hits')
    start=hits[0].start()
    # attributes / doc comments
    lines_start=start
    while lines_start>0:
        prev=s.rfind('\n',0,lines_start-1)+1
        t=s[prev:lines_start].strip()
        if t.startswith('#[') or (t.startswith('//') and not t.startswith(('//#','//!'))): lines_start=prev
        else: break
    d=0; j=hits[0].end(); semi_only=kind_re in('const','static','type')
    while j<len(m):
        c=m[j]
        if c in '([': d+=1
        elif c in ')]': d-=1
        elif c=='{':
            if d==0 and not semi_only:
                k=j; b=0
                while True:
                    if m[k]=='{': b+=1
                    elif m[k]=='}':
                        b-=1
                        if b==0: break
                    k+=1
                j=k+1; break
            d+=1
        elif c=='}': d-=1
        elif c==';' and d==0: j+=1; break
        j+=1
    if j<len(s) and s[j]=='\n': j+=1
    return lines_start,j

def take(s, items):
    """Cut items [(kind,name)] from s. Returns (rest, [texts])."""
    spans=[]
    for kind,name in items:
        spans.append(item_span(s,kind,name))
    texts=[s[a:b] for a,b in spans]
    for a,b in sorted(spans,reverse=True):
        # swallow one blank line
        if s[b:b+1]=='\n' and s[a-2:a]=='\n\n': b+=1
        s=s[:a]+s[b:]
    return s,texts

# ---- use trees
def split_top(t):
    out=[];d=0;cur=''
    for c in t:
        if c=='{': d+=1
        if c=='}': d-=1
        if c==',' and d==0: out.append(cur); cur=''
        else: cur+=c
    out.append(cur)
    return [x.strip() for x in out if x.strip()]

def leaves(tree, prefix=()):
    """[(segments, alias)]"""
    tree=tree.strip()
    b=tree.find('{')
    if b>=0:
        head=[x.strip() for x in tree[:b].strip().rstrip(':').split('::') if x.strip()]
        inner=tree[b+1:tree.rfind('}')]
        res=[]
        for part in split_top(inner): res+=leaves(part,prefix+tuple(head))
        return res
    alias=None
    am=re.match(r'(.*?)\s+as\s+([A-Za-z_0-9]+)$',tree,re.S)
    if am: tree,alias=am.group(1).strip(),am.group(2)
    segs=prefix+tuple(x.strip() for x in tree.split('::') if x.strip())
    return [(segs,alias)]

USE_RE=re.compile(r'(?m)^([ \t]*)((?:#\[[^\]\n]*\]\s*)*)(pub(?:\([a-z]+\))?\s+)?use\s+')

def uses(s):
    """[(start,end,indent,attrs,vis,tree)]"""
    m=mask(s); out=[]
    for h in USE_RE.finditer(m):
        j=m.find(';',h.end())
        a=h.start()
        out.append((a,j+1,h.group(1),s[a+len(h.group(1)):a+len(h.group(1))+len(h.group(2))],s[h.start(3):h.end(3)] if h.group(3) else '',s[h.end():j]))
    return out

def render(indent,attrs,vis,items):
    """items: [(segments, alias)] -> use statements grouped by parent."""
    groups={}
    for segs,alias in items:
        if segs[-1]=='self' and len(segs)>1:
            groups.setdefault(segs[:-1],[]).append(('self',alias)); continue
        groups.setdefault(segs[:-1],[]).append((segs[-1],alias))
    out=[]
    for parent,names in groups.items():
        rn=[n+(f' as {a}' if a and a!=n else '') for n,a in names]
        p='::'.join(parent)
        if len(rn)==1:
            body = p if rn[0]=='self' else (f'{p}::{rn[0]}' if p else rn[0])
        else: body=f'{p}::{{{", ".join(rn)}}}' if p else '{'+', '.join(rn)+'}'
        out.append(f'{indent}{attrs}{vis}use {body};')
    return '\n'.join(out)
