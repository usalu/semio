"""🐍️ Independent oracle for the retirement of source-cut products: reads the facts of every case and prints what is retired and why the rest stays, and the bilingual notice of every reported outcome."""
import json,re,sys
MINIMUM_AGE,MAXIMUM,ID=int(sys.argv[1]),int(sys.argv[2]),int(sys.argv[3])
MESSAGES=json.load(open(sys.argv[4],encoding="utf8"))["properties"]["policy"]["properties"]["messages"]["properties"]
def decide(facts):
    live=None if facts["live"] is None else set(facts["live"])
    retire,keep=[],{}
    for row in sorted(facts["present"],key=lambda r:r["name"]):
        name=row["name"]
        if re.fullmatch(r"[0-9a-f]{64}",name) is None:keep[name]="foreign"
        elif live is None:keep[name]="live-unknown"
        elif name[:ID] in live:keep[name]="live"
        elif row["ageMs"]<MINIMUM_AGE:keep[name]="young"
        elif len(retire)>=MAXIMUM:keep[name]="deferred"
        else:retire.append(name)
    return {"retire":retire,"keep":keep}
def size(n):
    if n<1024:return "%d B"%n
    v,i=float(n),-1
    while True:
        v/=1024;i+=1
        if v<1024 or i==3:break
    return "%.2f %s"%(v,["KiB","MiB","GiB","TiB"][i])
def line(lang,key,**values):
    t=MESSAGES[key]["properties"][lang]["const"]
    for k,v in values.items():t=t.replace("{"+k+"}",str(v))
    return t
def notice(row):
    o,scope=row["outcome"],row["scope"]
    key={"retired":"reclaimedLaunch" if scope=="launch" else "reclaimedAdmission","busy":"busy","unknown":"unknown","failed":"failed","unreceipted":"unreceipted"}.get(o["status"])
    if key is None:return {"en":"","de":""}
    values={"count":o["count"],"bytes":size(o["bytes"]),"reason":o.get("reason","")}
    return {lang:line(lang,key,**values) for lang in("en","de")}
AREAS=set(json.load(open(sys.argv[4],encoding="utf8"))["properties"]["policy"]["properties"]["collectingAreas"]["const"])
def languages(command):
    only,excepted=command["only"],command["except"]
    wanted=command["operation"]=="gc" and (AREAS&set(only) if only is not None else "products" not in (excepted or []))
    return ([command["language"]] if command["language"] else ["en","de"]) if wanted else []
data=json.load(sys.stdin)
print(json.dumps({"verdicts":[decide(case["facts"]) for case in data["cases"]],"notices":[notice(row) for row in data["notices"]],"selections":[languages(row["command"]) for row in data["selections"]],"skipped":[row["backing"] is not None and not row["receipt"] for row in data["partitions"]]}))
