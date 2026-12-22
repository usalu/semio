"""🐍️ Independent oracle for the retirement of superseded published build outputs: reads the facts of every case and prints what is retired and why the rest stays."""
import json,re,sys
PATTERN,MODES,MINIMUM_AGE,KEEP,MAXIMUM=sys.argv[1],json.loads(sys.argv[2]),int(sys.argv[3]),int(sys.argv[4]),int(sys.argv[5])
def decide(facts):
    rows=[dict(row,id=row["key"]+"/"+row["mode"]) for row in facts["present"]]
    valid=lambda row:re.fullmatch(PATTERN,row["key"]) is not None and row["mode"] in MODES
    groups={}
    for row in rows:
        if valid(row) and row["published"] and row["owner"] is not None:groups.setdefault((row["owner"],row["mode"]),[]).append(row)
    rank={}
    for members in groups.values():
        for position,row in enumerate(sorted(members,key=lambda r:(r["ageMs"],r["id"]))):rank[row["id"]]=position
    retire,keep=[],{}
    for row in sorted(rows,key=lambda r:r["id"]):
        name=row["id"]
        if not valid(row):keep[name]="foreign"
        elif row["published"] and row["owner"] is None:keep[name]="unowned"
        elif row["published"] and rank[name]<KEEP:keep[name]="newest"
        elif row["ageMs"]<MINIMUM_AGE:keep[name]="young"
        elif len(retire)>=MAXIMUM:keep[name]="deferred"
        else:retire.append(name)
    return {"retire":retire,"keep":keep}
print(json.dumps([decide(case["facts"]) for case in json.load(sys.stdin)["cases"]]))
