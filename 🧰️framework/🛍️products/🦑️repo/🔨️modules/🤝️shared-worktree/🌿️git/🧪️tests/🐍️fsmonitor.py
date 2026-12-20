#!/usr/bin/env python3
"""🐍️ Independent oracle of the fsmonitor bound (`../🟦️.ts`: `fsmonitorPidsV1`, `fsmonitorWorktreeV1`, `boundFsmonitorV1`). It shares no code with the TypeScript and reads the same language-agnostic fixture.
usage: 🐍️fsmonitor.py <🧯️fsmonitor.json>    prints `pids:<id>:<json>`, `socket:<id>:<json>`, `dirs:<id>:<json>` and `bound:<id>:<json>` per vector
Python 3.9 compatible."""
import json,os,re,sys

def pids(text):
    found=[]
    for line in text.split("\n"):
        head=re.match(r"^\s*(\d+)\s+(.*)$",line)
        if head and re.search(r"(?:^|[\s/\\])git(?:\.exe)?\"?\s+fsmonitor--daemon\s+run(?:\s|$)",head.group(2)): found.append(int(head.group(1)))
    return found

def socket(text):
    suffix="/.git/fsmonitor--daemon.ipc"
    for line in text.split("\n"):
        if line.startswith("n/") and line.endswith(suffix): return line[1:-len(suffix)]
    return None

def dirs(text):
    blocks,current=[],None
    for line in text.split("\n"):
        if not line: continue
        key,value=line[0],line[1:]
        if key in "pf":
            current={"fd":value if key=="f" else None,"type":None}
            blocks.append(current)
        elif current is not None and key=="t": current["type"]=value
        elif current is not None and key=="n": current["name"]=value
    for block in blocks:
        if block["fd"] is not None and block["fd"].isdigit() and block["type"]=="DIR" and block.get("name","").startswith("/"): return block["name"]
    return None

def bound(vector):
    own=os.path.normpath(vector["worktree"])
    for daemon in vector["daemons"]:
        if daemon["worktree"] is None or os.path.normpath(daemon["worktree"])!=own: continue
        size=vector["bytes"].get(str(daemon["pid"]))
        if size is None: continue
        return {"pid":daemon["pid"],"bytes":size,"stopped":size>vector["maximum"]}
    return None

if __name__=="__main__":
    data=json.load(open(sys.argv[1],encoding="utf8"))
    out=["pids:%s:%s"%(v["id"],json.dumps(pids(v["text"]))) for v in data["listings"]]
    out+=["socket:%s:%s"%(v["id"],json.dumps(socket(v["text"]),ensure_ascii=False)) for v in data["sockets"]]
    out+=["dirs:%s:%s"%(v["id"],json.dumps(dirs(v["text"]),ensure_ascii=False)) for v in data["dirs"]]
    out+=["bound:%s:%s"%(v["id"],json.dumps(bound(v),sort_keys=True)) for v in data["bounds"]]
    sys.stdout.buffer.write(("\n".join(out)+"\n").encode("utf8"))
