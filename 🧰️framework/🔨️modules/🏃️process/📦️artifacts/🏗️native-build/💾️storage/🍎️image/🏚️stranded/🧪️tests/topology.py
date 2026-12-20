import json, sys, re
f=json.load(open(sys.argv[1]))
out=[]
for c in f['cases']:
 rows=c['information']['images']; match=[r for r in rows if r.get('image-path')==f['image']]; result=None
 if len(match)==1:
  es=match[0]['system-entities']; g=[x.get('dev-entry') for x in es if x.get('content-hint')=='GUID_partition_scheme']; cs=c['apfs'].get('Containers',[])
  if len(g)==1 and len(cs)==1:
   dev=g[0]; cont=cs[0]; stores=cont.get('PhysicalStores',[]); volumes=cont.get('Volumes',[]); names=[x.get('dev-entry') for x in es]
   whole=lambda x: re.sub(r's[0-9]+$', '', x)
   shared=any(any(whole(x.get('dev-entry','')) in {whole(n) for n in names} for x in row.get('system-entities',[])) for row in rows if row is not match[0])
   if len(stores)==1 and stores[0].get('DeviceIdentifier','').startswith(dev[5:]+'s') and '/dev/'+stores[0]['DeviceIdentifier'] in names and '/dev/'+cont.get('ContainerReference','') in names and volumes and all('/dev/'+v.get('DeviceIdentifier','') in names and v.get('MountPoint','')=='' for v in volumes) and not any(x.get('mount-point') for x in es) and not shared and c['mountTable']['complete'] and not any(whole(x) in {whole(n) for n in names} for x in c['mountTable']['devices']): result=dev
 out.append(result)
print(json.dumps(out))
