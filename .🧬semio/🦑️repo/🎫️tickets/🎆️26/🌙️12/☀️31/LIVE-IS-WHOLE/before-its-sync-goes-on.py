"""🚦️ For Macs whose sync is off: which texts written there and never sent stand over a path that live has in another text, so that somebody must decide before the sync goes on; which are new files that may simply go; and which the record could not secure, so that their text is unknown here. Works on worker-readiness' record, the store's journals and live; asks no Mac and opens no unsent text. Usage, from the checkout root: python3 -I before-its-sync-goes-on.py <mac,mac…> <since, YYYY-MM-DDTHH:MM> <out folder>"""
import collections,glob,hashlib,json,os,sys,time
macs,since,out=sys.argv[1].split(','),time.mktime(time.strptime(sys.argv[2],'%Y-%m-%dT%H:%M')),sys.argv[3];R=os.path.expanduser('~/.local/share/semio/own-texts-record/');W='/Users/Shared/semio-store/v1/';A={};want=set();os.makedirs(out,exist_ok=True)
for m in macs:
    if not os.path.isfile(R+m+'.tsv'):print(m,'NO RECORD');continue
    T=A[m]={}
    for l in open(R+m+'.tsv',encoding='utf8',errors='replace'):
        c=l.rstrip('\n').split('\t')
        if len(c)<4:continue
        try:t=time.mktime(time.strptime(c[2],'%d.%m.%Y %H:%M:%S'))
        except ValueError:continue
        if t>=since and (c[0] not in T or t>T[c[0]][0]):T[c[0]]=(t,c[1],c[3],c[4] if len(c)>4 else '')
    want|=set(T)
sent=collections.defaultdict(list)
for f in glob.glob(W+'origins/*/segments/*.jsonl'):
    for l in open(f,encoding='utf8',errors='replace'):
        try:r=json.loads(l)
        except ValueError:continue
        if r.get('path') in want:sent[r['path']].append((int(r['hlc'].split('-')[0])/1000,f.split('/')[-3],r.get('sha256')))
L={}
def live(p):
    if p not in L:L[p]=hashlib.sha256(open(p,'rb').read()).hexdigest() if os.path.isfile(p) else None
    return L[p]
for m,T in A.items():
    K=collections.Counter();O=[]
    for p,(t,s,size,w) in T.items():
        h=sorted(sent[p]);v=live(p);kind='ticket' if p.startswith('.🧬semio') else 'code';first=bool(h)
        k='NOT SECURED, text unknown here' if not s else 'same as live' if v==s else 'was sent once, live is newer' if any(x[2]==s for x in h) else 'new, may simply go' if not h and v is None else 'deleted on live' if v is None else 'over its own last sending' if h and h[-1][1]==m else 'OVER ANOTHER TEXT'
        K[kind,k]+=1;O.append((k,kind,time.strftime('%d.%m. %H:%M',time.localtime(t)),p,s or '-',v or '-',size,h[-1][1] if h else '',time.strftime('%d.%m. %H:%M',time.localtime(h[-1][0])) if h else '',w))
    open(out+'/'+m+'.tsv','w',encoding='utf8').write(''.join('\t'.join(x)+'\n' for x in sorted(O)))
    g=lambda a,b:K[a,b];print(f"{m} | record {time.strftime('%d.%m. %H:%M',time.localtime(os.path.getmtime(R+m+'.tsv')))} | unsent {len(T)} | over another: code {g('code','OVER ANOTHER TEXT')}, ticket {g('ticket','OVER ANOTHER TEXT')} | deleted on live {g('code','deleted on live')}+{g('ticket','deleted on live')} | new: code {g('code','new, may simply go')}, ticket {g('ticket','new, may simply go')} | once sent {g('code','was sent once, live is newer')}+{g('ticket','was sent once, live is newer')} | over its own {g('code','over its own last sending')}+{g('ticket','over its own last sending')} | not secured {g('code','NOT SECURED, text unknown here')}+{g('ticket','NOT SECURED, text unknown here')} | same {g('code','same as live')}+{g('ticket','same as live')}")
