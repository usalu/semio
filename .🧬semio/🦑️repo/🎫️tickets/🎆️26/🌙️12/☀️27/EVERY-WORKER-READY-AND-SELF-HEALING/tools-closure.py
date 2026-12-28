"""Which files of the live tree are part of the sealed test tools: a change to one of them makes every worker build its tools again.
Usage: python3 -I tools-closure.py list > files.txt      the whole list
       python3 -I tools-closure.py stage <stage name>     which files of ~/.local/share/semio/<stage name> are in it
       python3 -I tools-closure.py path <worktree path>…  whether these paths are in it
Read from the current sealed snapshot of this hub (read-only), so it follows every promotion by itself. A NEW file is in it only once a file of the list imports it: `stage` names the new files the stage's own files import."""
import json,os,re,sys,posixpath,time
root="/Users/ueli/Documents/semio/";store=root+".🧬semio/🦑️repo/⚡️cache/implementation/";files={};entries=[]
for name in sorted(os.listdir(store)):
    try: pointer=json.load(open(store+name+"/current.json"));receipt=json.load(open(f"{store}{name}/{pointer['digest']}.seal.json"))
    except Exception: continue
    if not os.path.isfile(root+pointer["entry"]): continue
    entries.append((pointer["entry"],len((receipt.get("tree") or {}).get("files") or []),os.path.getmtime(store+name+"/current.json")))
    for row in (receipt.get("tree") or {}).get("files") or []: files.setdefault(row[0] if isinstance(row,list) else row,set()).add(pointer["entry"].split("/")[-2])
mode=sys.argv[1] if len(sys.argv)>1 else "help"
if mode=="list": print("\n".join(sorted(files)))
elif mode=="path":
    for path in sys.argv[2:]: print("REBUILD" if path in files else "no     ",path)
elif mode=="stage":
    folder=os.path.expanduser("~/.local/share/semio/")+sys.argv[2]+"/";manifest=json.load(open(folder+"stage.json"));touched=list(manifest["bases"]);hit={path for path in touched if path in files};new=[path for path in touched if path not in files and not os.path.exists(root+path)]
    grown=True
    while grown:
        grown=False
        for path in list(hit):
            source=folder+"tree/"+path
            if not os.path.isfile(source): continue
            for found in re.findall(r'''["'](\.{1,2}/[^"']+)["']''',open(source,encoding="utf-8",errors="replace").read()):
                target=posixpath.normpath(posixpath.join(posixpath.dirname(path),found))
                if target in new and target not in hit: hit.add(target);grown=True
    print("REBUILD on every worker" if hit else "no rebuild",f"{len(hit)} of {len(touched)} files are in the tools");[print("  ",path) for path in sorted(hit)[:60]]
else: print(__doc__)
if mode!="list": print(f"({len(files)} files in {len(entries)} entries, newest snapshot {time.strftime('%d %b %H:%M',time.localtime(max([row[2] for row in entries] or [0])))})")
