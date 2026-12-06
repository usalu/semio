"""🧾 Select only unchanged prior inputs and exact newly qualified owner inputs."""
from pathlib import Path as P
import hashlib,json,sys
t=P(__file__).parent;r=t/"🗑️generated/routes"
original,*updates=sys.argv[1:]
sets=[r/("release-indexed-snapshot-"+original+".json"),*[r/(name+"-materials.json") for name in updates]]
allowed={}
for roster in sets:
    data=json.loads(roster.read_bytes())
    if isinstance(data,list):data={row["path"]:row["sha256"] for row in data}
    for name,digest in data.items():allowed.setdefault(name,set()).add(digest)
selected={}
for name,hashes in allowed.items():
    path=P(name)
    current=hashlib.sha256(path.read_bytes()).hexdigest()
    if current not in hashes:raise ValueError("unaccounted input: "+name)
    selected[name]=current
body=(json.dumps(selected,ensure_ascii=False,indent=2,sort_keys=True)+"\n").encode()
key=hashlib.sha256(body).hexdigest()[:12];out=r/("release-indexed-snapshot-"+key+".json")
out.write_bytes(body);print(out,flush=True)
