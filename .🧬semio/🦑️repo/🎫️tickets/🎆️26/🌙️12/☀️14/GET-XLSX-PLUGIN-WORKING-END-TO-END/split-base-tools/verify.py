"""Mini name resolver over the original and the split sources: unresolved or private paths, names that lost sight."""
import os,re,sys,json,collections
sys.path.insert(0,os.path.dirname(os.path.abspath(__file__)))
from rust import *
Z='/private/tmp/claude-501/s/738254330466/scratchpad'; ROOT='/Users/ueli/Documents/semio'; I=os.environ.get('SPLIT_I',Z+'/integration-7/tree'); OUT=os.environ.get('SPLIT_OUT',Z+'/split-base')+'/tree'
X='✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx'; B=X+'/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base'; E=B+'/✏️editor'
P='semio_s_artifact_stdio_xlsx_base'
def path_of(p,new):
    for base in ([OUT] if new else [])+[I,ROOT]:
        if os.path.exists(base+'/'+p): return base+'/'+p
    return None
def read(p,new): return open(path_of(p,new),encoding='utf-8').read().replace('\r\n','\n')

class Mod:
    def __init__(s,name,parent,pub,file,test):
        s.name,s.parent,s.pub,s.file,s.test=name,parent,pub,file,test
        s.items={}; s.uses={}; s.globs=[]; s.mods={}; s.body=''
    def chain(s): return (s.parent.chain()+[s]) if s.parent else [s]
    def path(s): return '::'.join(m.name for m in s.chain())

def parse(mod,text,file,new,allmods):
    """Fills mod from the text of one module body."""
    m=mask(text,keep_strings=True); mm=mask(text)
    allmods.append(mod)
    spans=[]
    for h in re.finditer(r'(?m)^[ \t]*((?:#\[[^\n]*\]\s*\n[ \t]*)*)(pub(?:\([a-z]+\))?\s+)?mod\s+([a-z_0-9]+)\s*([;{])',m):
        if depth_at(mm,h.start())!=0: continue
        attrs,pub,name=h.group(1),bool(h.group(2)),h.group(3)
        test='cfg(test)' in attrs
        pm=re.search(r'#\[path\s*=\s*"([^"]+)"\]',attrs)
        child=Mod(name,mod,pub,file,mod.test or test); mod.mods[name]=child
        if h.group(4)=='{':
            k=h.end()-1; b=0
            while True:
                if mm[k]=='{': b+=1
                elif mm[k]=='}':
                    b-=1
                    if not b: break
                k+=1
            spans.append((h.start(),k+1)); parse(child,text[h.end():k],file,new,allmods)
        else:
            d=os.path.dirname(file)
            if pm: cf=os.path.normpath(os.path.join(d,pm.group(1)))
            else:
                cf=d+'/'+name+'.rs'
                if not path_of(cf,new): cf=d+'/'+name+'/mod.rs'
            spans.append((h.start(),h.end()))
            if path_of(cf,new): child.file=cf; parse(child,read(cf,new),cf,new,allmods)
    own=text
    for a,b in sorted(spans,reverse=True): own=own[:a]+re.sub(r'[^\n]',' ',own[a:b])+own[b:]
    mod.body=own
    om=mask(own)
    for h in re.finditer(r'(?m)^[ \t]*(pub(?:\([a-z]+\))?\s+)?(?:async\s+)?(?:unsafe\s+)?(?:const\s+(?=fn))?(fn|struct|enum|trait|const|static|type)\s+([A-Za-z_0-9]+)',om):
        if depth_at(om,h.start())==0: mod.items[h.group(3)]=bool(h.group(1))
    # macro-declared items
    for h in re.finditer(r'app_labels!\s*\{[^{]*?pub struct (\w+)',om): mod.items[h.group(1)]=True
    for h in re.finditer(r'transient_root!\s*\{\s*state:\s*\w+,\s*mutation:\s*(\w+),\s*diff:\s*(\w+)',om): mod.items[h.group(1)]=mod.items[h.group(2)]=True
    for h in re.finditer(r'window_transient_owners!\s*\{.*?windows:\s*\{(.*?)\}',om,re.S):
        for o in re.findall(r'(\w+)\s*=>',h.group(1)): mod.items[o]=True
        mod.items['register']=True
    for a,b,ind,attrs,vis,tree in uses(own):
        if depth_at(om,a)!=0: continue
        for segs,alias in leaves(tree):
            if segs[-1]=='*': mod.globs.append((segs[:-1],bool(vis))); continue
            if segs[-1]=='self': segs=segs[:-1]
            mod.uses[alias or segs[-1]]=(segs,bool(vis))

