"""🧵️ Copies files that frozen sources import but the frozen workspace lacks from the live tree: frozen-imports.py <live> <frozen>."""
import os,re,shutil,sys
from pathlib import Path
live,frozen=(Path(a).resolve() for a in sys.argv[1:3]);pattern=re.compile(r'''(?:from|import)\s*\(?\s*["'](\.{1,2}/[^"'\n]+)["']''')
queue=[]
for top in ("🧰️framework","✏️s"):
    for folder,names,files in os.walk(frozen/top):
        names[:]=[n for n in names if n not in("node_modules","target","dist") and not n.startswith(".")]
        queue+= [Path(folder)/f for f in files if f.endswith((".ts",".tsx",".mjs",".js"))]
done=set();copied=[];absent={}
while queue:
    file=queue.pop()
    if file in done: continue
    done.add(file)
    try: text=file.read_text()
    except Exception: continue
    for spec in pattern.findall(text):
        path=Path(os.path.normpath(file.parent/spec.split("?")[0]))
        if path.exists() or not str(path).startswith(str(frozen)): continue
        rel=path.relative_to(frozen);source=live/rel
        if source.is_file():
            path.parent.mkdir(parents=True,exist_ok=True);shutil.copy2(source,path);copied.append(str(rel));queue.append(path)
        elif "/🧪️tests/" not in str(file): absent[str(rel)]=str(file.relative_to(frozen))
print("copied",len(copied));print("\n".join(copied[:40]));print("absent in both",len(absent))
for a,b in list(absent.items())[:15]: print(" ",a[-110:],"<-",b[-90:])
