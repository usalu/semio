import re,os,json
P='✏️s/🔌️plugins/🖨️raster'
S=P+'/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any'
t=open(S+'/🧬️schema/📢️fault-notices/🦀️.rs',encoding='utf-8').read()
declared=set(re.findall(r'\(\s*"([^"]+)",\s*LocalizedLabel::',t))
fx=json.load(open(S+'/🧪️tests/🧫️fixtures/📢️fault-notices/🔣️.json'))
def code(i):
    w=re.split(r'[.\-]',i)
    if len(w)<3 or not all(x and all(c.islower() or c.isdigit() for c in x) for x in w): return None
    n=0; out=''
    for c in i:
        if c in '.-': n+=1; out+='.' if n<=2 else c
        else: out+=c
    return out
found={}
for d,ds,fs in os.walk(P):
    ds[:]=[x for x in ds if x not in('target','🧪️tests','📢️fault-notices')]
    for f in fs:
        if f.endswith('.rs'):
            c=open(os.path.join(d,f),encoding='utf-8').read()
            c=re.split(r'#\[cfg\(test\)\]\s*mod\s+\w+\s*\{',c)[0]
            for v in re.findall(r'"((?:raster|mutation\.apply)[.\-][a-z0-9.\-]+)"',c):
                if code(v): found.setdefault(v,os.path.relpath(os.path.join(d,f),S))
internal=lambda v:v in fx['internal'] or v.startswith(tuple(fx['internalPrefixes']))
bad={v:p for v,p in found.items() if not(v in declared or code(v) in declared or internal(v) or v in fx['notFault'])}
written={code(v) for v in found}
print('raised',len(found),'translated',sum(v not in declared and code(v) in declared for v in found),'without a text',len(bad))
for v,p in sorted(bad.items()): print('  ',v,code(v),p[-80:])
print('declared never raised',sorted(c for c in declared-written if c!=fx['internalNotice']))
