#!/usr/bin/env python3
"""Independent oracle of the owned-session sweep: reads the fixture and the schema and prints the tagged rows and the orphans as JSON. Usage: oracle.py <schema.json> <fixture.json>"""
import json,os,re,sys
schema=json.load(open(sys.argv[1],encoding="utf8"))["definitions"]["Session"]["const"]
fixture=json.load(open(sys.argv[2],encoding="utf8"))["darwin"]
variable=re.escape(schema["tokenVariable"])
tagged=[]
for line in fixture["text"].splitlines():
    match=re.match(r"^\s*(\d+)\s+(.*)$",line)
    if not match: continue
    found=re.search(r"(?:^|\s)"+variable+r"=(\d+)-(\d+)(?:\s|$)",match.group(2))
    if not found: continue
    if int(found.group(1))<=1: continue
    program=os.path.basename(match.group(2).split()[0])
    tagged.append({"pid":int(match.group(1)),"program":program,"owner":int(found.group(1))})
alive=set(fixture["alive"])
orphans=[row["pid"] for row in tagged if row["program"] in schema["sweepPrograms"] and row["owner"]>1 and row["owner"] not in alive]
print(json.dumps({"tagged":tagged,"orphans":orphans}))
