#!/usr/bin/env python3
"""🐍️ Independent oracle of what the replica view of `../🟦️.ts` must answer from a fleet store. It shares no code with it: it reads the raw `v1/origins/<origin>/ready.json` files and prints one JSON document with the Ready peers per platform and the readiness of every origin.
usage: 🐍️.py <store> <nowMs> <self-origin>
Python 3.9 compatible."""
import json,os,sys
OFFLINE_MS=600000
PLATFORMS={"win32-x64":"windows","linux-x64":"linux"}
def liveness(directory,now):
    try:
        status=json.load(open(os.path.join(directory,"ready.json"),encoding="utf8"))
    except (OSError,ValueError):
        return "absent",None
    updated=status.get("updatedMs")
    if not isinstance(updated,(int,float)) or isinstance(updated,bool): return "absent",None
    if now-updated>=OFFLINE_MS: return "offline",status.get("platform")
    if status.get("ready") is True: return "ready",status.get("platform")
    return "working",status.get("platform")
def main(store,now,origin):
    base=os.path.join(store,"v1","origins")
    names=sorted(n for n in os.listdir(base) if os.path.isdir(os.path.join(base,n)) and not n.endswith("-server"))
    rows={n:liveness(os.path.join(base,n),now) for n in names}
    peers={key:sorted(n for n,(state,platform) in rows.items() if n!=origin and state=="ready" and platform==value) for key,value in PLATFORMS.items()}
    own=rows.get(origin)
    ready={"ready":own[0]=="ready","detail":own[0]} if own is not None else {"ready":False,"detail":"no readiness record"}
    print(json.dumps({"peers":peers,"ready":ready,"count":len(rows)},sort_keys=True))
main(sys.argv[1],int(sys.argv[2]),sys.argv[3])
