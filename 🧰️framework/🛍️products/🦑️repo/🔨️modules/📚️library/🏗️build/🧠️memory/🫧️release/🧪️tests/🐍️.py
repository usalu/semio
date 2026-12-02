import json,os,sys

HERE=os.path.dirname(os.path.abspath(__file__))
POLICY=json.load(open(os.path.join(HERE,"..","🧬️schema","🔣️.json"),encoding="utf8"))["definitions"]["Policy"]["const"]
MIB=1048576

def decide(row):
    p=POLICY
    if row.get("disabled"):
        return None
    heap,ext,rss=row["heapBytes"],row["externalBytes"],row["residentBytes"]
    footprint=heap+ext
    elapsed=row["nowMilliseconds"]-row["lastAtMilliseconds"] if row.get("lastAtMilliseconds") is not None else float("inf")
    if row.get("settled"):
        return "settled" if footprint>=p["settledMinimumFootprintMegabytes"]*MIB and elapsed>=p["settledMinimumIntervalMilliseconds"] else None
    interval=p["minimumIntervalMilliseconds"]*2**min(max(row.get("fruitless",0),0),p["backoffLimit"])
    if elapsed<interval:
        return None
    if rss>=p["minimumResidentMegabytes"]*MIB and rss*10000>footprint*p["ratioBasisPoints"]:
        return "resident"
    if ext>=p["externalMinimumMegabytes"]*MIB and ext*10000>=footprint*p["externalShareBasisPoints"]:
        return "external"
    return None

def fruitful(row):
    b,a=row["before"],row["after"]
    footprint=b["heapUsed"]+b["external"]
    left=a["heapUsed"]+a["external"]
    k=POLICY["fruitlessBasisPoints"]
    return (footprint-left)*10000>=footprint*k or (b["rss"]-a["rss"])*10000>=b["rss"]*k

if __name__=="__main__":
    mode,rows=sys.argv[1],json.loads(sys.argv[2])
    print(json.dumps([(decide if mode=="decide" else fruitful)(row) for row in rows]))
