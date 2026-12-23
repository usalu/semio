"""🕸️ For every prepared stage: bases against live and against the other stages' outputs, and every named relative import of its files resolved on live plus that stage (and its declared predecessors) alone."""
import os,json,hashlib,re
D=os.path.expanduser('~/.local/share/semio/cache-hits'); R='/Users/ueli/Documents/semio/'
h=lambda p: hashlib.sha256(open(p,'rb').read()).hexdigest() if os.path.exists(p) else None
names=['landfix','landsignal','landdryrun','compress','leases2','spoolpin','unitkey','cutoff']
stages={n:json.load(open(f'{D}/stage-{n}/stage.json')) for n in names}
trees={n:{os.path.relpath(os.path.join(r,f),f'{D}/stage-{n}/tree'):os.path.join(r,f) for r,_,fs in os.walk(f'{D}/stage-{n}/tree') for f in fs} for n in names}
needs={n:set() for n in names}
for n in names:
    for path,base in stages[n]['bases'].items():
        if base==h(R+path): continue
        owner=[m for m in names if path in trees[m] and h(trees[m][path])==base]
        if owner: needs[n].add(owner[0])
        else: print('STALE',n,path.split('📚️library/')[-1])
pattern=re.compile(r'(?:import|export)\s*(?:type\s*)?\{([^}]*)\}\s*from\s*"(\.[^"]+)"|const\s*\{([^}]*)\}\s*=\s*await import\("(\.[^"]+)"\)')
def missing(n,have):
    out=[]
    view={}
    for m in have: view.update(trees[m])
    view.update(trees[n])
    for path,file in trees[n].items():
        if not path.endswith('.ts'): continue
        for a,b,c,d in pattern.findall(open(file).read()):
            target=os.path.normpath(os.path.join(os.path.dirname(path),b or d)); real=view.get(target,R+target)
            if not os.path.exists(real): out.append((path,target,'file')); continue
            if not target.endswith('.ts'): continue
            text=open(real).read()
            for item in (a or c).split(','):
                name=item.strip().removeprefix('type ').split(' as ')[0].split(':')[0].strip()
                if name and not re.search(r'export[^\n]*\b'+re.escape(name)+r'\b',text): out.append((path,target,name))
    return out
def closure(n): return set().union(*[{m}|closure(m) for m in needs[n]]) if needs[n] else set()
for n in names:
    gaps=missing(n,closure(n))
    for path,target,name in gaps:
        giver=[m for m in names if target in trees[m] and m!=n]
        print('IMPORT',n,'needs',name,'of',target.split('📚️library/')[-1],'from',giver)
        if giver: needs[n].add(giver[0])
for n in names: print(f'{n:11}',len(trees[n]),'files; after:',sorted(closure(n)) or '-')
