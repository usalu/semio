import glob,json,os,time,collections,hashlib,subprocess
root='/Users/ueli/Documents/semio/';st='/Volumes/semio-store/v1/';SP='/private/tmp/claude-501/s/786212554143/scratchpad/'
P=('🎓️teaching/','🧰️framework/','✏️s/','♻️mit-bestand/','🌎️hub/')
f=lambda ms:time.strftime('%m-%d %H:%M',time.localtime(ms/1000))
def blob(s):
    for p in(st+'blobs/'+s[:2]+'/'+s,st+'blobs/'+s[:2]+'/'+s[2:],st+'blobs/'+s[:2]+'/'+s[2:4]+'/'+s):
        if os.path.isfile(p):return open(p,'rb').read()
ev=collections.defaultdict(list)
for p in glob.glob(st+'origins/*/segments/*.jsonl'):
    if os.stat(p).st_mtime<time.time()-12*86400:continue
    o=p.split('/')[5]
    for l in open(p,errors='ignore'):
        try:e=json.loads(l)
        except:continue
        q=e.get('path') or ''
        if q.startswith(P) and e.get('operation')=='put' and e.get('sha256'):ev[q].append((e.get('wallMs') or int(str(e.get('hlc','0')).split('-')[0]),e['sha256'],o))
tree={}
for r in subprocess.run(['git','ls-tree','-r','-z','HEAD'],capture_output=True,cwd=root).stdout.split(b'\0'):
    if r:a,b=r.split(b'\t',1);tree[b.decode()]=a.split()[2].decode()
out=[];waves=collections.Counter()
for q,v in ev.items():
    v.sort();last=v[-1];prev=[x for x in v if x[1]!=last[1]]
    if not prev or not any(x[1]==last[1] and x[0]<prev[-1][0] for x in v):continue
    p=root+q
    if not os.path.isfile(p):continue
    l=open(p,'rb').read()
    if hashlib.sha256(l).hexdigest()!=last[1]:continue
    if tree.get(q)!=hashlib.sha1(b'blob %d\0'%len(l)+l).hexdigest():continue
    n=blob(prev[-1][1])
    if n is None or n.split()==l.split():continue
    t=os.stat(p).st_mtime
    out.append({'path':q,'sent':f(last[0]),'by':last[2],'good':prev[-1][1],'goodAt':f(prev[-1][0]),'goodBy':prev[-1][2],'live':len(l),'was':len(n),'written':time.strftime('%m-%d %H:%M',time.localtime(t))})
    waves[(last[2],f(last[0])[:8],out[-1]['written'][:8],'/'.join(q.split('/')[:3]))]+=1
json.dump(out,open(SP+'wave.json','w'),ensure_ascii=False,indent=1)
print(len(out))
for k,n in waves.most_common(45):print(n,k)
print()
for o in out:
    if o['by']=='g1-m05' and o['sent']>='12-11 20' and 'staffage' in o['path']:print(o['sent'],'was',o['goodAt'],o['goodBy'],o['was'],'now',o['live'],'written',o['written'],o['path'][-60:])
