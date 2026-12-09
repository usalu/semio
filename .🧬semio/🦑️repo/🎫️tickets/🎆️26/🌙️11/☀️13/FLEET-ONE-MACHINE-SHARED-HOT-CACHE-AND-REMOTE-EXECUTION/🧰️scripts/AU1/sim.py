import re,os,json,datetime,glob,hashlib,subprocess,tempfile,pickle,sys
SC='/private/tmp/claude-501/s/066090304875/scratchpad/'
H='/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION/🗑️generated/H403/'
REPO='/Users/ueli/Documents/semio/'
IMPL=REPO+'.🧬semio/🦑️repo/⚡️cache/implementation/f4f42a1b35aea802/'
lines=open(H+'train.log',errors='replace').read().split('\n')
batches={};landed=[]
for l in lines:
    m=re.match(r'(\d\d:\d\d:\d\d) (.*)',l)
    if not m: continue
    rest=m.group(2)
    mm=re.match(r'START (\S+): repo land (?:batch )?--rebase (.*) --lang',rest)
    if mm: batches[mm.group(1)]=mm.group(2).split()
    mm=re.match(r'DONE (\S+) rc=0 Landed in batch (B\d+)',rest)
    if mm: landed.append((mm.group(1),mm.group(2)))
def mt(b): return os.path.getmtime(H+'land-%s.txt'%b)
L=[]
lo=datetime.datetime(2026,12,6,12,40).timestamp()
for i,b in landed:
    d=None
    for x in batches.get(b,[]):
        p=x.rstrip('/').split('/')
        cid=''.join(p[-2:]) if len(p)>=2 else ''
        sid=None
        try: sid=json.load(open(x+'/stage.json')).get('id')
        except Exception: pass
        if sid==i or cid==i or (p[-1]=='stage' and ''.join(p[-3:-1])==i) or (p[-1]==i): d=x
    if mt(b)>lo: L.append((mt(b),i,b,d))
L.sort()
for t,i,b,d in L: print(datetime.datetime.fromtimestamp(t).strftime('%m-%d %H:%M'),i,b,d)
pickle.dump(L,open(SC+'L.pkl','wb'))
