"""🏷️ Independent Python oracle of `🔣️.json`: what keeps a machine from a gate action, that a ledger room of 0 refuses every need, the sentences, and that placement and shortage count stand as they did while the ledger room was part of `admits`. Usage: python3 -I 🐍️.py <schema of the need>"""
import json,os,sys
HERE=os.path.dirname(os.path.abspath(__file__))
F=json.load(open(os.path.join(HERE,"🔣️.json"),encoding="utf8"))
T=json.load(open(sys.argv[1],encoding="utf8"))["definitions"]["Texts"]["const"]
W=json.load(open(sys.argv[2],encoding="utf8"))["definitions"]["NeedReport"]
W["properties"]["withheld"]=json.load(open(sys.argv[3],encoding="utf8"))
FLOOR=F["floorMegabytes"]

def fill(language,key,**values):
    text=T[language][key]
    for name,value in values.items():text=text.replace("{%s}"%name,str(value))
    return text

def decide(row):
    room=row["available"]-FLOOR-row["ungrown"]
    if room<row["need"]:return {"reason":"memory"}
    if row["need"]<=row["ledger"]-row["ungrown"]:return {"reason":"admit"}
    key="ledger-ungrown" if row["ungrown"] else "ledger"
    values={"class":F["class"],"need":row["need"],"ledger":row["ledger"],"limit":"memory","ungrown":row["ungrown"],"left":max(0,row["ledger"]-row["ungrown"]),"room":room,"floor":FLOOR}
    return {"reason":"ledger","en":fill("en",key,**values),"de":fill("de",key,**values)}

def why(row):
    def one(language):
        if row["refused"]:return fill(language,"gate-refused",cause=row["refused"])
        if not row["withheld"]:return fill(language,"withheld-unknown")
        return fill(language,"withheld",causes=", ".join(fill(language,"cause-"+cause) for cause in row["withheld"]))
    return {"en":one("en"),"de":one("de")}

def placed(row):
    need,run=F["shortage"]["need"],F["shortage"]["run"]
    if row["withheld"] or row["ledger"]==0:return {"soonest":None,"headroom":False}
    room=row["available"]-FLOOR
    short=need-room if room<need else max(0,need-row["ledger"])
    return {"soonest":run["expectedMs"]-run["elapsedMs"] if 0<short<=run["megabytes"] else None,"headroom":short==0}

def accepted(row):
    need=dict(F["report"]["need"],**({} if row["withheld"] is None else {"withheld":row["withheld"]}))
    if set(need)-set(W["properties"]) or set(W["required"])-set(need):return False
    rule=W["properties"].get("withheld",{})
    return "withheld" not in need or len(need["withheld"])>=rule["minItems"] and all(cause in rule["items"]["enum"] for cause in need["withheld"])

print(json.dumps({"accepted":[accepted(row) for row in F["accepted"]],"decisions":[decide(row) for row in F["decisions"]],"why":[why(row) for row in F["why"]],"shortage":[placed(row) for row in F["shortage"]["cases"]]}))
