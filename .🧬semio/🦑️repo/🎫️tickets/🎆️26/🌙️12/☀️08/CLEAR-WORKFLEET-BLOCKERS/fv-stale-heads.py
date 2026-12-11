import os,json,time,collections,sys
root='/Users/Shared/semio-store/v1/origins'
now=time.time()
since_ms=int(sys.argv[1]) if len(sys.argv)>1 else 0
ctx_ms=since_ms-6*3600*1000
ev=collections.defaultdict(list)
for o in sorted(os.listdir(root)):
    seg=os.path.join(root,o,'segments')
    if not os.path.isdir(seg): continue
    for f in os.listdir(seg):
        if not f.endswith('.jsonl') or f.startswith('._'): continue
        p=os.path.join(seg,f)
        if os.path.getmtime(p)*1000<ctx_ms: continue
        for l in open(p,errors='replace'):
            try: j=json.loads(l)
            except Exception: continue
            path=j.get('path','')
            if path.startswith(('.git/','.cache/','.🧬semio/')) or j.get('operation') not in('put','delete'): continue
            ms=int(j['hlc'].split('-')[0])
            if ms<ctx_ms: continue
            ev[path].append((j['hlc'],o,j['operation'],j.get('sha256'),j.get('base')))
out=[]
for path,rows in ev.items():
    rows.sort()
    head=rows[-1]
    if head[2]!='put' or int(head[0].split('-')[0])<since_ms: continue
    S=head[3]
    seen=[]
    others=[m for m in rows[:-1] if m[2]=='put' and m[1]!=head[1]]
    if others and others[-1][3]==S: continue
    for i,r in enumerate(rows[:-1]):
        if r[2]=='put' and r[3]==S:
            mid=[m for m in rows[i+1:-1] if m[2]=='put' and m[3]!=S and m[1]!=head[1]]
            if mid and (head[4] is None or not mid[-1][3].startswith(head[4][:8])): out.append((path,head,mid[-1],r)); break
for path,head,mid,r in sorted(out,key=lambda x:x[1][0]):
    t=lambda h:time.strftime('%H:%M:%S',time.gmtime(int(h.split('-')[0])/1000))
    print(t(head[0]),head[1],'base='+str(head[4])[:8],'reverted to',str(head[3])[:8],'from',t(r[0]),r[1],'over',str(mid[3])[:8],t(mid[0]),mid[1],'|',path[-110:])
import hashlib
real=[]
for path,head,mid,r in out:
    try: disk=hashlib.sha256(open('/Users/ueli/Documents/semio/'+path,'rb').read()).hexdigest()
    except Exception: disk=None
    real.append((path,head,mid,r,disk))
json.dump([{'path':a,'head':b,'mid':c,'old':d,'disk':e} for a,b,c,d,e in real],open('🗑️generated/fv/stale-heads.json','w'))
print(len(out),'paths;',sum(1 for x in real if x[4]==x[2][3]),'disk already at the newer (mid) content;',sum(1 for x in real if x[4]==x[1][3]),'disk at the reverted content;',sum(1 for x in real if x[4] not in (x[1][3],x[2][3])),'disk other')
