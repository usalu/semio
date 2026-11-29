import json,re,sys
def rows(path):
    out=[];prev=0;ws=None
    for line in open(path,encoding='utf8',errors='replace'):
        if line.startswith('[graph-wave] '):
            r=json.loads(line[13:]);r['size']=r['done']-prev;prev=r['done'];out.append(r)
    return out
def table(path):
    rs=rows(path)
    print(path,len(rs),'waves')
    print('wave done/total size  sec  parentMB farm(w/p/a)  compute prime plan fragm yield setup projects tail  [s]')
    tot={}
    for i,r in enumerate(rs):
        p=r.get('phases',{});f=r['farm']
        g=lambda k:p.get(k,0)/1000
        for k,v in p.items():tot[k]=tot.get(k,0)+v
        print(f"{i:3d} {r['done']}/{r['total']} {r['size']:5d} {r['seconds']:5d} {r['parentMegabytes']} {f['workers']}/{f['projects']}/{f['adopted']} {g('compute'):7.0f} {g('prime'):5.0f} {g('plan'):5.0f} {g('fragments'):5.0f} {g('yield'):5.0f} {g('compute.setup'):5.0f} {g('compute.projects'):5.0f} {g('compute.tail'):5.0f}")
    if rs:
        s=sum(r['seconds'] for r in rs)
        print('sum seconds',s,'units',rs[-1]['done'],'units/h',round(rs[-1]['done']/s*3600) if s else 0)
        print({k:round(v/1000) for k,v in sorted(tot.items(),key=lambda x:-x[1])})
for p in sys.argv[1:]:table(p)
