# Independent portable inventory oracle.
import json,posixpath,re,sys
f=json.load(open(sys.argv[1])); out=[]
for case in f["cases"]:
 matched=0;rows=[];valid=len(case["images"])<=4096
 for item in case["images"]:
  entities=item.get("system-entities");valid=valid and isinstance(entities,list) and len(entities)<=16384
  for entry in entities or []:
   path=entry.get("mount-point");
   if not isinstance(path,str) or not (path==f["root"] or path.startswith(f["root"]+"/")):continue
   image=item.get("image-path");device=entry.get("dev-entry");valid=valid and isinstance(image,str) and isinstance(device,str) and re.fullmatch(r"/dev/disk[0-9]+(?:s[0-9]+)*",device or "") is not None and posixpath.normpath(path)==path and posixpath.normpath(image or "")==image and len(path)<=256 and len(image or "")<=256
   if path==f["root"]:matched+=1;valid=valid and image==f["image"] and device==f["device"]
   else:rows.append(dict(root=path,image=image,device=device))
 valid=valid and sum(item.get("image-path")==f["image"] for item in case["images"])==1 and matched==1 and len(rows)<=64 and len({x["root"] for x in rows})==len(rows)
 rows.sort(key=lambda x:(len(x["root"]),x["root"]))
 out.append(dict(id=case["id"],accept=bool(valid),descendants=rows if valid else None))
print(json.dumps(out,separators=(",",":")))
