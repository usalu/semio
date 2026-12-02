import json,sys

def plan(c):
    asked=max(0,-(-c["asked"]//1));minimum=min(asked,max(0,c["minimum"]));free=max(0,c["free"])
    if free>=minimum: return {"kind":"within","withinMegabytes":min(asked,free),"extraMegabytes":0,"extraMinimumMegabytes":0}
    return {"kind":"extend","withinMegabytes":free,"extraMegabytes":asked-free,"extraMinimumMegabytes":minimum-free}

if __name__=="__main__":
    print(json.dumps([plan(c) for c in json.loads(sys.argv[1])]))
