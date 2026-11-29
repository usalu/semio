"""H228: for each stage of a chain (in order) tells every base that matches neither live nor an earlier stage's staged file. usage: chain-drift.py <stage>..."""
import hashlib,json,os,sys
R="/Users/ueli/Documents/semio"
sha=lambda p:hashlib.sha256(open(p,"rb").read()).hexdigest() if os.path.isfile(p) else None
earlier=[]
for s in sys.argv[1:]:
    d=json.load(open(s+"/stage.json",encoding="utf8"));print("==",s.split("scratchpad/")[-1],len(d["bases"]),"after",d.get("after"))
    for p,h in d["bases"].items():
        live=sha(R+"/"+p)
        if live==h:continue
        src=[e for e in earlier if sha(e+"/tree/"+p)==h]
        if src:print("  chained on",src[-1].split("scratchpad/")[-1],p[-70:]);continue
        print("  DRIFT" if h else "  NEWLIVE",p[-90:],"live-new" if live else "live-gone")
    earlier.append(s)
