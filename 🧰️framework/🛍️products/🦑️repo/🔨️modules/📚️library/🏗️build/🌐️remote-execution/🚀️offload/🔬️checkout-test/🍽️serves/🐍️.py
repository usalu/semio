"""🍽️ Independent model of the serve verdict: decides serves, reason, detail and both sentences with Python `re` from the schema, the vectors and the remote-operation schema (its recovery capabilities) given as arguments.
@see ./🧬️schema/🔣️.json
@see ./🧪️vectors.json
@see ../../🛰️remote-operation/🧬️schema/🔣️.json
"""
import json,re,sys
SCHEMA=json.load(open(sys.argv[1],encoding="utf-8"))["definitions"]
POLICY,TEXTS=SCHEMA["Policy"]["const"],SCHEMA["Texts"]["const"]
VECTORS=json.load(open(sys.argv[2],encoding="utf-8"))
RECOVERY=set(json.load(open(sys.argv[3],encoding="utf-8"))["policy"]["recovery"]["capabilities"])

def bounded(text):
    return re.sub(r"\s+"," ",text).strip()[-POLICY["maximumDetailCharacters"]:]

def sentence(language,reason,values):
    text=re.sub(r" \(\{(\w+)\}\)",lambda m:"" if values.get(m.group(1),"")=="" else m.group(0),TEXTS[language][reason])
    return re.sub(r"\{(\w+)\}",lambda m:values.get(m.group(1),""),text)

def result(serves,reason,detail,values=None):
    values=dict({"detail":detail},**(values or {}))
    return {"serves":serves,"reason":reason,"detail":detail,"en":sentence("en",reason,values),"de":sentence("de",reason,values)}

def serves(row):
    base=judge(row)
    job=row["job"]
    if not base["serves"] and job is not None and job["capability"] in RECOVERY:
        return result(True,"recovery",base["reason"],{"operation":job["operation"]})
    return base

def judge(row):
    implementation,previous,readiness=row["implementation"],row["previous"],row["readiness"]
    if readiness is not None and not readiness["ready"]:
        return result(False,"not-ready",bounded(readiness["detail"]))
    if implementation["state"]=="sealed":
        return result(True,"sealed","")
    if previous is not None and previous["serves"]:
        failure=implementation if implementation["state"]=="failed" else previous.get("failure")
        behind=str(max(0,(row["nowMs"]-previous.get("sinceMs",row["nowMs"]))//1000))
        return result(True,"previous",previous["state"],{"state":previous["state"][:12],"seconds":behind,"cause":bounded(failure["detail"]) if failure else ""})
    waited=implementation.get("memory")
    if waited is not None:
        seconds=waited["seconds"] if "seconds" in waited else max(0,(waited["waitedMs"]+row["nowMs"]-waited["atMs"])//1000)
        return result(False,"waiting-memory",bounded(waited["line"]),{"seconds":str(seconds)})
    if implementation["state"]=="promoting":
        seconds=str(max(0,(row["nowMs"]-implementation["sinceMs"])//1000))
        return result(False,"promoting",seconds,{"seconds":seconds})
    return result(False,"promotion-failed",bounded(implementation["detail"]))

print(json.dumps({"verdicts":[serves(row["input"]) for row in VECTORS["verdicts"]],"retry":[row["nowMs"]-row["atMs"]>=POLICY["promotionRetryMilliseconds"] for row in VECTORS["retry"]]},ensure_ascii=False))
