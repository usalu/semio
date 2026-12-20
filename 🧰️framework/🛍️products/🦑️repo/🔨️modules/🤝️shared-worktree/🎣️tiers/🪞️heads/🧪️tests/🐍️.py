#!/usr/bin/env python3
"""🐍️ Independent oracle of the replica head divergence self-check. It shares no code with `../🟨️.mjs` or `../🦀️.rs`: it reads the same language-agnostic fixture, derives the summaries, relations, comparisons, findings and heal verdicts again and fails on any mismatch. The FNV-1a vectors of the fixture are the published test vectors of the algorithm.
usage: 🐍️.py            exit 0 when every vector agrees, 1 on any mismatch. Python 3.9 compatible."""
import json,os,sys
HERE=os.path.dirname(os.path.abspath(__file__))
FIXTURE=json.load(open(os.path.join(HERE,"🧫️fixtures","🔣️.json"),encoding="utf8"))
SCHEMA=json.load(open(os.path.join(HERE,"..","🧬️schema","🔣️.json"),encoding="utf8"))
POLICY=SCHEMA["definitions"]["Policy"]["const"]
failures=[]

def check(ok,message):
    if not ok: failures.append(message)

def fnv32(data):
    h=0x811c9dc5
    for byte in data:
        h^=byte
        h=(h*0x01000193)&0xffffffff
    return h

def fmix32(h):
    h^=h>>16
    h=(h*0x85ebca6b)&0xffffffff
    h^=h>>13
    h=(h*0xc2b2ae35)&0xffffffff
    h^=h>>16
    return h

def bucket_of(path): return fnv32(path.encode("utf8"))&(POLICY["bucketCount"]-1)

def term(path,hlc): return fmix32(fnv32((path+"\0"+hlc).encode("utf8")))

def root_of(buckets):
    h=0xcbf29ce484222325
    for byte in buckets.encode("ascii"):
        h^=byte
        h=(h*0x100000001b3)&0xffffffffffffffff
    return "%016x"%h

def summary(rows,limit):
    cells=[0]*POLICY["bucketCount"]
    for row in rows: cells[bucket_of(row["path"])]^=term(row["path"],row["hlc"])
    buckets="".join("%08x"%cell for cell in cells)
    listed=[row for row in rows if len(row["path"].encode("utf8"))<=POLICY["maximumPathBytes"]]
    listed.sort(key=lambda row:row["path"])
    listed.sort(key=lambda row:row["hlc"],reverse=True)
    sample=[{"path":row["path"],"hlc":row["hlc"]} for row in listed[:limit]]
    full=len(listed)>limit
    return {"rows":len(rows),"root":root_of(buckets),"buckets":buckets,"floor":sample[-1]["hlc"] if full else "","sample":sample}

def relation(left,right):
    ahead=behind=False
    for origin in set(left)|set(right):
        a=left.get(origin,{"segment":0,"bytes":0});b=right.get(origin,{"segment":0,"bytes":0})
        x=(a["segment"],a["bytes"]);y=(b["segment"],b["bytes"])
        if x>y: ahead=True
        if x<y: behind=True
    if ahead and behind: return "apart"
    if ahead: return "ahead"
    return "behind" if behind else "equal"

def side(record,path):
    for row in record["sample"]:
        if row["path"]==path: return ("head",row["hlc"])
    return ("none",None) if record["floor"]=="" else ("below",record["floor"])

def compare(reference,other,maximum=POLICY["maximumPaths"]):
    rel=relation(other["cursors"],reference["cursors"])
    if rel in("behind","apart"): return {"relation":rel,"verdict":"unsettled","buckets":[],"paths":[]}
    buckets=[]
    if rel=="equal":
        if reference["root"]==other["root"]: return {"relation":rel,"verdict":"same","buckets":[],"paths":[]}
        width=POLICY["bucketHexWidth"]
        buckets=[i for i in range(POLICY["bucketCount"]) if reference["buckets"][i*width:(i+1)*width]!=other["buckets"][i*width:(i+1)*width]]
    paths=[]
    names=sorted(set(row["path"] for row in reference["sample"])|(set(row["path"] for row in other["sample"]) if rel=="equal" else set()))
    for path in names:
        if rel=="equal" and bucket_of(path) not in buckets: continue
        r=side(reference,path);o=side(other,path)
        if rel=="equal":
            if r[0]=="head" and o[0]=="head": differs=r[1]!=o[1]
            elif r[0]=="head" and o[0]=="none": differs=True
            elif r[0]=="none" and o[0]=="head": differs=True
            elif r[0]=="head" and o[0]=="below": differs=r[1]>o[1]
            elif r[0]=="below" and o[0]=="head": differs=o[1]>r[1]
            else: differs=False
        else:
            if r[0]!="head": differs=False
            elif o[0]=="head": differs=o[1]<r[1]
            elif o[0]=="below": differs=r[1]>o[1]
            else: differs=False
        if differs:
            paths.append({"path":path,"reference":r[1] if r[0]=="head" else None,"other":o[1] if o[0]=="head" else None,"bound":"reference" if r[0]=="below" else "other" if o[0]=="below" else None})
    verdict="diverged" if rel=="equal" or paths else "same"
    return {"relation":rel,"verdict":verdict,"buckets":buckets,"paths":paths[:maximum]}

