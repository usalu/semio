"""H212: prints, per stage, the staged files whose live version differs from the recorded base. usage: drift.py <stage>..."""
import hashlib,json,os,sys
R="/Users/ueli/Documents/semio"
for s in sys.argv[1:]:
    d=json.load(open(s+"/stage.json",encoding="utf8"))
    print("==",s,len(d["bases"]),"bases","after=",d.get("after"))
    for p,h in d["bases"].items():
        f=os.path.join(R,p)
        live=hashlib.sha256(open(f,"rb").read()).hexdigest() if os.path.isfile(f) else None
        st=os.path.exists(os.path.join(s,"tree",p))
        if live!=h: print("  DRIFT" if h else "  NEWLIVE" ,p.split("library/")[-1] if "library/" in p else p[-90:],"staged" if st else "-")
