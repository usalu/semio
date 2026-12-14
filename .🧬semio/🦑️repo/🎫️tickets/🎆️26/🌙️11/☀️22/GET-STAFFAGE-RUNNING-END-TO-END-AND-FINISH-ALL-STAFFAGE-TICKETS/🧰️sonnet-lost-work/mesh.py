import json,hashlib,os,sys
R='/Users/ueli/Documents/semio'
snap=json.load(open(sys.argv[1])); scan=json.load(open(sys.argv[2]))
s1=snap['1797129052678-000000-g1-m12']; s2=snap['1797146201066-000000-g1-server']
ev={x['path']:x['events'] for x in scan}
def hk(h): a=h.split('-'); return (int(a[0]),int(a[1]),a[2])
S2=hk('1797146201066-000000-g1-server')
rows=[]
paths=set(s1)|set(s2)|set(ev)
for p in sorted(paths):
    m=s2.get(p)
    head=(m.get('sha256') if m and m['operation']=='put' else None, m['hlc'] if m else None, 'snapshot' if m else None, m['operation'] if m else None)
    for e in sorted(ev.get(p,[]),key=lambda e:hk(e[0])):
        if hk(e[0])>S2 and e[3]=='put' and e[1]: head=(e[1],e[0],e[2],'put')
    a=s1.get(p); 
    live=None; fp=R+'/'+p
    if os.path.isfile(fp) and '/node_modules/' not in p:
        h=hashlib.sha256()
        with open(fp,'rb') as f:
            for c in iter(lambda:f.read(1<<20),b''): h.update(c)
        live=h.hexdigest()
    rows.append(dict(path=p,mesh=head,snap1=(a.get('sha256'),a['hlc'],a['operation']) if a else None,live=live))
json.dump(rows,open(sys.argv[3],'w'),ensure_ascii=False)
print(len(rows))
