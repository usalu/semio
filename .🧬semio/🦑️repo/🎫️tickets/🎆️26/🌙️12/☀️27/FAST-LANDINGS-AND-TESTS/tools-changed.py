"""🔁 Who changed files of the sealed tools on live, and when: the journals of all machines since a time, only paths the tools of this Mac import. Reads only. Usage: python3 -I tools-changed.py <HH:MM today> [<HH:MM>]"""
import collections,glob,json,os,sys,time
R='/Users/ueli/Documents/semio/';B=R+'.🧬semio/🦑️repo/⚡️cache/implementation/';O='/Users/Shared/semio-store/v1/origins/';u=set()
at=lambda s:time.mktime(time.strptime(time.strftime('%Y-%m-%d ')+s,'%Y-%m-%d %H:%M'));a=at(sys.argv[1]);z=at(sys.argv[2]) if len(sys.argv)>2 else time.time()
for f in glob.glob(B+'*/current.json'):u|={x['path'] for x in json.load(open(os.path.dirname(f)+'/'+json.load(open(f))['digest']+'.json',encoding='utf8'))['files']}
rows=[]
for m in sorted(os.listdir(O)):
    for f in glob.glob(O+m+'/**/*.jsonl',recursive=True):
        if os.path.getmtime(f)<a:continue
        with open(f,'rb') as h:
            h.seek(max(0,os.path.getsize(f)-6_000_000))
            for l in h:
                if b'"hlc"' not in l:continue
                try:r=json.loads(l)
                except ValueError:continue
                t=int(r['hlc'].split('-')[0])/1000
                if a<=t<z and r.get('path') in u:rows.append((t,m,r['operation'],r['path'],(r.get('base') or 'None')[:8]))
rows=sorted(set(rows));T=lambda t:time.strftime('%H:%M:%S',time.localtime(t));print(len(u),'tool files;',len(rows),'changes from',T(a),'to',T(z),'by',dict(collections.Counter(r[1] for r in rows)))
waves=[]
for r in rows:
    if waves and r[0]-waves[-1][-1][0]<90:waves[-1].append(r)
    else:waves.append([r])
print(len(waves),'waves (more than 90 s apart, each one can cost every worker a renewal)')
for w in waves:print(' ',T(w[0][0]),'to',T(w[-1][0]),len(w),'changes',dict(collections.Counter(x[1] for x in w)),'e.g.',w[0][3][-75:])
