"""🔎️ Which files the hub published from 19:30 up to a time a worker still lacks, by checksum: files-lacking.py m10,m15 20:00 <names to print>"""
import json,os,subprocess,sys,time
os.environ['SEMIO_REPO_SELF_REINSTALL']='off';S='/Users/Shared/semio-store/v1/origins/';a=time.mktime(time.strptime('2026-12-30 19:30','%Y-%m-%d %H:%M'))*1000;b=time.mktime(time.strptime('2026-12-30 '+sys.argv[2],'%Y-%m-%d %H:%M'))*1000;head={}
for o in os.listdir(S):
    d=S+o+'/segments/'
    if not os.path.isdir(d):continue
    for f in os.listdir(d):
        if f.startswith('._') or os.path.getmtime(d+f)*1000<a:continue
        for l in open(d+f,'rb'):
            try:e=json.loads(l)
            except ValueError:continue
            if 'path' in e and int(e['hlc'].split('-')[0])>head.get(e['path'],(0,))[0]:head[e['path']]=(int(e['hlc'].split('-')[0]),o,e.get('sha256'),e.get('bytes') or 0,e.get('operation'))
C=sorted((t,p,s) for p,(t,o,s,n,op) in head.items() if o=='g1-server' and op=='put' and a<t<b and n<900000 and '🎫️' not in p and not p.startswith('.') )
print('files still newest, published 19:30 to',sys.argv[2],':',len(C));M=os.path.expanduser('~/Library/Application Support/semio/fleet/mesh/mesh.sh');out={}
for m in sys.argv[1].split(','):
    n=[];L=[]
    for i in range(0,len(C),40):
        P=C[i:i+40]
        r=subprocess.run(['nice','-n','5',M,'call','g1-'+m,'read'],input=json.dumps({'paths':[p for _,p,_ in P]},ensure_ascii=False),capture_output=True,text=True,timeout=80).stdout.strip().split('\n')[-1]
        try:R=json.loads(r)['result']['rows']
        except Exception:print(m,'no answer');break
        for (t,p,s),q in zip(P,R):
            if q.get('sha256')!=s:n.append((time.strftime('%H:%M',time.localtime(t/1000)),p,q.get('error') or 'older text'));L.append(p)
    out[m]=L;print(time.strftime('%T'),m,'lacks',len(n),'of',len(C));[print('   ',t,e,x[-105:]) for t,x,e in n[:int(sys.argv[3])]]
json.dump(out,open('/private/tmp/claude-501/s/669917017048/scratchpad/early-'+time.strftime('%H%M')+'.json','w'),ensure_ascii=False)
