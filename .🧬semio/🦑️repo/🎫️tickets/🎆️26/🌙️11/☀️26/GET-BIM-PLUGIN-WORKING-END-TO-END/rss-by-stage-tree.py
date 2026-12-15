import re,sys,collections
rows=collections.OrderedDict()
for line in open(sys.argv[1]):
    m=re.match(r'(\S+) \| root (\d+):(\d+)MB(.*?)\| tree (\d+)MB \| (.*)',line)
    if not m: continue
    ts,rootpid,root,kids,tree,stage=m.groups()
    kids=re.findall(r'(\w+):(\d+):(\d+)MB',kids)
    stage=re.sub(r'"command":"([^"]*)","stage":"([^"]*)"',r'\1',stage.strip()) or '(birth)'
    k=(rootpid,stage)
    r=rows.setdefault(k,dict(first=ts,last=ts,root=0,child=0,tree=0))
    r['last']=ts; r['root']=max(r['root'],int(root)); r['child']=max([r['child']]+[int(v) for kind,p,v in kids if kind in('stage','worker')]); r['tree']=max(r['tree'],int(tree))
print("root pid | stage line (last seen) | window | root peak MB | stage-child peak MB | tree peak MB")
for (pid,stage),r in rows.items(): print(f"{pid} | {stage} | {r['first']}..{r['last']} | {r['root']} | {r['child']} | {r['tree']}")
