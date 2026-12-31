"""⏱️ How long a file published by the hub needs to every machine: takes files the hub published in the last hours whose text is still the head, reads them there (gate verb read) and compares the write time there with the publishing time. Usage: arrival-delay.py [hours] [files] [m02,m03]"""
import os;os.environ['SEMIO_REPO_SELF_REINSTALL']='off'
import json,subprocess,sys,time,collections
from concurrent.futures import ThreadPoolExecutor
H=float(sys.argv[1]) if len(sys.argv)>1 else 24;N=int(sys.argv[2]) if len(sys.argv)>2 else 24;M=sys.argv[3].split(',') if len(sys.argv)>3 else 'm01 m02 m03 m06 m07 m08 m10 m11 m14 m15 m16 m17 m18 m20 m21 m22'.split()
S='/Users/Shared/semio-store/v1/origins/';now=time.time()*1000;head={}
for o in os.listdir(S):
    d=S+o+'/segments/'
    if not os.path.isdir(d):continue
    for f in os.listdir(d):
        if f.startswith('._') or os.path.getmtime(d+f)*1000<now-H*36e5:continue
        for l in open(d+f,'rb'):
            try:e=json.loads(l)
            except ValueError:continue
            if 'path' not in e:continue
            t=int(e['hlc'].split('-')[0])
            if t>head.get(e['path'],(0,))[0]:head[e['path']]=(t,o,e.get('sha256'),e.get('bytes') or 0,e.get('operation'))
C=sorted((t,p,s) for p,(t,o,s,b,op) in head.items() if o=='g1-server' and op=='put' and now-H*36e5<t<now-9e5 and b<40000 and '🎫️' not in p and not any(x.startswith('.') or x in('dist','target','temp','tmp') for x in p.split('/')) and 'Cargo.lock' not in p)
slots={};[slots.setdefault(int((t-C[0][0])/((C[-1][0]-C[0][0]+1)/N)),(t,p,s)) for t,p,s in C];P=[slots[k] for k in sorted(slots)];print(len(C),'candidates,',len(P),'taken, from',time.strftime('%d %b %H:%M',time.localtime(P[0][0]/1000)),'to',time.strftime('%H:%M',time.localtime(P[-1][0]/1000)))
def ask(m):
    try:o=subprocess.run(['repo','fleet','mesh','call','g1-'+m,'read','--json','--language=en','--input=-'],input=json.dumps({'paths':[p for _,p,_ in P]},ensure_ascii=False).encode(),capture_output=True,timeout=80,cwd='/Users/ueli/Documents/semio').stdout.decode(errors='replace');r=json.JSONDecoder().raw_decode(o[o.index('{"ok"'):])[0]['result'];return r['rows'] if len(r['rows'])==len(P) else 'incomplete'
    except Exception as e:return type(e).__name__
with ThreadPoolExecutor(int(os.environ.get("ASK_AT_ONCE","4"))) as x:
    for m,R in zip(M,x.map(ask,M)):
        if isinstance(R,str):print(m,R);continue
        d=[];no=[]
        for (t,p,s),r in zip(P,R):
            if r.get('sha256')==s:d.append((r['mtimeMs']-t)/6e4)
            else:no.append((round((now-t)/6e4),p[-40:],str(r.get('error') or 'other text')))
        q=sorted(max(v,0) for v in d if v>-1);print(m,f"arrived {len(d)} of {len(P)}; minutes: half within {q[len(q)//2]:.1f}, slowest {q[-1]:.1f}, over 10: {sum(v>10 for v in q)}" if q else 'nothing arrived','| not there:',[(a,e) for a,_,e in no][:8],'| all:',' '.join(f'{v:.0f}' if v>-1 else 'own' for v in d),flush=True)
