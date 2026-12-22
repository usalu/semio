#!/usr/bin/env python3
"""🐍️ Independent oracle of the fleet host readiness. It shares no code with `../../🔐️consent/🏠️host/🚦️readiness`: it decides the typed state of the host, the required and pending Files & Folders entries and why a grant is unknown, tells a network volume from the mount table, and predicts the scenarios of a fake home, all from the language-agnostic vectors `🔣️.json`.
usage: 🐍️.py check   every vector holds (exit 0) or the first mismatch is printed (exit 1)
Python 3.9 compatible."""
import json,os,re,sys,unittest
HERE=os.path.dirname(os.path.abspath(__file__))
FOLDERS={"Documents":"documents-folder","Desktop":"desktop-folder","Downloads":"downloads-folder"}
NETWORK={"nfs","smbfs","afpfs","webdav"}

def vectors():
    with open(os.path.join(HERE,"🔣️.json"),encoding="utf-8") as handle: return json.load(handle)

def decide(i):
    if i["platform"]!="darwin": return {"state":"not-applicable","cause":"platform"}
    ensured=i["ensured"]
    if ensured["state"]=="unsupported": return {"state":"not-applicable","cause":"off"}
    if ensured["state"]=="failed": return {"state":"missing","cause":ensured["cause"],"reason":ensured["reason"]}
    required=([FOLDERS[i["folder"]]] if i.get("folder") else [])+(["network-volumes"] if i["network"] else [])
    state="built" if ensured["state"]=="built" else "present"
    if not required: return {"state":state,"required":[],"grant":"given"}
    if not i["underHost"]: return {"state":state,"required":required,"grant":"unknown","unknown":"not-under-host"}
    pending=[]
    if i.get("folder") and i.get("documents") in ("denied","waiting"): pending.append(FOLDERS[i["folder"]])
    if i["network"] and i.get("store") in ("denied","waiting-for-consent"): pending.append("network-volumes")
    if pending: return {"state":"grant-pending","required":required,"grant":"pending","pending":pending}
    if i["network"] and i.get("store")!="ok": return {"state":state,"required":required,"grant":"unknown","unknown":"store-unanswered"}
    return {"state":state,"required":required,"grant":"given"}

def network_volume(path,table):
    best=None
    for line in table.splitlines():
        found=re.match(r"^.+? on (.+) \(([^,)]+)",line)
        if not found: continue
        point,kind=found.group(1),found.group(2).strip()
        inside=path==point or path.startswith(point if point.endswith("/") else point+"/")
        if inside and (best is None or len(point)>len(best[0])): best=(point,kind)
    return best is not None and best[1] in NETWORK

def scenario(row):
    if row["home"]=="host": return {"state":"present"}
    if row["compiler"]: return {"state":"built"}
    return {"state":"missing","cause":"compiler","reasonContains":"command line tools"}

class Vectors(unittest.TestCase):
    def test_decisions(self):
        for row in vectors()["decisions"]: self.assertEqual(decide(row["input"]),row["expected"],row["name"])
    def test_mounts(self):
        for row in vectors()["mounts"]: self.assertEqual(network_volume(row["path"],row["table"]),row["network"],row["name"])
    def test_scenarios(self):
        for row in vectors()["scenarios"]: self.assertEqual(scenario(row),row["expected"],row["name"])

if __name__=="__main__":
    sys.argv=[sys.argv[0]]
    unittest.main(verbosity=1)
