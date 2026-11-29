import json,hashlib,os,sys
ROOT="/Users/ueli/Documents/semio"
SP="/private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad"
for name in sys.argv[1:]:
    st=json.load(open(os.path.join(SP,name,"stage.json")))
    stale=[]
    for p,h in st["bases"].items():
        f=os.path.join(ROOT,p)
        live=hashlib.sha256(open(f,"rb").read()).hexdigest() if os.path.exists(f) else None
        if live!=h: stale.append((p.split("🏗️build/")[-1][-70:],"absent" if live is None else live[:8],(h or "none")[:8]))
    print(name,len(st["bases"]),"stale:",len(stale))
    for s in stale: print("   ",s)
