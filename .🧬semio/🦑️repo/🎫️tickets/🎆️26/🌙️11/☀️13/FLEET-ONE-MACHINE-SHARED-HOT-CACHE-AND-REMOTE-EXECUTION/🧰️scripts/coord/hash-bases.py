"""🧷️ Adds the hash-named `base/<sha256>` copy that the precheck looks up, for every queued stage whose declared base exists only as a path-mirrored copy under base/; copies only files whose bytes hash to the declared value."""
import hashlib,json,os,shutil,sys
q=sys.argv[1];added=missing=stages=0
for l in open(q,encoding="utf8"):
    p=l.split()
    if len(p)<2:continue
    s=p[1]
    try:bases=json.load(open(os.path.join(s,"stage.json"))).get("bases",{})
    except Exception:continue
    stages+=1
    for path,h in bases.items():
        if not h:continue
        dst=os.path.join(s,"base",h)
        if os.path.exists(dst):continue
        src=os.path.join(s,"base",path)
        if os.path.isfile(src) and hashlib.sha256(open(src,"rb").read()).hexdigest()==h:
            shutil.copyfile(src,dst+".tmp");os.replace(dst+".tmp",dst);added+=1
        else:missing+=1
print(f"stages {stages} added {added} unresolved {missing}")
