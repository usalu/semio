"""🧮 Compare Cargo observations and physical registry artifacts across two admitted builds."""
from collections import Counter
import hashlib
import json
from pathlib import Path
import sys

def observations(path):
    rows={}
    for line in path.open():
        begin=line.find('{"reason":"compiler-artifact"')
        if begin<0:
            continue
        row=json.JSONDecoder().raw_decode(line[begin:])[0]
        if not row["package_id"].startswith("registry+"):
            continue
        for file in map(Path,row["filenames"]):
            if file.suffix==".rlib":
                key=(row["package_id"],row["target"]["name"],file.name)
                rows[key]=(file,row["fresh"])
    return rows

previous,current=map(observations,map(Path,sys.argv[1:3]))
counts=Counter()
evidence=[]
remaining=64*1024**2
for key in sorted(current.keys() & previous.keys()):
    a,old_fresh=previous[key]
    b,new_fresh=current[key]
    counts["sameRegistryLibraryName"]+=1
    counts["cargoFresh"]+=int(new_fresh)
    if not a.is_file() or not b.is_file():
        counts["missingPhysicalPair"]+=1
        continue
    if a.stat().st_size!=b.stat().st_size:
        counts["differentLength"]+=1
        continue
    size=a.stat().st_size
    if size*2>remaining:
        counts["outsideReadBudget"]+=1
        continue
    remaining-=size*2
    def digest(path):
        with path.open("rb") as source:
            return hashlib.file_digest(source,"sha256").hexdigest()
    before,after=map(digest,(a,b))
    counts["sameBytes" if before==after else "differentBytes"]+=1
    evidence.append({"name":a.name,"bytes":size,"previous":before,"current":after})
print(json.dumps({"previousRegistryLibraries":len(previous),"currentRegistryLibraries":len(current),"counts":counts,"physicallyChecked":evidence},indent=2))
