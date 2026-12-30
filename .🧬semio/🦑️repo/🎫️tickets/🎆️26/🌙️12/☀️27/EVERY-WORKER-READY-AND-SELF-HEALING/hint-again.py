"""👉 Asks the hub's sync to look at the files of a landed stage that its journal does not carry yet: hint files of at most 1,000 paths and 400 KB (one above 1 MiB is dropped unread, at most 5,000 paths a poll), the next only when the last was taken. Only files where live holds exactly the stage's text. Changes no file of the tree. Usage: hint-again.py <stage> [--dry]"""
import glob,hashlib,json,os,sys,time
D=os.path.expanduser('~/.local/share/semio/')+sys.argv[1];R='/Users/ueli/Documents/semio/';H=R+'.cache/f/hints/';B=json.load(open(D+'/stage.json'))['bases'];h=lambda p:hashlib.sha256(open(p,'rb').read()).hexdigest() if os.path.isfile(p) else None;last={}
for f in glob.glob('/Users/Shared/semio-store/v1/origins/*/segments/*.jsonl'):
    if time.time()-os.path.getmtime(f)>30*86400: continue
    for l in open(f,errors='replace'):
        i=l.find('"path":"')
        if i<0 or not ('📕️norm' in l or 'hub/' in l or '🎡️play' in l or 'framework/' in l or 's/' in l): continue
        try:e=json.loads(l)
        except ValueError: continue
        if e['path'] in B and e['hlc']>last.get(e['path'],('',))[0]: last[e['path']]=(e['hlc'],e.get('sha256'))
P=[p for p in B if (s:=h(R+p)) and s==h(D+'/tree/'+p) and last.get(p,(0,0))[1]!=s];print(time.strftime('%T'),len(B),'in the stage,',len(P),'live = stage and not in the journal; one file would be',round(sum(len(p.encode())+1 for p in B)/2**20,2),'MiB',flush=True)
if '--dry' in sys.argv: sys.exit()
i=n=0
while i<len(P):
    c=[];w=0
    while i<len(P) and len(c)<1000 and w<400000: c.append(P[i]);w+=len(P[i].encode())+1;i+=1
    n+=1;a=H+f'.again-{os.getpid()}-{n}';b=H+f'again-{os.getpid()}-{n}.hint';open(a,'w').write('\n'.join(c));os.replace(a,b);t=time.time()
    while os.path.exists(b):
        if time.time()-t>600: print('not taken for 600 s, stopped at',i);sys.exit(1)
        time.sleep(1)
    print(time.strftime('%T'),'hint',n,len(c),'paths taken after',round(time.time()-t),'s',i,'of',len(P),flush=True);time.sleep(5)
