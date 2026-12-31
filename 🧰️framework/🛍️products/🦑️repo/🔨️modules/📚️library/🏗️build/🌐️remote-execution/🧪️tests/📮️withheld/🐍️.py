"""📮️ Independent Python oracle of `🔣️.json`: what keeps a machine from a gate job, and that a scheduler whose report schema does not know `withheld` yet refuses a report that carries it. Usage: python3 -I 🐍️.py <schema of the wire>"""
import json,os,sys
HERE=os.path.dirname(os.path.abspath(__file__))
F=json.load(open(os.path.join(HERE,"🔣️.json"),encoding="utf8"))
W=json.load(open(sys.argv[1],encoding="utf8"))["definitions"]["NeedReport"]
NEED=json.load(open(os.path.join(HERE,"..","🏷️refusal-cause","🔣️.json"),encoding="utf8"))["report"]["need"]
BEFORE=set(W["properties"])-{"withheld"}
order=["draining","compiler","disk","cache","load"]

def before(row):
    need=dict(NEED,**({} if row["withheld"] is None else {"withheld":row["withheld"]}))
    return W["additionalProperties"] is not False or not set(need)-BEFORE

print(json.dumps({"withheld":[[cause for cause in order if row["facts"].get(cause)] for row in F["withheld"]],"before":[before(row) for row in F["before"]]}))
