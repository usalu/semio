"""📬️ Who put how many entries into the journals in the last minutes, by machine and by folder, with bytes. Reads only. Usage: who-sent.py <minutes>"""
import collections,json,os,sys,time
S='/Users/Shared/semio-store/v1/origins/';since=(time.time()-60*float(sys.argv[1]))*1000;n=collections.Counter();b=collections.Counter();f=collections.defaultdict(collections.Counter);t=collections.Counter();op=collections.Counter()
for o in sorted(os.listdir(S)):
    d=S+o+'/segments/'
    if not os.path.isdir(d):continue
    for x in sorted((x for x in os.listdir(d) if x.endswith('.jsonl') and not x.startswith('._')),reverse=True):
        if os.path.getmtime(d+x)*1000<since:break
        for l in open(d+x,'rb'):
            try:e=json.loads(l)
            except ValueError:continue
            if not e.get('path') or int(e['hlc'].split('-')[0])<since:continue
            n[o]+=1;b[o]+=e.get('bytes') or 0;op[o,e.get('operation')]+=1;p=e['path'].split('/');f[o]['/'.join(p[:7] if p[0].endswith('semio') and len(p)>7 else p[:4])]+=1;t[time.strftime('%H:%M',time.localtime(int(e['hlc'].split('-')[0])/1000))[:4]+'0']+=1
for o,k in n.most_common():print(o,k,'entries',round(b[o]/1e6,1),'MB',{q[1]:v for q,v in op.items() if q[0]==o},*[f'\n     {v:5} {p[-110:]}' for p,v in f[o].most_common(5)])
print('per ten minutes',sorted(t.items()))
