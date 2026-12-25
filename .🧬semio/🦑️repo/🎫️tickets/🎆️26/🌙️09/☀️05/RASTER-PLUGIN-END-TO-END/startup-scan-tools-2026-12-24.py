import re,sys,pathlib,collections
base=pathlib.Path(sys.argv[1])/'✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor'
files={f:f.read_text() for f in base.parent.rglob('*.rs') if '🧪️tests' not in str(f)}
allsrc='\n'.join(files.values())
consts={}
for m in re.finditer(r'\b(\w+_TOOL_IDS)\s*:\s*(?:&(?:\'static\s*)?\[&(?:\'static\s*)?str\]|\[&str;\s*\d+\])\s*=\s*&?\[(.*?)\]\s*;',allsrc,re.S):
    consts[m[1]]=re.findall(r'"([^"]+)"',m[2])
consts['TOOL_ID']=['export-media:image:out']; consts['TOOL']=['importPngFile']
def resolve(e):
    e=e.strip()
    if e.startswith('&['): return [x for t in e[2:-1].split(',') if t.strip() for x in ([t.strip().strip('"')] if t.strip().startswith('"') else consts[t.strip()])]
    return consts[e.lstrip('&').split('::')[-1]]
regs=re.findall(r'registry\.register\((?:\w+::)*(\w+)::new',(base/'🖥️app/🦀️.rs').read_text())
facs={}; pubs={}
for f,s in files.items():
    for m in re.finditer(r'ArtifactOwnedToolJobFactory\s+for\s+(\w+)',s):
        name=m[1]; body=s[m.end():]
        if name not in regs: continue
        t=re.search(r'const TOOL_IDS\s*:\s*&(?:\'static\s*)?\[&(?:\'static\s*)?str\]\s*=\s*([^;]+);',body)
        facs[name]=resolve(t[1])
        p=re.search(r'const PUBLICATION_CONTRACTS\s*:[^=]*=\s*([^;]+);',body)[1].strip()
        if p.startswith('&['):
            pubs[name]=[consts.get(x,[x.strip('"')])[0] for x in re.findall(r'(?:tool_id:\s*|download\()("[^"]+"|\w+)',p)]
        else:
            d=re.search(r'\b'+p.split('::')[-1]+r'\s*:[^=]*=\s*&\[(.*?)\n\];',allsrc,re.S)[1]
            pubs[name]=[x for x in re.findall(r'(?:tool_id:\s*|\w+\()"([^"]+)"',d)]
union=[]
print('registered',regs)
for r in regs:
    if r not in facs: print('NO IMPL',r); continue
    union+=facs[r]
    if sorted(facs[r])!=sorted(pubs[r]): print('PUBLICATION mismatch',r,'missing',set(facs[r])-set(pubs[r]),'extra',set(pubs[r])-set(facs[r]),[k for k,v in collections.Counter(pubs[r]).items() if v>1])
print('factory tools',len(union),'dup',[k for k,v in collections.Counter(union).items() if v>1])
proofs=[];byfac={}
for f,s in files.items():
    for m in re.finditer(r'bounded_first_step_tool_proofs!\s*\{(.*?)\n\s*\}\s*\n\s*\}',s,re.S):
        b=m[1]; fac=re.search(r'factory:\s*"(\w+)"',b)[1]
        i=b.index('tools:'); t=b[i+6:]
        ids=re.findall(r'"([^"]+)"\s*=>',t) if t.lstrip().startswith('{') else re.findall(r'"([^"]+)"',t[:t.index(']')])
        byfac.setdefault(fac,[]).extend(ids); proofs+=ids
print('proof factories',{k:len(v) for k,v in byfac.items()})
for k,v in byfac.items():
    if k in facs and set(v)!=set(facs[k]): print('PROOF!=FACTORY',k,'proof-only',set(v)-set(facs[k]),'factory-only',set(facs[k])-set(v))
cmds=pathlib.Path(sys.argv[2]).read_text().split()
enum=re.findall(r'^\s*"(\w+)" as "([\w-]+)"',(base/'🎮️commands/🦀️.rs').read_text(),re.M)
ids=[a for a,b in enum]; print('enum',len(ids),'dupid',[k for k,v in collections.Counter(ids).items() if v>1],'dupwire',[k for k,v in collections.Counter(b for a,b in enum).items() if v>1])
window={'setCamera','setCameraZoom','setCompositeViewport','setSelectionMerge'}
print('enum not in manifest',set(ids)-set(cmds)-window,'manifest not in enum',set(cmds)-set(ids))
print('proofs',len(proofs),'dup',[k for k,v in collections.Counter(proofs).items() if v>1])
exp=set(ids)&(set(cmds)|window)
print('cmd without proof',exp-set(proofs),'proof without cmd',set(proofs)-exp)
