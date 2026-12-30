#!/usr/bin/env python3
"""🦀️ Names the files of the given stages (folder names below ~/.local/share/semio) that go into the native repo: Rust files, and files a Rust file takes in with include_str!/include_bytes! under a literal path. Run from the repository root; reads only. Paths built with concat! or env! are not seen."""
import json,os,re,sys
taken={}
for top in("🧰️framework/🛍️products/🦑️repo/🔨️modules","🧰️framework/🔨️modules/🏃️process"):
    for folder,below,files in os.walk(top):
        below[:]=[name for name in below if name not in("node_modules","target","dist",".cache","🗑️generated")]
        for name in files:
            if name.endswith(".rs"):
                path=os.path.join(folder,name)
                for hit in re.findall(r'include_(?:str|bytes)!\(\s*"([^"]+)"',open(path,errors="ignore").read()): taken.setdefault(os.path.normpath(os.path.join(folder,hit)),[]).append(path)
for stage in sys.argv[1:]:
    row=json.load(open(os.path.expanduser(f"~/.local/share/semio/{stage}/stage.json")));tree=os.path.expanduser(f"~/.local/share/semio/{stage}/tree");hits=[(path,taken.get(path,["a Rust file itself"])[0]) for path in sorted({*row["bases"],*row.get("deletes",[]),*(os.path.relpath(os.path.join(d,f),tree) for d,_,fs in os.walk(tree) for f in fs)}) if path.endswith(".rs") or path in taken]
    print(f"{stage}: {len(hits)} of {len(row['bases'])} files go into the native repo")
    for path,by in hits: print("  ",path.split("modules/",1)[-1],"<-",by.split("modules/",1)[-1])
