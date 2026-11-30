import hashlib,json,re,sys,os
root="/Users/ueli/Documents/semio/✏️s/🧑‍💻dev/🧩️composition"
reg=os.path.join(root,"🧪️tests/🧫️fixtures/🔣️.json")
text=open(reg).read()
data=json.loads(text)
touched=sys.argv[1:]
def sha(path): return hashlib.sha256(open(path,"rb").read()).hexdigest()
for suite in data["suites"]:
    if any(t in suite["path"] for t in touched):
        new=sha(os.path.join(root,suite["path"]))
        if new!=suite["sha256"]:
            text=text.replace(suite["sha256"],new); print("suite",suite["path"][-60:],new[:8])
for unit in data["retainedArtifactUnits"]:
    if any(t in unit["path"] for t in touched):
        new=sha(os.path.join("/Users/ueli/Documents/semio",unit["path"]))
        if new!=unit["sha256"]:
            text=text.replace(unit["sha256"],new); print("retained",unit["path"][-60:],new[:8])
open(reg,"w").write(text)
