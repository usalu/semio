import glob,hashlib,itertools,json,os
R='/Users/ueli/Documents/semio/';C=R+'.🧬semio/🦑️repo/⚡️cache/implementation/'
T=R+'.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️27/FAST-LANDINGS-AND-TESTS/lifting-2026-12-29/'
m16=json.load(open(T+'alarm-g1-m16.json'))['entries']
rec=lambda n,g:json.loads(open(glob.glob(C+n+'*/'+g+'*[0-9a-f].json')[0],'rb').read()) if g else None
NAT='📦️dependencies/🏗️native/🟦️.ts';WAS='🛠️tools/🕸️wasm/🟦️.ts';REG='🎛️commands/🗂️registry/🔣️.json'
live={}
base=rec('a5bdbc72','8ffe3e84e92b');old=rec('a5bdbc72','1c0852e09fa5')
opts={}
for r in base['files']:
    for k in (NAT,WAS,REG):
        if r['path'].endswith(k):
            b=open(R+r['path'],'rb').read();v={(r['sha256'],r['size']),(hashlib.sha256(b).hexdigest(),len(b))}
            o=next(x for x in old['files'] if x['path']==r['path']);v.add((o['sha256'],o['size']));opts[r['path']]=sorted(v)
print({k[-30:]:[(a[:8],s) for a,s in v] for k,v in opts.items()})
def digest(j,pick):
    f=[{**r,'sha256':pick[r['path']][0],'size':pick[r['path']][1]} if r['path'] in pick else r for r in j['files']]
    return hashlib.sha256(json.dumps({**j,'files':f},ensure_ascii=False,separators=(',',':')).encode()).hexdigest()
want=m16[next(n for n in m16 if n.startswith('a5bdbc72'))]['digest'];hit=None
for combo in itertools.product(*opts.values()):
    p=dict(zip(opts,combo));d=digest(base,p)
    if d==want:hit=p;print('HIT',{k[-30:]:v[0][:12] for k,v in p.items()})
print('want',want[:12],'hit',bool(hit))
if hit:
    for n in sorted(m16):
        if not glob.glob(C+n):continue
        g=json.load(open(C+n+'/current.json'))['digest'];j=json.load(open(C+n+'/'+g+'.json'));d=digest(j,{k:v for k,v in hit.items()});print(n[:8],m16[n]['digest'][:12],'recomputed',d[:12],'SAME' if d==m16[n]['digest'] else ('same as hub' if m16[n]['digest']==g else 'DIFFERENT'))
