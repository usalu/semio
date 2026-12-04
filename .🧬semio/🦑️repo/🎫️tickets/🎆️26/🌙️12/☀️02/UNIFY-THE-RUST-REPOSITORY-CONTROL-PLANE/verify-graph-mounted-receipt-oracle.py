"""🧪 Independently evaluate mounted image receipt fact cases."""
import json,re,sys
f=json.load(open(sys.argv[1]));out=[]
for c in f["cases"]:
 r=c["receipt"];p=c["physical"];q=c["request"];m=r.get("mountDirectory",{}); integer=lambda x:type(x) is int and 1<=x<=9007199254740991
 valid=set(r)=={"version","filesystemBytes","maximumPhysicalBytes","dev","ino","size","mountDirectory","bootSession","ancestry"} and r.get("version")==1 and all(integer(r.get(k)) for k in ("filesystemBytes","maximumPhysicalBytes","dev","ino","size"))
 valid=valid and set(m)=={"dev","ino","mode"} and isinstance(m.get("dev"),str) and re.fullmatch(r"(0|[1-9][0-9]{0,19})",m.get("dev","")) is not None and isinstance(m.get("ino"),str) and re.fullmatch(r"[1-9][0-9]{0,19}",m.get("ino","")) is not None and type(m.get("mode")) is int and 0<=m["mode"]<=4294967295
 valid=valid and re.fullmatch(r"[0-9A-F]{8}-[0-9A-F]{4}-[0-9A-F]{4}-[0-9A-F]{4}-[0-9A-F]{12}",r.get("bootSession","")) is not None and 1<=len(r.get("ancestry",[]))<=64 and all(isinstance(x,str) and re.fullmatch(r"[1-9][0-9]{0,19}",x) for x in r.get("ancestry",[]))
 valid=valid and m.get("dev")==str(r.get("dev")) and r.get("filesystemBytes")==q["filesystemBytes"] and r.get("maximumPhysicalBytes",0)<=q["maximumPhysicalBytes"] and p["folderDirectory"] and p["backingRegular"] and p["backingLinks"]==1 and p["folderDev"]==p["backingDev"] and p["backingIno"]==r.get("ino") and p["backingSize"]==r.get("size") and p["backingSize"]<=r.get("maximumPhysicalBytes",0) and p["mountDirectory"] and p["mountDev"]!=p["backingDev"] and p["filesystemBytes"]<=q["filesystemBytes"] and p["ancestors"]==r.get("ancestry") and p["receiptSingleLink"] and p["receiptBytes"]<=4096 and p["receiptStampBefore"]==p["receiptStampAfter"] and not p["cancelled"]
 out.append({"id":c["id"],"accept":bool(valid)})
print(json.dumps(out,separators=(",",":")))
