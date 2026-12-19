"""🐍️ Independent oracle of the emergency reclaim actions: plays the language-agnostic fixture (snapshot thinning arguments, idle-and-unheld verdict, platform filter, the closed list of tool caches and its safety rules, the selection of old lost-and-found rounds and the verdict of each tool cache) with the Python standard library only and prints one mismatch per line.
@see ../🧫️fixtures/🔣️.json
"""
import json,os,sys
HERE=os.path.dirname(os.path.abspath(__file__))
F=json.load(open(os.path.join(HERE,"..","🧫️fixtures","🔣️.json"),encoding="utf-8"))
SCHEMA=json.load(open(os.path.join(HERE,"..","..","..","..","🧬️schema","🔣️.json"),encoding="utf-8"))
E=SCHEMA["definitions"]["Policy"]["const"]["disk"]["emergency"]
bad=[]

def thin(policy,free,target):
    if free is None: return None
    need=min(policy["maximumBytes"],max(policy["minimumBytes"],target-free))
    return ["thinlocalsnapshots",policy["mount"],str(need),str(policy["urgency"])]

for c in F["thin"]:
    if thin(c["policy"],c["free"],c["target"])!=c["expect"]: bad.append("thin: "+c["name"])

def verdict(holders,partial,newest,now,age):
    if holders is None: return "holders-unknown"
    if holders: return "held"
    if partial: return "timed-out"
    return "young" if now-newest<age else "take"

for c in F["verdict"]:
    if verdict(c["holders"],c["partial"],c["newestMs"],c["nowMs"],c["age"])!=c["expect"]: bad.append("verdict: "+c["name"])
for c in F["applies"]:
    if (c["platforms"] is None or c["platform"] in c["platforms"])!=c["expect"]: bad.append("applies")

L=F["closedList"]
if sorted(x["id"] for x in E["caches"])!=sorted(L["ids"]): bad.append("closed list ids differ")
for x in E["caches"]:
    if not any(x["path"][:len(p)]==p for p in L["prefixes"]): bad.append("outside the known tool cache roots: "+x["id"])
    if x["path"][0] in ("Documents","Desktop","Downloads","Pictures","Movies","Music"): bad.append("user documents: "+x["id"])
    if not x["en"] or not x["de"]: bad.append("label: "+x["id"])
for i,p in L["required"].items():
    if next(x["path"] for x in E["caches"] if x["id"]==i)!=p: bad.append("path: "+i)
if E["lost"]!=L["lost"] or E["runs"]!=L["runs"] or E["cacheAgeMilliseconds"]!=L["cacheAgeMilliseconds"]: bad.append("lost, runs or cache age differ")

rows=F["leftovers"]
for c in rows["children"]:
    got="removed" if c["ageDays"]>=rows["days"] and not c["held"] else "kept"
    if got!=c["expect"]: bad.append("leftover: "+c["name"])
for c in F["caches"]:
    idle=c["ageMinutes"]*60000>=L["cacheAgeMilliseconds"]
    got="removed" if idle and not c["held"] else "kept"
    if got!=c["expect"]: bad.append("cache: "+c["id"])

import re
S=F["setup"]
if E["setup"]!=L["setup"]: bad.append("setup policy differs")
def setup_goes(c):
    if not c["joined"] or not re.search(E["setup"]["origin"],c["origin"]): return False
    if c["folder"]!=E["setup"]["name"].replace("{origin}",c["origin"]): return False
    return not c["link"] and not c["git"] and not c["held"] and c["ageDays"]>=E["setup"]["days"]
for c in S["cases"]:
    if ("removed" if setup_goes(c) else "kept")!=c["expect"]: bad.append("setup: "+c["name"])

RU=F["rust"]
if RU["policy"]!=E["rustContents"]: bad.append("rustContents policy differs")
for x in RU["policy"]["trees"]:
    if x["directory"][0] not in ("b","t","u"): bad.append("rust tree outside the compiler folders: "+x["id"])
if RU["policy"]["partition"]!=["b","r"] or RU["policy"]["mounted"]!="m": bad.append("rust partition")
for x in E["partitions"]:
    if x["id"]=="rust" and x["directory"]!=RU["policy"]["partition"]: bad.append("rust partition differs from the partitions list")

def rust_verdict(c):
    if c["link"]: return "link"
    if c["nowMs"]-c["mtimeMs"]<c["idle"]: return "young"
    if c["leased"] is None: return "leases-unknown"
    if c["leased"]: return "leased"
    return verdict(c["holders"],c["partial"],c["newestMs"],c["nowMs"],c["idle"])

for c in RU["verdicts"]:
    if rust_verdict(c)!=c["expect"]: bad.append("rust verdict: "+c["name"])
O=F["overlay"]

def overlay_verdict(c):
    if not c["present"]: return "absent"
    if c["mounted"] is None or c["holders"] is None: return "holders-unknown"
    if c["mounted"] and not c["identified"]: return "foreign"
    if c["landLive"]: return "land-active"
    if c["mounted"] and c["holders"]: return "held"
    return "take"

for c in O["verdict"]:
    if overlay_verdict(c)!=c["expect"]: bad.append("overlay verdict: "+c["name"])
H=O["holders"]
got=sorted({r["pid"] for r in H["rows"] if r["pid"] not in H["self"] and any(r["path"]==root or r["path"].startswith(root+"/") for root in H["roots"])})
if got!=H["expect"]: bad.append("overlay holders")
for key,value in {"directory":".lv","images":[".lv.sparseimage",".lv.asif"],"lock":".lv.lock","identities":[".semio-overlay-volume",".metadata_never_index","o"],"helpers":["diskimages-helper","diskimagesiod"]}.items():
    if E["overlayVolume"][key]!=O["policy"][key]: bad.append("overlay policy: "+key)
print("\n".join(bad))
sys.exit(1 if bad else 0)
