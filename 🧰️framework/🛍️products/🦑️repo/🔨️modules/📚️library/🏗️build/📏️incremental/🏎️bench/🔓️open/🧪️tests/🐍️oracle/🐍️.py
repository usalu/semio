"""Independent Python model of the first-open speed floor: reads {"op","cases"} as JSON on stdin and prints one result per case, using only the standard library."""
import json,sys
request=json.load(sys.stdin)
op,cases=request["op"],request["cases"]

def verdict(case):
    value,goal,gate=case["rate"],case["goal"],case["gate"]
    if goal is None and gate is None: return "recorded"
    if goal is not None and value>=goal: return "pass"
    if gate is not None and value>=gate: return "pass" if goal is None else "warn"
    return "fail"

def values(case):
    line,minimum=case["line"],case["minimumFuel"]
    if not line["wallMs"]>0 or line["fuel"]<minimum: return None
    return {"fuelPerSecond":line["fuel"]/(line["wallMs"]/1000),"fuelSpent":line["fuel"],"wallMs":line["wallMs"]}

def parse(case):
    rows=[t for t in case["output"].split("\n") if t.startswith("FIRST-OPEN ")]
    if not rows: return None
    try: line=json.loads(rows[-1][len("FIRST-OPEN "):])
    except ValueError: return None
    return values({"line":line,"minimumFuel":case["minimumFuel"]})

ops={"verdict":verdict,"values":values,"parse":parse}
if op not in ops: sys.exit("unknown op "+op)
json.dump([ops[op](c) for c in cases],sys.stdout)
