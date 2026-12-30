"""📦️ For every publication of the hub: how many tool files a worker's own tree has in another version some minutes later, how large they are, whether the store holds the hub's text, and how long before the publication the newest of its texts was written. Reads only. Usage: python3 -I hub-version-fetch.py"""
import bisect,collections,glob,json,os,time
R='/Users/ueli/Documents/semio/';B=R+'.🧬semio/🦑️repo/⚡️cache/implementation/';O='/Users/Shared/semio-store/v1/origins/';V='/Users/Shared/semio-store/v1/blobs/';at=lambda s:time.mktime(time.strptime('2026-12-28 '+s,'%Y-%m-%d %H:%M'));a,z=at('12:00'),at('23:40');u={}
for f in glob.glob(B+'*/current.json'):
    for x in json.load(open(os.path.dirname(f)+'/'+json.load(open(f))['digest']+'.json',encoding='utf8'))['files']:u[x['path']]=x['sha256']
H=collections.defaultdict(list);n=0;gone=0
for m in os.listdir(O):
    for f in glob.glob(O+m+'/**/*.jsonl',recursive=True):
        if os.path.getmtime(f)<a:continue
        with open(f,'rb') as h:
            h.seek(max(0,os.path.getsize(f)-14_000_000))
            for l in h:
                try:r=json.loads(l)
                except ValueError:continue
                if isinstance(r,dict) and 'hlc' in r and r.get('path') in u and r.get('operation')=='put' and r.get('sha256'):
                    t=int(r['hlc'].split('-')[0])/1000
                    if a<=t<z:H[r['path']].append((t,r['sha256'],r.get('bytes') or 0,r.get('base')))
for p in H:H[p]=sorted(set(H[p]))
allputs=[x for v in H.values() for x in v];miss=sum(not os.path.exists(V+s[:2]+'/'+s) for _,s,_,_ in allputs);print('changed tool texts since 12:00:',len(allputs),'| no longer or never in the store:',miss)
def version(p,t):
    v=H[p];i=bisect.bisect_right([x[0] for x in v],t)-1
    return (v[i][1],v[i][2]) if i>=0 else (v[0][3],0)
pub=[json.loads(l)['atMs']/1000 for l in open(B+'421345dbf2f90e64/promotions.jsonl')];T=lambda t:time.strftime('%H:%M:%S',time.localtime(t))
for q in [x for x in pub if a+3600<=x<z]:
    c=q-150;row=[]
    for d in (0,300,600,1800):
        diff=[p for p in H if version(p,c)[0]!=version(p,q+d)[0]];row.append((len(diff),sum(version(p,c)[1] for p in diff),sum(1 for p in diff if version(p,c)[0] and not os.path.exists(V+version(p,c)[0][:2]+'/'+version(p,c)[0]))))
    newest=max((x[0] for v in H.values() for x in v if x[0]<=c),default=0)
    print(T(q),'other files after 0/5/10/30 min:',[r[0] for r in row],'KB',round(row[-1][1]/1024),'missing in store',[r[2] for r in row],'| newest text',round((c-newest)/60),'min before the capture')
