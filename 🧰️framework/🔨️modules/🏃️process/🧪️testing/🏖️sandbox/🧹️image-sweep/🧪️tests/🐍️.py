#!/usr/bin/env python3
"""Independent Python replay of the sandbox image sweep rules: which attached image belongs to which sandbox, whether a sandbox still lives and which parents the layout can choose. usage: 🐍️.py SCHEMA FIXTURE (exit 1 and a mismatch list on any difference). The TypeScript implementation and this oracle share only the declared protocol and the fixture."""
import json,posixpath,re,sys

def sandbox_of(protocol,image):
    name=re.compile(protocol["sandboxName"])
    best=None
    for segment in protocol["sandboxSegments"]:
        at=image.find(segment)
        if at<0 or (best is not None and at>=best[0]): continue
        rest=image[at+len(segment):]
        first=rest.split("/")[0]
        if name.search(first) and len(rest)>len(first): best=(at,image[:at+len(segment)]+first)
    return None if best is None else best[1]

def classify(protocol,image,alive):
    sandbox=sandbox_of(protocol,image)
    if sandbox is not None: return ("ours" if alive else "leaked"),sandbox
    return ("ours" if protocol["ourSegment"] in image else "foreign"),None

def lives(protocol,owner,age):
    return age<=protocol["ownerlessGraceMilliseconds"] if owner=="none" else owner=="alive"

def parents(case):
    join=posixpath.join
    env=case["environment"]
    private_short=join(case["temporary"] if case["platform"]=="win32" else "/tmp","sg")
    roots=list(case["extra"])+[env[k] for k in ("SEMIO_PRIVATE_REPOSITORY_PARENT","SEMIO_TEST_ARTIFACT_DIR") if k in env]+[private_short,join(case["short"],"sg")]
    sessions=[join(case["temporary"],"st"),join(case["short"],"st"+case["uid"])]
    unique=lambda rows:list(dict.fromkeys(rows))
    return unique(roots),unique(sessions)

def main():
    schema=json.load(open(sys.argv[1],encoding="utf8"))
    protocol=schema["definitions"]["Protocol"]["const"]
    fixture=json.load(open(sys.argv[2],encoding="utf8"))
    bad=[]
    for row in fixture["classification"]:
        got=classify(protocol,row["image"],row["alive"])
        if got!=(row["kind"],row["sandbox"]): bad.append(("classification",row["id"],got))
    for row in fixture["liveness"]:
        if lives(protocol,row["owner"],row["ageMilliseconds"])!=row["alive"]: bad.append(("liveness",row["id"]))
    for row in fixture["parents"]:
        got=parents(row)
        if got!=(row["roots"],row["sessions"]): bad.append(("parents",row["id"],got))
    for line in bad: print(json.dumps(line,ensure_ascii=False))
    sys.exit(1 if bad else 0)

main()
