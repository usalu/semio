import json,subprocess,collections,datetime,os,sys
R='/Users/ueli/Documents/semio'
G=os.path.join(os.path.dirname(os.path.abspath(__file__)),'🗑️generated')
q=json.load(open(os.path.join(G,'fleet-convergence-queue.json')))
cs=q['conflicts']
tree={}
out=subprocess.run(['git','-C',R,'ls-tree','-r','-z','HEAD'],capture_output=True).stdout.split(b'\0')
for e in out:
    if not e:continue
    meta,path=e.split(b'\t',1);tree[path.decode()]=meta.split()[2].decode()
paths=[c['p'] for c in cs]
inp='\n'.join(os.path.join(R,p) for p in paths)+'\n'
oids=subprocess.run(['git','-C',R,'hash-object','--stdin-paths'],input=inp.encode(),capture_output=True).stdout.decode().split()
t=lambda ms:datetime.datetime.fromtimestamp(ms/1000).strftime('%m-%d %H')
rows=[]
for c,oid in zip(cs,oids):
    head=tree.get(c['p'])
    c['tracked']=head is not None
    c['localEqualsHead']=head==oid
    rows.append(c)
print('conflict candidates',len(rows))
print('tracked',sum(1 for c in rows if c['tracked']),'local==HEAD blob',sum(1 for c in rows if c['localEqualsHead']))
print('origins',collections.Counter(c['origin'] for c in rows).most_common(8))
print('local mtime by hour',sorted(collections.Counter(t(c['mtime']) for c in rows).items())[:30])
print('store hlc by hour',sorted(collections.Counter(t(int(c['hlc'].split('-')[0])) for c in rows).items())[:30])
print('top dirs',collections.Counter('/'.join(c['p'].split('/')[:3]) for c in rows).most_common(8))
print('register state',collections.Counter(str(c['reg'] and c['reg']['op']) for c in rows))
json.dump(rows,open(os.path.join(G,'queue-conflicts.json'),'w'),ensure_ascii=False,indent=1)
print('overwritesCount',q['overwritesCount'],'tally',q['tally'])
print('m02',json.dumps(q['m02'])[:1500])
