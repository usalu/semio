"""🕵️ Lists the product sources changed since an epoch second, the guard before a flight: changed-since.py <epochSeconds> [root ...]; exit 1 when any changed."""
import os,sys,time
since=float(sys.argv[1]);roots=sys.argv[2:] or ["🧰️framework/🛍️products/🦑️repo","🧰️framework/🔨️modules/🏃️process","Cargo.toml","Cargo.lock",".cargo"]
rows=[]
for root in roots:
    walk=[(os.path.dirname(root),[],[os.path.basename(root)])] if os.path.isfile(root) else os.walk(root)
    for folder,names,files in walk:
        names[:]=[name for name in names if name not in("node_modules","target","🗑️generated",".cache")]
        for file in files:
            if not file.endswith((".rs",".json",".toml",".ts",".mjs",".lock")): continue
            path=os.path.join(folder,file)
            try: at=os.lstat(path).st_mtime
            except OSError: continue
            if at>since: rows.append((at,path))
for at,path in sorted(rows): print(time.strftime("%H:%M:%S",time.localtime(at)),path[-150:])
sys.exit(1 if rows else 0)
