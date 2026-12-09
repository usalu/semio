import hashlib,json,sys
from pathlib import PurePosixPath,PureWindowsPath
"""Independent recomputation of the short parent of the checkout snapshots with hashlib and pathlib: `<volume>/o/<hash of chosen and root>` on the overlay volume, else `<chosen>/o/<hash>` or the first of `<home>/.l` and `<checkout parent>/.l` on the device of the checkout, else `<home>/.l`, each below `<4 hex of sha256(root)>`. Reads the fixture from argv[1], prints one JSON array of parent and base."""
def measure(case):
    path=PureWindowsPath if case["flavor"]=="win32" else PurePosixPath
    root=path(case["root"]);digest=hashlib.sha256(case["root"].encode("utf8")).hexdigest()[:4]
    chosen=case["environment"].get("SEMIO_LAND_CACHE")
    if case.get("volume"):
        name=hashlib.sha256(((chosen+"\n" if chosen else "")+case["root"]).encode("utf8")).hexdigest()[:4]
        parent=path(case["volume"])/"o"/name
    elif chosen:
        parent=path(chosen)/"o"/digest
    else:
        devices=case["devices"];candidates=[path(case["home"])/".l",root.parent/".l"]
        device=devices.get(str(root))
        parent=next((c for c in candidates if device is not None and devices.get(str(c))==device),candidates[0])/digest
    return {"parent":str(parent),"base":str(parent/"c")}
print(json.dumps([measure(case) for case in json.load(open(sys.argv[1],encoding="utf8"))["cases"]],ensure_ascii=False))
