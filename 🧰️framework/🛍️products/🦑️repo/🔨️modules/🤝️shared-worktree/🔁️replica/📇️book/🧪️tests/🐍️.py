#!/usr/bin/env python3
"""🐍️ Independent oracle of the allocation-free scans of the path book (`../🟦️.ts`): `ReplicaBookV1.below` (is a directory above a path, or only its parent, in a set) and `CompactTableV1.holdersOf` (the lowest admitted live put row of each wanted content hash). It shares no code with the TypeScript: it works on plain strings.
usage: 🐍️.py <🫗️holders.json> <🪜️below.json>    prints `holder:<want>:<path|none>` per distinct valid want and `below:<case>:<path>:<true|false>` per case and path
Python 3.9 compatible."""
import json,re,sys

def holders(data):
    seen=[]
    for want in data["wants"]:
        if want in seen or re.fullmatch(r"[0-9a-fA-F]{64}",want) is None: continue
        seen.append(want)
        found="none"
        for row in data["rows"]:
            if row["operation"]=="put" and row["sha"]==want.lower() and row["accept"]:
                found=row["path"]; break
        yield "holder:%s:%s"%(want,found)

def above(path,prefixes,parent):
    if parent:
        cut=path.rfind("/")
        return ("" if cut<0 else path[:cut]) in prefixes
    return any(path[:cut] in prefixes for cut in range(1,len(path)) if path[cut]=="/")

def below(data):
    for index,case in enumerate(data["cases"]):
        for path in data["paths"]:
            yield "below:%d:%s:%s"%(index,path,"true" if above(path,set(case["prefixes"]),case["parent"]) else "false")

if __name__=="__main__":
    out=[*holders(json.load(open(sys.argv[1],encoding="utf8"))),*below(json.load(open(sys.argv[2],encoding="utf8")))]
    sys.stdout.buffer.write(("\n".join(out)+"\n").encode("utf8"))
