"""🧹️ Oracle of the reaper prune fixture: the same rule over Python sets, printed per row for the comparison with `expected`."""
import json,sys
def prune(pinned,floor,alive,entries):
    if len(pinned)<max(entries,floor*2):return pinned,floor
    left=[pid for pid in pinned if pid in alive];return left,len(left)
out=[]
for row in json.load(open(sys.argv[1],encoding="utf8"))["rows"]:
    if "turns" in row:
        pinned,floor,largest=[],0,0
        for pid in range(1,row["turns"]+1):
            pinned,floor=prune(pinned,floor,set(),row["pruneEntries"]);pinned=pinned+[pid];largest=max(largest,len(pinned))
        out.append({"name":row["name"],"actual":{"largest":largest}})
    else:
        left,floor=prune(row["pinned"],row["floor"],set(row["alive"]),row["pruneEntries"])
        out.append({"name":row["name"],"actual":{"left":left,"floor":floor}})
print(json.dumps(out))
