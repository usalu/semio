"""takes the present (live) version of the given path endings into the swapped tree and the base"""
import json,os,sys
H="/Users/ueli/semio-draw-backup-2026-12-23/tree-for-cut"; B="/Users/ueli/semio-draw-backup-2026-12-23/base-for-cut"; os.chdir("/Users/ueli/Documents/semio")
rows=json.load(open(H+"/manifest.json",encoding="utf8"))["rows"]
for e in sys.argv[1:]:
    m=[r for r in rows if r["path"].endswith(e) and r["live"]]
    if len(m)!=1: print("not unique or absent:",e,len(m)); continue
    data=open(os.path.join(H,m[0]["store"]),"rb").read()
    for t in (m[0]["path"],os.path.join(B,m[0]["path"])):
        os.makedirs(os.path.dirname(t),exist_ok=True)
        if os.path.exists(t): os.chmod(t,0o644)
        open(t,"wb").write(data)
    print("taken",m[0]["path"][-90:])
