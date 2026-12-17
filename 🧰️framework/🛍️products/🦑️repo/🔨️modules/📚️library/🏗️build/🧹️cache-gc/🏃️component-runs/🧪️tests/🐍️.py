"""🐍️ Independent oracle for the retirement of component runs: reads the facts of every case and prints what is retired, what is trimmed to its report and why the rest stays."""
import json,re,sys
MINIMUM_AGE,RETENTION,MAXIMUM,PATTERN=int(sys.argv[1]),int(sys.argv[2]),int(sys.argv[3]),sys.argv[4]
def decide(facts):
    retire,trim,keep=[],[],{}
    for row in sorted(facts["present"],key=lambda r:r["name"]):
        name,age,state=row["name"],row["ageMs"],row["state"]
        expired=age>=RETENTION
        if re.fullmatch(PATTERN,name) is None:keep[name]="foreign"
        elif state=="live":keep[name]="live"
        elif age<MINIMUM_AGE:keep[name]="young"
        elif state=="unknown" and not expired:keep[name]="unowned"
        elif state=="settled" and not row["trimmable"] and not expired:keep[name]="report"
        elif len(retire)+len(trim)>=MAXIMUM:keep[name]="deferred"
        elif state=="settled" and row["trimmable"] and not expired:trim.append(name)
        else:retire.append(name)
    return {"retire":retire,"trim":trim,"keep":keep}
print(json.dumps([decide(case["facts"]) for case in json.load(sys.stdin)["cases"]]))
