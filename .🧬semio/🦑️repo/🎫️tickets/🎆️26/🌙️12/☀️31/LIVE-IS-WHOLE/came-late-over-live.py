"""⏰️ Which files of live changed in a time of today although the row that brought them is old: for every file changed in the window the row of the journals with live's sum, how old it was, whose journal, and whether it went over a newer text or over one on another line of descent. With --watch it looks every minute, outside ticket folders, at what changed since, and ends with a message when an old row went over something. Reads only. Usage, from the checkout root: python3 -I came-late-over-live.py <from HH:MM> <to HH:MM> <older than, minutes> | --watch <hours> <older than, minutes>"""
import collections,glob,hashlib,json,os,subprocess,sys,time
W='/Users/Shared/semio-store/v1/origins/*/segments/*.jsonl';z=lambda t:time.strftime('%d.%H:%M:%S',time.localtime(t));J=collections.defaultdict(list);AT={}
def names():
    return [p for p in subprocess.run(['git','-c','core.quotepath=off','ls-files','-co','--exclude-standard'],capture_output=True,text=True).stdout.split('\n') if p and '/🗑️generated/' not in p]
def read(want):
    for f in glob.glob(W):
        a=AT.get(f,0);n=os.path.getsize(f)
        if n<=a:continue
        with open(f,'rb') as o:
            o.seek(a);d=o.read()
        d=d[:d.rfind(b'\n')+1];AT[f]=a+len(d)
        for l in d.split(b'\n'):
            try:r=json.loads(l)
            except ValueError:continue
            p=r.get('path')
            if p and r.get('hlc') and (want is None or p in want):J[p].append((int(r['hlc'].split('-')[0])/1000,f.split('/')[-3],r.get('sha256') or '',r.get('base') or '',r.get('operation')))
def judge(C,late):
    old=[]
    for p,m in sorted(C.items(),key=lambda x:x[1]):
        if not os.path.isfile(p):continue
        h=hashlib.sha256(open(p,'rb').read()).hexdigest();R=sorted(J.get(p,[]));x=[r for r in R if r[2]==h]
        if not x or m-x[-1][0]<late:continue
        t,o,_,base,_=x[-1];newer=[r for r in R if r[0]>t and r[2] and r[2]!=h];side=[r for r in R if r[3]==base and r[2]!=h and r[1]!=o and t-86400<r[0]<=t] if base else []
        old.append((p,m,t,o,newer,side))
    return old
def say(o):
    p,m,t,g,n,s=o;print('OVER A NEWER TEXT' if n else 'OVER ANOTHER LINE' if s else 'old row, nothing under it','| live',z(m),'| row',z(t),g,'| under it',[(r[1],z(r[0]),r[2][:8]) for r in (n or s)][-3:],'|',p[-100:],flush=True)
if sys.argv[1]=='--watch':
    end=time.time()+float(sys.argv[2])*3600;late=int(sys.argv[3])*60;N=[p for p in names() if '/🎫️tickets/' not in p];M={p:os.lstat(p).st_mtime for p in N if os.path.lexists(p)};read(None);print('watching',len(M),'files from',z(time.time()),flush=True);k=0
    while time.time()<end:
        time.sleep(60);k+=1
        if k%15==0:N=[p for p in names() if '/🎫️tickets/' not in p]
        C={}
        for p in N:
            try:m=os.lstat(p).st_mtime
            except OSError:continue
            if M.get(p)!=m:C[p]=m;M[p]=m
        if not C:continue
        read(None);bad=[o for o in judge(C,late) if o[4] or o[5]]
        for o in bad:say(o)
        if bad:print('RANG',z(time.time()),flush=True);sys.exit()
    print('the time is over, nothing came late');sys.exit()
a,b=[time.mktime(time.strptime(time.strftime('%Y-%m-%d ')+x,'%Y-%m-%d %H:%M')) for x in sys.argv[1:3]];late=int(sys.argv[3])*60;C={}
for p in names():
    try:m=os.lstat(p).st_mtime
    except OSError:continue
    if a<=m<=b:C[p]=m
read(set(C));O=judge(C,late);[say(o) for o in O if o[4] or o[5]]
print(len(C),'files changed |',len(O),'by a row older than',sys.argv[3],'minutes |',sum(bool(o[4]) for o in O),'over a newer text |',sum(bool(o[5]) and not o[4] for o in O),'over another line');print('by journal',collections.Counter(o[3] for o in O).most_common());print('by area',collections.Counter('/'.join(o[0].split('/')[:3]) for o in O).most_common(14));print('by quarter of an hour',sorted(collections.Counter(time.strftime('%H:',time.localtime(o[1]))+'%02d'%(int(time.strftime('%M',time.localtime(o[1])))//15*15) for o in O).items()));print('age in hours',sorted(collections.Counter(int((o[1]-o[2])//3600) for o in O).items()))
