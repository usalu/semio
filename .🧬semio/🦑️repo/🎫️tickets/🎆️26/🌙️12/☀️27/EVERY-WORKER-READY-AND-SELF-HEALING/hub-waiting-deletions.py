"""🧾️ Which files the shared record still has although they are gone on the hub: the deletions of the hub that did not go out, from the newest whole snapshot of the store and every journal line after it; single git objects are left out. Reads only, takes some minutes. Usage: hub-waiting-deletions.py <out.tsv>"""
import collections,glob,json,os,re,sys,time
R='/Users/ueli/Documents/semio/';S='/Users/Shared/semio-store/v1/origins/';H={};N=max((f for f in glob.glob('/Users/Shared/semio-store/v1/snapshots/*/*.json') if '/._' not in f),key=lambda f:int(os.path.basename(f).split('-')[0]));base=int(os.path.basename(N).split('-')[0])
ROW=re.compile(r'"((?:[^"\\\\]|\\\\.)*)":\{"hlc":"([^"]+)","operation":"(put|delete|link)"(?:,"sha256":"[^"]*","bytes":(\d+))?[^}]*\}')
with open(N,encoding='utf8') as h:
    rest=''
    while True:
        part=h.read(1<<24)
        if not part:break
        rest+=part;at=0
        for m in ROW.finditer(rest):
            at=m.end()
            if m[1].startswith('.git/objects/') and not m[1].startswith('.git/objects/pack/'):continue
            H[json.loads('"'+m[1]+'"') if '\\' in m[1] else m[1]]=(m[2],m[2].split('-',2)[-1],m[3],int(m[4] or 0))
        rest=rest[at:]
print('snapshot',os.path.basename(N),time.strftime('%d.%m %H:%M',time.localtime(base/1000)),'paths',len(H),flush=True)
for f in glob.glob(S+'*/segments/*.jsonl'):
    if '/._' in f or os.path.getmtime(f)*1000<base:continue
    o=f.split('/')[-3]
    with open(f,errors='replace') as h:
        for l in h:
            try:d=json.loads(l)
            except ValueError:continue
            p=d.get('path')
            if not p or 'operation' not in d or p.startswith('.git/objects/') and not p.startswith('.git/objects/pack/'):continue
            k=d['hlc'];x=H.get(p)
            if x is None or k>x[0]:H[p]=(k,o,d['operation'],d.get('bytes') or 0)
def group(p):
    if p.startswith('.git/objects/pack/'):return '1 git packs'
    if p.startswith('.git/objects/'):return '2 single git objects'
    if p.startswith('.git/') or p.startswith('.cache/'):return '3 other git and cache'
    if p.startswith('d/') and p.endswith('.diff'):return '4 d/*.diff'
    if '🎫️tickets' in p:return '5 ticket files'
    if '🛍️products/🦑️repo' in p or '🏃️process' in p:return '6 fleet code'
    return '7 other source'
G=collections.defaultdict(lambda:[0,0]);rows=[]
for p,(k,o,op,b) in H.items():
    if op=='put' and not os.path.lexists(R+p):g=group(p);G[g][0]+=1;G[g][1]+=b;rows.append((g,b,time.strftime('%d.%m %H:%M',time.localtime(int(k.split('-')[0])/1000)),o,p))
rows.sort(key=lambda r:(r[0],-r[1]))
with open(sys.argv[1],'w') as h:
    for r in rows:h.write('\t'.join(map(str,r))+'\n')
print('paths in the journals',len(H),'| missing on the hub',len(rows));[print(g,n,f'{b/2**30:.2f} GiB') for g,(n,b) in sorted(G.items())]