MINE=['cell_value','cell_entry','cell_edit','clipboard','fill','delimited','grid_window','data_panels','annotations','rules','drawing_panels','sheets','print','sheet_panels']
FOLDER={'cell_value':'🔡️cell-value','cell_entry':'📝️cell-entry','cell_edit':'✒️cell-edit','clipboard':'📋️clipboard','fill':'🖌️fill','delimited':'📑️delimited','grid_window':'🪟️grid-window','data_panels':'🗃️data/🎛️panels','annotations':'📌️annotate','rules':'🚦️rules','drawing_panels':'🖼️drawings','sheets':'🗂️sheets','print':'🖨️print','sheet_panels':'🗂️sheets/🎛️panels'}
def build(new):
    crates={}; allm=[]
    names={P:B+'/📦️packages/🦀️rust/🦀️.rs'}
    if new:
        for k in MINE: names[P+'_'+k]=E+'/'+FOLDER[k]+'/🦀️.rs'
    for name,f in names.items():
        r=Mod(name,None,True,f,False); parse(r,read(f,new),f,new,allm); crates[name]=r
    return crates,allm

def lookup(crates,mod,segs,seen=frozenset(),from_mod=None):
    """Resolve a path written in mod. Returns ('mod',Mod) | ('item',Mod,name) | ('ext',) | ('err',why)."""
    head=segs[0]; rest=segs[1:]; frm=from_mod or mod
    if head=='crate': cur=mod.chain()[0]
    elif head=='super':
        cur=mod.parent
        while rest and rest[0]=='super': cur=cur.parent if cur else None; rest=rest[1:]
        if cur is None: return ('err','above the crate root')
    elif head=='self': cur=mod
    elif head in crates: cur=crates[head]
    elif head in mod.mods: cur=mod.mods[head]
    elif head in mod.uses:
        if (mod,head) in seen: return ('ext',)
        r=lookup(crates,mod,mod.uses[head][0],seen|{(mod,head)},frm)
        if r[0]!='mod': return ('ext',) if not rest else (r if r[0]!='item' else ('ext',))
        cur=r[1]
    else: return ('ext',)
    for i,s in enumerate(rest):
        r=member(crates,cur,s,frm,seen)
        if r is None: return ('err',f'no {s} in {cur.path()}')
        if r=='private': return ('err',f'{s} in {cur.path()} is private')
        if r[0]=='mod': cur=r[1]; continue
        return r
    return ('mod',cur)

def visible(target,pub,frm):
    return pub or target in frm.chain()
def member(crates,cur,name,frm,seen):
    if name in cur.mods:
        c=cur.mods[name]; return ('mod',c) if visible(cur,c.pub,frm) else 'private'
    if name in cur.items: return ('item',cur,name) if visible(cur,cur.items[name],frm) else 'private'
    if name in cur.uses:
        segs,pub=cur.uses[name]
        if not visible(cur,pub,frm): return 'private'
        if (cur,name) in seen: return ('ext',)
        r=lookup(crates,cur,segs,seen|{(cur,name)},cur)
        return r if r[0]!='err' else None
    found=None
    for segs,pub in cur.globs:
        if not visible(cur,pub,frm): continue
        if ('*',cur,segs) in seen: continue
        r=lookup(crates,cur,segs,seen|{('*',cur,segs)},cur)
        if r[0]=='mod':
            m=member(crates,r[1],name,cur,seen|{('*',cur,segs)})
            if m not in (None,'private'): return m
        elif r[0]=='ext': found=('ext',)
    return found

def names_in_scope(crates,mod,frm=None,seen=frozenset()):
    frm=frm or mod; out=set()
    for n in mod.mods:
        if visible(mod,mod.mods[n].pub,frm): out.add(n)
    out|={n for n,p in mod.items.items() if visible(mod,p,frm)}
    out|={n for n,(s,p) in mod.uses.items() if visible(mod,p,frm)}
    for segs,pub in mod.globs:
        if not visible(mod,pub,frm) or (mod,segs) in seen: continue
        r=lookup(crates,mod,segs)
        if r[0]=='mod': out|=names_in_scope(crates,r[1],mod,seen|{(mod,segs)})
    return out

new_crates,new_mods=build(True)
old_crates,old_mods=build(False)
problems=[]
def short(f): return f.replace(E+'/','').replace(X+'/','X/')
PATH=re.compile(r'(?<![A-Za-z0-9_:$.])(crate|super|self|%s[a-z_]*|[a-z_][a-z_0-9]*)((?:::(?:[A-Za-z_0-9]+))+)'%P)
def blank_uses(body):
    m=mask(body)
    for a,b,*_ in reversed(uses(body)): m=m[:a]+re.sub(r'[^\n]',' ',m[a:b])+m[b:]
    return m
