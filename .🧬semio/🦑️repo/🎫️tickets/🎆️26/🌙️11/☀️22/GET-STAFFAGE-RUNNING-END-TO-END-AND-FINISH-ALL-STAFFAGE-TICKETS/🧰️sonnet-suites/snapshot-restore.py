import json,os,sys,hashlib,subprocess,urllib.parse
root='/Users/ueli/Documents/semio/';st='/Volumes/semio-store/v1/'
apply='--apply' in sys.argv
prefixes=tuple(a for a in sys.argv[1:] if not a.startswith('--'))
m=json.load(open(st+'snapshots/g1-server/1797146201066-000000-g1-server.json'))['manifest']
tree={}
for r in subprocess.run(['git','ls-tree','-r','-z','HEAD','--']+list(prefixes),capture_output=True,cwd=root).stdout.split(b'\0'):
    if r:a,b=r.split(b'\t',1);tree[b.decode()]=a.split()[2].decode()
T=root+'.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-STAFFAGE-RUNNING-END-TO-END-AND-FINISH-ALL-STAFFAGE-TICKETS/🧰️sonnet-suites/landing/'
out=[]
for k,e in m.items():
    q=urllib.parse.unquote(k) if '%' in k else k
    if not q.startswith(prefixes) or e.get('operation')!='put':continue
    f=root+q
    if not os.path.isfile(f):continue
    s=e['sha256'];bp=st+'blobs/'+s[:2]+'/'+s
    if not os.path.isfile(bp):continue
    live=open(f,'rb').read()
    if hashlib.sha256(live).hexdigest()==s:continue
    if tree.get(q)!=hashlib.sha1(b'blob %d\0'%len(live)+live).hexdigest():continue
    out.append(q)
    if apply:
        data=open(bp,'rb').read();open(f,'wb').write(data)
        if len(T+q)<1000:
            d=T+q;os.makedirs(os.path.dirname(d),exist_ok=True);open(d,'wb').write(data)
print(len(out))
for q in out[:200]:print(q[-110:])
