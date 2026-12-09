import json,sys
from pathlib import PurePosixPath as P

fixture=json.load(open(sys.argv[1]))
STATE="SEMIO_MACHINE_STATE_DIRECTORY"

def origin(row):
    value=row["receipt"]
    if not isinstance(value,dict):
        return None
    if value.get("version")!=1 or value.get("mode")!="root":
        return None
    digest=value.get("digest","")
    if not (len(digest)==71 and digest.startswith("sha256:") and all(c in "0123456789abcdef" for c in digest[7:])):
        return None
    live,snap=value.get("liveRoot",""),value.get("snapshotRoot","")
    if not live.startswith("/") or not snap.startswith("/"):
        return None
    root=P(row["root"])
    if P(snap)!=root or P(live)==root:
        return None
    return {"digest":digest,"liveRoot":live,"snapshotRoot":snap,"receiptFile":str(root.parent/(root.name+".receipt.json"))}

def binding(row):
    view=row["view"];declared=row["environment"].get(STATE)
    state=str(P(declared)) if declared is not None and declared.startswith("/") else str(P(view["liveRoot"])/".cache")
    return {"SEMIO_SOURCE_SNAPSHOT":view["digest"],"SEMIO_SOURCE_SNAPSHOT_LIVE_ROOT":view["liveRoot"],"SEMIO_SOURCE_SNAPSHOT_RECEIPT":view["receiptFile"],"SEMIO_WORKSPACE_ROOT":view["snapshotRoot"],"REPO_ROOT":view["snapshotRoot"],STATE:state}

print(json.dumps({"origins":[origin(row) for row in fixture["origins"]],"bindings":[binding(row) for row in fixture["bindings"]]}))
