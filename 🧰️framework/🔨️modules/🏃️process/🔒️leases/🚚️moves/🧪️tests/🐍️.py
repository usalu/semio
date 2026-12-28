"""🐍️ Independent model of the guarded move: from the answers of the check, the old names that exist and whether moving back works, it derives what is asked and called, whether the content moved and the message with its values; and which leases count for a partition."""
import json,math,sys
CLOCK=int(sys.argv[4])
QUIET=int(sys.argv[1]);PARTITION,TARGET=sys.argv[2],sys.argv[3]
def stay(answer):
    if answer["state"]=="unknown":return "unchecked",{"reason":answer["reason"]}
    for kinds,key in((("open-file","working-directory"),"process"),(("lock",),"lock"),(("lease",),"lease"),(("recent-write",),"written")):
        found=[row for by in kinds for row in answer["holders"] if row["by"]==by]
        if found:break
    first=found[0]
    if key=="written":
        age=first.get("ageMs",0)
        return key,{"path":first["path"],"minutes":age//60000,"again":max(1,math.ceil((QUIET-age)/60000))}
    who=lambda row:str(row.get("pid",row["by"]+row["path"]))
    return key,{"path":first["path"],"pid":first.get("pid","-"),"command":first.get("command","-"),"more":len({who(row) for row in answer["holders"]}-{who(first)})}
def decide(case):
    answers=case["answers"];calls=[]
    own={"own":case["own"]} if "own" in case else {}
    asked=[{"paths":[PARTITION],**own,**({"writesSinceMs":CLOCK+1} if case.get("noLooseFiles") else {})}]
    if len(answers)>1:asked.append({"paths":[PARTITION,TARGET],**own,"writesSinceMs":CLOCK+1})
    if answers[0]["state"]=="free":
        calls.append("move")
        if answers[1]["state"]=="free":return {"asked":asked,"calls":calls,"moved":True}
        names=case["taken"]
        if not names:
            calls.append("back")
            if case.get("backFails"):names=[PARTITION]
        if names:key,values="created-again",{"moved":TARGET,"names":", ".join(names)}
        else:key,values=stay(answers[1])
    else:key,values=stay(answers[0])
    return {"asked":asked,"calls":calls,"moved":False,"key":"content-stays-"+key,"values":{"directory":PARTITION,**values}}
def state(case):
    below=lambda name:name=="native-fixed-image:"+PARTITION or name.startswith("native-fixed-image:"+PARTITION+"/")
    for lease in case["leases"]:
        resource=lease["resource"].replace("{partition}",PARTITION)
        if case["own"] and resource=="native-fixed-image:"+PARTITION:continue
        if below(resource) and (lease["open"] or lease["tickets"]):return "in-use"
    return "free"
def age(case):
    images={"fixed.dmg","fixed.dir","image.json"}
    loose=[path for path,when in case["files"].items() if when is not None and path not in images]
    bare=not loose and not case["mounted"]
    fresh=any(case["files"][path]=="fresh" for path in loose)
    return {"noLooseFiles":bare,"state":"stays" if case["held"] or (not bare and fresh) else "moves"}
data=json.load(sys.stdin)
print(json.dumps({"moves":[decide(case) for case in data["moves"]],"leases":[state(case) for case in data["leases"]],"ages":[age(case) for case in data["ages"]]}))
