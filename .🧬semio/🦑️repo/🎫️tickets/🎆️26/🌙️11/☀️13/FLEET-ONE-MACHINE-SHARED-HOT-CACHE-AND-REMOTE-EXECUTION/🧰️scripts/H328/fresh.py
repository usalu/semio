"""H328: prints, for every stage given, the staged files whose live version differs from the stage base (stale) : fresh.py <stage>..."""
import hashlib,json,os,sys
R="/Users/ueli/Documents/semio"
for s in sys.argv[1:]:
    d=json.load(open(s+"/stage.json",encoding="utf8"));bad=[]
    for p,h in d["bases"].items():
        f=os.path.join(R,p);live=hashlib.sha256(open(f,"rb").read()).hexdigest() if os.path.isfile(f) else None
        if live!=h:bad.append(p[-70:])
    print(s.split("scratchpad/")[-1],"STALE" if bad else "fresh",bad)
