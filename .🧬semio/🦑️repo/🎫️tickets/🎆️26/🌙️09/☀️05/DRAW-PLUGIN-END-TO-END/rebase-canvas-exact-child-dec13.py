"""🔄 Rebase disjoint guarded changes only where their exact input bytes still match."""
from hashlib import sha256
from pathlib import Path
from zipfile import ZIP_DEFLATED, ZipFile, ZipInfo
import json
import sys

out=Path(__file__).parent/"🗑️generated"
name,checksum,parent,parent_sum,destination=sys.argv[1:]
def verified(name,expected):
    """🔎 Read an exact archive by its declared digest."""
    path=out/(name+".zip")
    assert sha256(path.read_bytes()).hexdigest()==expected,(name,expected)
    return ZipFile(path)

with verified(parent,parent_sum) as z, verified(name,checksum) as child:
    base=json.loads(z.read("stage.json"))
    index=json.loads(child.read("stage.json"))
    entries={}
    for path,prior in index["bases"].items():
        if path in base["bases"]:
            assert base["bases"][path]==prior,path
            value=z.read("tree/"+path)
            assert sha256(value).hexdigest()==index["dependencies"][path],path
        else:
            assert path not in index["dependencies"],path
        entries["tree/"+path]=child.read("tree/"+path)
index["parent"]={"name":parent+".zip","sha256":parent_sum}
index["id"]=destination
entries["stage.json"]=json.dumps(index,ensure_ascii=False,sort_keys=True).encode()
path=out/(destination+".zip")
with ZipFile(path,"w") as archive:
    for label,data in sorted(entries.items()):
        archive.writestr(ZipInfo(label),data,compress_type=ZIP_DEFLATED)
print(sha256(path.read_bytes()).hexdigest())
