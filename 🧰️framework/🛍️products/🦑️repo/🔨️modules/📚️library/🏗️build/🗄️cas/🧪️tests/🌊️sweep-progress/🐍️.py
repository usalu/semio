import json,os,sys

def main():
    case=json.load(sys.stdin)
    root=case["root"];now=case["nowMs"];min_age=case["minAgeMs"];fan=case["fanOut"]
    ledger={}
    ledger_root=os.path.join(root,"v1","l")
    if os.path.isdir(ledger_root):
        for shard in os.listdir(ledger_root):
            for name in os.listdir(os.path.join(ledger_root,shard)):
                with open(os.path.join(ledger_root,shard,name)) as handle:
                    for line in handle:
                        line=line.strip()
                        if not line:continue
                        event=json.loads(line)
                        ledger[event["d"]]=max(ledger.get(event["d"],-1),event["t"])
    pinned=set()
    pin_root=os.path.join(root,"v1","p")
    if os.path.isdir(pin_root):
        for name in os.listdir(pin_root):
            if not name.endswith(".json") or name.startswith("."):continue
            with open(os.path.join(pin_root,name)) as handle:
                pin=json.load(handle)
            if pin["expiresAtMs"]>now:pinned.update(pin["digests"])
    leased=set()
    lease_root=os.path.join(root,"v1","x")
    if os.path.isdir(lease_root):
        for name in os.listdir(lease_root):
            if not name.endswith(".jsonl"):continue
            with open(os.path.join(lease_root,name)) as handle:
                for line in handle:
                    line=line.strip()
                    if not line:continue
                    row=json.loads(line)
                    if min(row["u"],row["a"]+case["requesterLeaseMs"])>now:leased.add(row["d"])
    removable={};protected={}
    objects=os.path.join(root,"v1","o")
    for shard in sorted(os.listdir(objects)):
        for name in sorted(os.listdir(os.path.join(objects,shard))):
            path=os.path.join(objects,shard,name);digest=shard+name;info=os.lstat(path)
            access=max(info.st_mtime*1000,ledger.get(digest,0))
            reason=None
            if digest in pinned:reason="pinned"
            elif info.st_nlink>1:reason="linked"
            elif digest in leased:reason="leased"
            elif now-access<min_age:reason="young"
            if reason is None:removable[digest]=info.st_size
            else:protected[digest]=reason
    json.dump({"removable":removable,"protected":protected},sys.stdout)

main()
