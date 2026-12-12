from pathlib import Path
import json,sqlite3

def decision(x):
    if all(x[k] for k in ("owner","current","exclusive","publisherStarted","publisherLive","ready")) and x["reserved"]==5632 and not x["runnerStarted"] and not x["cancelled"]:
        return "start-runner", []
    out=[]
    if x["runnerStarted"]: out += ["stop-runner","join-runner"]
    if x["publisherStarted"]:
        if x["publisherLive"]: out.append("stop-publisher")
        out.append("join-publisher")
    return "refuse",out+["release-envelope"]

rows=json.loads((Path(__file__).parent/"browser-combined-lifecycle.vectors.json").read_text()); db=sqlite3.connect(":memory:")
for row in rows:
    x=row["input"]; args=[x[k] for k in ("owner","current","exclusive","publisherStarted","publisherLive","ready","reserved","runnerStarted","cancelled")]; allowed=db.execute("select ? and ? and ? and ? and ? and ? and ? = 5632 and not ? and not ?",args).fetchone()[0]; oracle="start-runner" if allowed else "refuse"; actual,cleanup=decision(x); assert actual==oracle==row["decision"],row["name"]; assert cleanup==row["cleanup"],row["name"]
print(len(rows),"neutral lifecycle decisions match SQLite and ordered cleanup vectors")
