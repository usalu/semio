import json,re,sys

OVER=11500;MAXIMUM=8192;CAP=4000
WAIT={"grant":60000,"nested":20000,"fleet":60000,"unfundable":600000};FRESH=600000;CANDIDATES=3

def refusal(lines):
    plain=[re.sub(r"\x1b\[[0-9;]*m","",line) for line in lines]
    for line in plain:
        m=re.search(r"slice load measured (\d+) MB but the host capacity broker can give it at most (\d+) MB",line)
        if m: return {"kind":"unfundable","needMegabytes":int(m[1]),"brokerMegabytes":int(m[2])}
    for line in plain:
        m=re.search(r"graph-plan needs at least (\d+) MB, but the enclosing grant (.+?) holds (\d+) MB",line)
        if m: return {"kind":"nested","needMegabytes":int(m[1]),"brokerMegabytes":int(m[3])}
    if any("Slice load grew past the memory it was granted" in line for line in plain): return {"kind":"grew","needMegabytes":0,"brokerMegabytes":0}
    return None

def ceiling(total):
    return min(MAXIMUM,total*CAP//10000) if total>0 else 0

def funding(case):
    r=case["refusal"];own=case["ceilingMegabytes"]
    needed=0 if r["kind"]=="grew" else r["needMegabytes"] if r["kind"]=="nested" else -(-r["needMegabytes"]*10000//OVER)
    fresh=[p for p in case["peers"] if p["origin"]!=case["self"] and p["ageMilliseconds"]<=FRESH]
    best=max([own]+[p["ceilingMegabytes"] for p in fresh])
    out={"neededMegabytes":needed,"ceilingMegabytes":own,"bestMegabytes":best}
    if needed<=own:
        out.update(action="grant-wait",code="plan-grant-wait",waitMilliseconds=WAIT["nested"] if r["kind"]=="nested" else WAIT["grant"],candidates=[]);return out
    able=sorted([p for p in fresh if p["ceilingMegabytes"]>=needed],key=lambda p:(not p["ready"],-p["ceilingMegabytes"],p["origin"]))
    if able:
        out.update(action="fleet-wait",code="plan-fleet-wait",waitMilliseconds=WAIT["fleet"],candidates=[p["origin"] for p in able[:CANDIDATES]])
    else:
        out.update(action="fleet-unfundable",code="plan-fleet-unfundable",waitMilliseconds=WAIT["unfundable"],candidates=[])
    return out

mode,payload=sys.argv[1],json.loads(sys.argv[2])
print(json.dumps({"refusal":refusal,"ceiling":ceiling,"funding":funding,"fundings":lambda rows:[funding(row) for row in rows]}[mode](payload)))
