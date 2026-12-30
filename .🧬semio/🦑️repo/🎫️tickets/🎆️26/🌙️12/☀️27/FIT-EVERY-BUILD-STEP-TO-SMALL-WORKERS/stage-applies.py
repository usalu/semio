#!/usr/bin/env python3
"""🧾️ For each stage named (folder below ~/.local/share/semio): does every base still equal live, and the checksum of its text (path and sha256 of each file, sorted). Run from the repository root; reads only."""
import hashlib,json,os,sys
for name in sys.argv[1:]:
    home=os.path.expanduser(f"~/.local/share/semio/{name}/");row=json.load(open(home+"stage.json"));tree=home+"tree/";new=[os.path.relpath(os.path.join(d,f),tree) for d,_,fs in os.walk(tree) for f in fs if os.path.relpath(os.path.join(d,f),tree) not in row["bases"]];row["bases"].update(dict.fromkeys(new));total=hashlib.sha256();moved=[]
    for path,base in sorted(row["bases"].items()):
        live=hashlib.sha256(open(path,"rb").read()).hexdigest() if os.path.exists(path) else None
        if live!=base: moved.append(path)
        if os.path.exists(home+"tree/"+path): total.update(path.encode()+hashlib.sha256(open(home+"tree/"+path,"rb").read()).digest())
        elif path not in row.get("deletes",[]): moved.append("no text for "+path)
    print(name,len(row["bases"]),"files",total.hexdigest()[:16],"applies" if not moved else "MOVED: "+"; ".join(moved))
