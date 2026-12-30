"""🧳️ Which set-aside texts of a listing (lost-window.py) exist nowhere else: compares each digest with the blobs of the hub's store and with the live file at its path, and looks whether a journal names it, because the emergency clean-up of a machine takes a round older than two days as soon as a journal names its digest. Read only. Usage: lost-only-there.py <listing.json> <fromMs> <toMs> <out.tsv>"""
import collections,glob,hashlib,json,os,re,sys,time
r=json.load(open(sys.argv[1]));a,b=int(sys.argv[2]),int(sys.argv[3]);R='/Users/ueli/Documents/semio/';V='/Users/Shared/semio-store/v1/'
W=[x for x in r if a<=x['writtenMs']<=b]
blob=lambda s:os.path.exists(V+'blobs/'+s[:2]+'/'+s)
miss=[x for x in W if not blob(x['sha256'])];want={x['sha256'].encode() for x in miss};named=collections.defaultdict(set);pat=re.compile(rb'(?<![0-9a-f])[0-9a-f]{64}(?![0-9a-f])')
n=0
for f in glob.glob(V+'origins/*/segments/*'):
    o=f.split('/origins/')[1].split('/')[0]
    with open(f,'rb') as h:
        for l in h:
            n+=1
            for t in pat.findall(l):
                if t in want:named[t.decode()].add(o)
def live(p):
    try:return hashlib.sha256(open(R+p,'rb').read()).hexdigest()
    except OSError:return None
out=open(sys.argv[4],'w');out.write('written\tstate\tbytes\tsha256\torigin of the text that won\tlive\tpath\n');c=collections.Counter();top=collections.Counter();size=0
for x in sorted(W,key=lambda x:x['path']):
    s=x['sha256'];st='in the store' if blob(s) else 'ONLY THERE, journal names it' if s in named else 'ONLY THERE';L=live(x['path']);lv='same' if L==s else 'absent' if L is None else 'other'
    c[(st,lv)]+=1
    if st!='in the store':top['/'.join(x['path'].split('/')[:5])]+=1;size+=x['bytes'] or 0
    out.write('\t'.join([time.strftime('%d %b %H:%M:%S',time.localtime(x['writtenMs']/1000)),st,str(x['bytes']),s,str(x['origin']),lv,x['path']])+'\n')
print('window',len(W),'journal lines',n);[print(k,v) for k,v in c.most_common()];print('bytes only there',size);[print(v,k) for k,v in top.most_common(25)]
