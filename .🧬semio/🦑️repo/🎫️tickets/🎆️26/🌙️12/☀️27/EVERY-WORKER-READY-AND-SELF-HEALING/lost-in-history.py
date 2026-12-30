"""🕰️ Which set-aside texts of a listing are plain old versions: compares each digest that the store does not hold with the committed versions of the same path that have the same size. Read only. Usage: lost-in-history.py <listing.json> <fromMs> <toMs> <out.tsv>"""
import collections,hashlib,json,os,subprocess,sys,time
r=json.load(open(sys.argv[1]));a,b=int(sys.argv[2]),int(sys.argv[3]);R='/Users/ueli/Documents/semio';V='/Users/Shared/semio-store/v1/blobs/'
W={x['path']:[] for x in r if a<=x['writtenMs']<=b}
for x in r:
    if a<=x['writtenMs']<=b:W[x['path']].append(x)
p=subprocess.Popen(['git','-c','core.quotepath=false','log','--all','--format=C%ct','--raw','--no-abbrev','--no-renames','-m','-z','--since=2026-09-01'],cwd=R,stdout=subprocess.PIPE)
vers=collections.defaultdict(dict);ct=0;buf=b'';meta=None
def tokens(f):
    rest=b''
    while True:
        d=f.read(1<<20)
        if not d:break
        parts=(rest+d).split(b'\0');rest=parts.pop();yield from parts
    if rest:yield rest
for t in tokens(p.stdout):
    if meta is not None:
        q=t.decode('utf-8','replace')
        if q in W and meta!='0'*40:vers[q][meta]=ct
        meta=None;continue
    t=t.strip()
    if t[:1]==b'C' and t[1:11].isdigit():
        ct=int(t[1:11]);t=t[11:].strip()
    if t[:1]==b':':meta=t.split()[3].decode()
p.wait();ids=sorted({i for v in vers.values() for i in v})
o=subprocess.run(['git','cat-file','--batch-check=%(objectname) %(objectsize)'],input='\n'.join(ids),capture_output=True,text=True,cwd=R).stdout;size={l.split()[0]:int(l.split()[1]) for l in o.split('\n') if l and not l.endswith('missing')}
need=set()
for q,xs in W.items():
    s={x['bytes'] for x in xs};need|={i for i in vers.get(q,{}) if size.get(i) in s}
c=subprocess.Popen(['git','cat-file','--batch'],cwd=R,stdin=subprocess.PIPE,stdout=subprocess.PIPE);sha={}
for i in sorted(need):
    c.stdin.write((i+'\n').encode());c.stdin.flush();n=int(c.stdout.readline().split()[2]);sha[i]=hashlib.sha256(c.stdout.read(n)).hexdigest();c.stdout.read(1)
c.stdin.close();out=open(sys.argv[4],'w');out.write('state\tcommitted\twritten\tstamp of the winner\tbytes\tsha256\tround\tpath\n');k=collections.Counter();days=collections.Counter();un=collections.Counter()
T=lambda s:time.strftime('%d %b %H:%M:%S',time.localtime(s))
for q in sorted(W):
    for x in W[q]:
        h=[vers[q][i] for i in vers.get(q,{}) if sha.get(i)==x['sha256']];st='in the store' if os.path.exists(V+x['sha256'][:2]+'/'+x['sha256']) else 'old version in git' if h else 'NOWHERE ELSE, path in git' if q in vers else 'NOWHERE ELSE, path not in git';k[st]+=1
        if h:days[time.strftime('%d %b',time.localtime(max(h)))]+=1
        if st.startswith('NO'):un[time.strftime('%d %b',time.localtime(x['eventMs']/1000))]+=1
        out.write('\t'.join([st,T(max(h)) if h else '',T(x['writtenMs']/1000),T(x['eventMs']/1000),str(x['bytes']),x['sha256'],x['round'],q])+'\n')
print(k.most_common(),'\ncommitted on',days.most_common(12),'\nunique, by stamp of the winner',sorted(un.items(),key=lambda z:-z[1])[:14],'\nversions',len(ids),'read',len(need))