def findings(records,now,limit):
    fresh=[]
    for item in records:
        if abs(item["ageMs"])>POLICY["freshMilliseconds"]: continue
        record=summary(item["rows"],limit);record["originId"]=item["originId"];record["cursors"]=item["cursors"]
        fresh.append(record)
    fresh.sort(key=lambda record:record["originId"])
    authority=next((record for record in fresh if record["originId"] in POLICY["authorityOrigins"]),None)
    groups={}
    for record in fresh: groups.setdefault(json.dumps(record["cursors"],sort_keys=True),[]).append(record)
    def majority(record):
        group=groups[json.dumps(record["cursors"],sort_keys=True)]
        tally={}
        for member in group: tally[member["root"]]=tally.get(member["root"],0)+1
        ranked=sorted(tally.items(),key=lambda item:(-item[1],item[0]))
        if ranked[0][1]<2 or (len(ranked)>1 and ranked[1][1]==ranked[0][1]): return None
        return next(member for member in group if member["root"]==ranked[0][0])
    out=[]
    for record in fresh:
        if authority is not None and record is authority: continue
        reference=authority;against="authority";result=compare(authority,record) if authority is not None else None
        if result is None or result["verdict"]=="unsettled":
            reference=majority(record);against="majority"
            result=compare(reference,record) if reference is not None and reference is not record else None
        if result is None or result["verdict"]!="diverged": continue
        out.append({"worker":record["originId"],"against":against,"reference":reference["originId"],"verdict":"diverged","buckets":result["buckets"],"paths":result["paths"]})
    return out

def excluded(path):
    if path=="" or path.startswith("/") or "\0" in path or "\\" in path or any(part in("","..",".") for part in path.split("/")): return True
    name=path.rsplit("/",1)[-1]
    return name in POLICY["excludedNames"] or any(path.startswith(prefix) for prefix in POLICY["excludedPrefixes"])

def heal(item):
    if excluded(item["path"]): return "excluded"
    if item["relation"] not in("equal","ahead"): return "unsettled"
    if item["referenceSha"] is None: return "no-head"
    if item["otherSha"] is None: return "unknown"
    if item["otherSha"]==item["referenceSha"]: return "same"
    if item["file"]!=item["referenceSha"]: return "moved"
    if item["older"]!="ok": return "not-older"
    if item["attested"]!="ok": return "unattested"
    if item["attempts"]>=POLICY["maximumAttempts"]: return "exhausted"
    if item["lastMs"] is not None and item["nowMs"]-item["lastMs"]<POLICY["cooldownMilliseconds"]: return "cooling"
    return "republish"

def record_of(side_,limit):
    record=summary(side_["rows"],limit);record["originId"]=side_["originId"];record["cursors"]=side_["cursors"]
    return record

for case in FIXTURE["hashes"]:
    check("%08x"%fnv32(case["text"].encode("utf8"))==case["fnv32"],"fnv32 %r"%case["text"])
    check(bucket_of(case["text"])==case["bucket"],"bucket %r"%case["text"])
for case in FIXTURE["summaries"]: check(summary(case["rows"],case["limit"])==case["expected"],"summary: "+case["name"])
for case in FIXTURE["relations"]: check(relation(case["left"],case["right"])==case["expected"],"relation: "+case["name"])
for case in FIXTURE["compares"]: check(compare(record_of(case["reference"],case["limit"]),record_of(case["other"],case["limit"]))==case["expected"],"compare: "+case["name"])
for case in FIXTURE["findings"]: check(findings(case["records"],case["nowMs"],case["limit"])==case["expected"],"findings: "+case["name"])
for case in FIXTURE["heals"]: check(heal(case["input"])==case["expected"],"heal: "+case["name"])
total=len(FIXTURE["hashes"])+len(FIXTURE["summaries"])+len(FIXTURE["relations"])+len(FIXTURE["compares"])+len(FIXTURE["findings"])+len(FIXTURE["heals"])
if failures:
    for line in failures: print("MISMATCH",line)
    sys.exit(1)
print("heads oracle: %d vectors, 0 mismatches"%total)
