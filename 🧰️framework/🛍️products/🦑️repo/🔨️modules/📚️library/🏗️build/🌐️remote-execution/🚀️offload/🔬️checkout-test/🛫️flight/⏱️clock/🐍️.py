"""⏱️ Independent model of the two clocks of a promotion: from the vectors given as argument it computes, interval by interval and without timers, how much was built and waited, which limit was reached and when, and prints the results as JSON.
@see ./🧬️schema/🔣️.json
@see ./🧪️vectors.json
"""
import json,re,sys
VECTORS=json.load(open(sys.argv[1],encoding="utf-8"))
MEMORY=re.compile(json.load(open(sys.argv[2],encoding="utf-8"))["definitions"]["Policy"]["const"]["memoryLinePattern"])

def edge(line):
    if not line.startswith("[script] {"):
        return None
    record=json.loads(line[9:])
    value=record.get("admissionWait")
    known=record=={"owner":"semio:admission","command":"admission-wait","stage":"running","admissionWait":value}
    return value if known and value in ("open","close") else None

def run(case):
    limits={"build":VECTORS["limits"]["buildMilliseconds"],"wait":VECTORS["limits"]["waitMilliseconds"]}
    spent={"build":0,"wait":0}
    at,mode,said=0,"build",""
    for event in [*case["events"],{"atMs":case["endMs"],"line":None}]:
        passed=event["atMs"]-at
        left=limits[mode]-spent[mode]
        if passed>=left:
            spent[mode]=limits[mode]
            return result(mode,at+left,spent,mode,said)
        spent[mode]+=passed
        at=event["atMs"]
        if event["line"] is None:
            break
        turned=edge(event["line"])
        if turned:
            mode="wait" if turned=="open" else "build"
        elif mode=="wait" and MEMORY.search(event["line"]):
            said=event["line"]
    return result(None,None,spent,mode,said)

def result(expired,at,spent,mode,said):
    return {"expired":expired,"expiredAtMs":at,"buildMilliseconds":spent["build"],"waitMilliseconds":spent["wait"],"waiting":mode=="wait","line":said}

print(json.dumps([run(case) for case in VECTORS["cases"]],ensure_ascii=False))
