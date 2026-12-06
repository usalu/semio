import json,sys

def rows(events):
    marker=False
    out=[]
    for event in events:
        mode="warm" if marker else "cold"
        marker=marker or event=="ok"
        out.append({"mode":mode,"marker":marker})
    return out

with open(sys.argv[1],encoding="utf-8") as handle:
    cases=json.load(handle)["cases"]
print(json.dumps([{"events":case["events"],"rows":rows(case["events"])} for case in cases]))
