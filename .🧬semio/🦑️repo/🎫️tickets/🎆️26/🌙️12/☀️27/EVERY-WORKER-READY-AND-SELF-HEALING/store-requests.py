"""📡 How many requests a second each Mac sends to the hub's store, counted by the hub's own NFS server (`nfsstat -u`), beside each Mac's load and last sync round. Reads only, asks no Mac. Usage: store-requests.py <seconds> <rounds>"""
import glob,json,subprocess,sys,time
sec,n=int(sys.argv[1]),int(sys.argv[2]);O='/Users/Shared/semio-store/v1/origins/'
def J(p):
    try:return json.load(open(p))
    except (OSError,ValueError):return {}
name={}
for f in glob.glob(O+'g1-*/ready.json'):
    m=f.split('/')[-2]
    for h in (J(f).get('host'),J(f.replace('ready','host')).get('host')):
        if isinstance(h,str):name[h.lower()]=m
def look():
    out={}
    for l in subprocess.run(['nfsstat','-u'],capture_output=True,text=True,timeout=20).stdout.split('\n'):
        a=l.split()
        if len(a)==6 and a[0].isdigit():k=name.get(a[5].lower(),a[5]);v=out.setdefault(k,[0,0,0]);out[k]=[x+int(y) for x,y in zip(v,a[:3])]
    return time.time(),out
t0,a=look();R={}
for _ in range(n):
    time.sleep(sec);t1,b=look()
    for k,v in b.items():R.setdefault(k,[]).append([(x-y)/(t1-t0) for x,y in zip(v,a.get(k,v))])
    t0,a=t1,b
print(time.strftime('%T'),f'requests/s in {n} x {sec} s | bytes per request read | load | sync round s | stage')
for k,v in sorted(R.items(),key=lambda i:-sum(x[0] for x in i[1])):
    h,s=J(O+k+'/host.json'),J(O+k+'/activity.json');q=sum(x[0] for x in v) or 1
    print(f"{k:10.40}",' '.join(f'{x[0]:6.0f}' for x in v),'|',round(sum(x[1] for x in v)/q),'|',(h.get('cpu',{}).get('load') or ['-'])[0],'|',round((s.get('turnMs') or 0)/1000),'|',s.get('stage'))
print('all',[round(sum(R[k][i][0] for k in R)) for i in range(n)])
