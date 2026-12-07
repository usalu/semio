#!/usr/bin/env python3
"""🐍️ Independent oracle of the kill record: the JSON line of every row of `cases.tsv` (at, pid, ppid, target, signal, reason, command; an empty target or signal is absent, `\\t` in a command is a tab). Usage: oracle.py <cases.tsv>"""
import json,sys
for row in open(sys.argv[1],encoding="utf8").read().splitlines():
    at,pid,ppid,target,signal,reason,command=row.split("\t")
    record={"version":1,"at":int(at),"pid":int(pid),"ppid":int(ppid),"command":command.replace("\\t","\t"),"reason":reason}
    if target:record["target"]=int(target)
    if signal:record["signal"]=signal
    print(json.dumps(record,separators=(",",":"),ensure_ascii=False))
