"""🧭️ Lists files put into the replica since a time whose relative imports do not exist on this machine, with the origin that wrote them. Usage: missing-imports-scan.py <root> <since-epoch-ms>. Read-only."""
import glob,json,os,re,sys
root,since=sys.argv[1],int(sys.argv[2]); store="/Users/Shared/semio-store/v1/origins"; latest={}; deleted={}
for origin in sorted(os.listdir(store)):
    for segment in glob.glob(f"{store}/{origin}/segments/*.jsonl"):
        if os.path.getmtime(segment)*1000<since: continue
        for line in open(segment,errors="replace"):
            try: event=json.loads(line)
            except ValueError: continue
            path=event.get("path"); at=int(event["hlc"].split("-")[0]) if "hlc" in event else 0
            if path is None: continue
            if event.get("operation")=="put":
                if at>=since and latest.get(path,(0,))[0]<at: latest[path]=(at,origin)
            else: deleted[path]=(at,origin,event.get("operation"))
pattern=re.compile(r'''(?:from|import)\s*\(?\s*["'](\.{1,2}/[^"'\n]+)["']''')
for path,(at,origin) in sorted(latest.items(),key=lambda row:(row[1][1],row[0])):
    full=os.path.join(root,path)
    if not re.search(r"\.(ts|tsx|mjs|mts|js)$",path) or "🗑️generated" in path or "/🎫️tickets/" in path or not os.path.isfile(full): continue
    for name in sorted(set(pattern.findall(open(full,errors="replace").read()))):
        target=os.path.normpath(os.path.join(os.path.dirname(path),name.split("?")[0]))
        if any(os.path.exists(os.path.join(root,target)+end) for end in ("",".ts",".tsx",".js",".mjs",".d.ts",".json")): continue
        print(json.dumps({"origin":origin,"file":path,"missing":target,"deleted":deleted.get(target)},ensure_ascii=False))