def inline_spans(mm):
    return []
def check(crates,mods,label,report):
    for mod in mods:
        for name,(segs,pub) in mod.uses.items():
            r=lookup(crates,mod,segs)
            if r[0]=='err': report.append(f'{short(mod.file)} [{mod.path()}] use {"::".join(segs)}: {r[1]}')
        for segs,pub in mod.globs:
            r=lookup(crates,mod,segs)
            if r[0]=='err': report.append(f'{short(mod.file)} [{mod.path()}] use {"::".join(segs)}::*: {r[1]}')
        code=blank_uses(mod.body)
        for h in PATH.finditer(code):
            segs=(h.group(1),)+tuple(h.group(2).strip(':').split('::'))
            r=lookup(crates,mod,segs)
            if r[0]=='err': report.append(f'{short(mod.file)} [{mod.path()}] {"::".join(segs)}: {r[1]}')
before=[]; after=[]
check(old_crates,old_mods,'old',before)
check(new_crates,new_mods,'new',after)
strip=lambda l: {re.sub(r' \[[^\]]*\]','',x) for x in l}
print('## paths: unresolved after the split (not already so before)')
for x in sorted(strip(after)-strip(before)): print(' ',x)

# names that a file could see before and reads but cannot see now
universe=set()
for m in old_mods: universe|=set(m.items)|set(m.uses)|set(m.mods)
def by_file(crates,mods):
    d=collections.defaultdict(list)
    for m in mods: d[m.file].append(m)
    return d
od=by_file(old_crates,old_mods); nd=by_file(new_crates,new_mods)
def reads(mod):
    code=blank_uses(mod.body); out={}
    for h in re.finditer(r'(?<![A-Za-z0-9_$\'])[A-Za-z_][A-Za-z_0-9]*',code):
        n=h.group(0)
        if n not in universe: continue
        if not (n!=n.lower() or '_' in n or code[h.end():h.end()+2]=='::'): continue
        before=code[max(0,h.start()-2):h.start()]
        if before.endswith('.') and not before.endswith('..'): continue
        if before=='::': continue
        after=code[h.end():h.end()+2]
        if after.startswith(':') and after!='::': continue
        if code[max(0,h.start()-4):h.start()].endswith(('mod ','fn ')): continue
        out.setdefault(n,h.start())
    return out
print('## names: visible before, not now')
moved_files={}
for m in new_mods:
    o=[x for x in od.get(m.file,[]) ]
    if m.file in od:
        seen_old=set()
        for x in od[m.file]: seen_old|=names_in_scope(old_crates,x)
    else:
        seen_old=universe
    missing=set(reads(m))&seen_old - names_in_scope(new_crates,m)
    if missing: print(' ',short(m.file),'['+m.path().replace(P+'_','')+']',sorted(missing))

print('## consumers: paths into the split crates that do not resolve (or did not)')
covered={m.file for m in new_mods}
def consumers():
    seen=set()
    for base in (ROOT,I,OUT):
        for top in (X,'🌎️hub/🧩️compositions/🗄️stdio'):
            for d,ds,ns in os.walk(base+'/'+top):
                ds[:]=[x for x in ds if x not in('target','node_modules','🗑️generated')]
                seen|={os.path.relpath(d+'/'+n,base) for n in ns if n.endswith('.rs')}
    return sorted(seen)
def externals(crates,new):
    bad=set()
    for f in consumers():
        if new and f in covered: continue
        if not path_of(f,new): continue
        text=read(f,new)
        if P not in text: continue
        m=Mod('ext',None,True,f,False); m.body=text
        for a,b,ind,attrs,vis,tree in uses(text):
            for segs,alias in leaves(tree):
                if segs[-1]=='self': segs=segs[:-1]
                if not segs[0].startswith(P) or segs[0] not in crates and not segs[0].startswith(P+'_'): continue
                if segs[0] in crates:
                    r=lookup(crates,m,segs[:-1] if segs[-1]=='*' else segs)
                    if r[0]=='err': bad.add(f'{short(f)} use {"::".join(segs)}: {r[1]}')
                if segs[0]==P: m.uses[alias or segs[-1]]=(segs,False)
        for h in PATH.finditer(blank_uses(text)):
            segs=(h.group(1),)+tuple(h.group(2).strip(':').split('::'))
            if segs[0] in crates or (segs[0] in m.uses):
                r=lookup(crates,m,segs)
                if r[0]=='err': bad.add(f'{short(f)} {"::".join(segs)}: {r[1]}')
    return bad
for x in sorted(externals(new_crates,True)-externals(old_crates,False)): print(' ',x)
