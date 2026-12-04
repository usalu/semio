import json,os,sys
rows=json.load(open(os.path.join(os.path.dirname(os.path.abspath(__file__)),"🔣️.json")))["rows"]
def decide(first,relieved,second):
    if first is None: return "adopted",0
    if first!="retained-quota": return "degraded",0
    if not relieved: return "degraded",1
    return ("degraded" if second is not None else "adopted"),1
bad=[r["name"] for r in rows if decide(r["first"],r["relieved"],r["second"])!=(r["outcome"],r["relieves"])]
print("oracle rows",len(rows),"disagree",bad)
sys.exit(1 if bad else 0)
